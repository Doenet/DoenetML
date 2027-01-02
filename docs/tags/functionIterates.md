# `<functionIterates>`

What a `<functionIterates>` does: the iterates of a function from an initial value, how many there
are, how they are read as a list and as numbers, and what an invalid `numIterates`, `function` or
initial value gives. This is a tag spec ([README](README.md)): each statement has an id from what
it says, `functionIterates.iterates`, and under it the cases that check it, run on the JavaScript
core and the cells core. The statements are grouped under headings that carry no id. What every
collection shares (an index picks an item, `numItems` counts them, a property after it is its own)
is stated by LISTS-1.3, and what every tag shares (a reference, a reload) by the other principles;
a statement here names the principle, and its cases check only what is particular to the iterates.

A result reads as the principle cases do: `shows` is what the document shows; `showsOf` what one
paragraph shows; a reference check is a reference's exact `value`, written at the end of the
document without changing it. The cases check what the iterates show in a paragraph.

## Iterates

### functionIterates.iterates: `iterates` are f(x₀), f(f(x₀)), …, `numIterates` of them

**Statement.** A `<functionIterates>` applies the function `function` names (`function="$f"`) to
`initialValue`, x₀, again and again: its `iterates` are f(x₀), f(f(x₀)), …, `numIterates` of them,
and the initial value is not one of them. `finalIterate` is the last, or the initial value when
there are none; `allIteratesWithInitial` is the initial value followed by the iterates. A `<functionIterates>` with no `numIterates` is an error (functionIterates.num-iterates), as one with no `function` or no `initialValue` is (functionIterates.function). `$fi.numIterates` is how many there are and `$fi.initialValue` is x₀ (PROPERTIES-1.1). An iterate at which the function
isn't defined (outside its `domain`, function.domain) is a blank (VALUES-1.2), and the iterates
after it are the function applied to that blank, which VALUES-2.3 decides: a function's formula
holds the blank as a part (`2 ＿` for `2x`), and a numerical function (`symbolic="false"`) gives a
blank. Read as numbers, in a number list or a `<number>`, each of them is a blank (VALUES-2.3). From an
initial value with a symbol in it, a numerical function's iterate, or each entry of one that is a tuple, is `NaN`
where the symbol is left in it (evaluate.symbolic).

```yaml case
name: the count and the initial value are read back, and a formula written as the function is that function
principle: [functionIterates.function, PROPERTIES-1.1]
doenetML: |
    <setup><function name="f">2x</function><functionIterates name="a" function="$f" initialValue="5" numIterates="2"/><functionIterates name="b" function="2x" initialValue="1" numIterates="3"/></setup>
    <p name="p">$a.numIterates $a.initialValue|$b.iterates</p>
expect: { showsOf: [{ name: p, shows: "2 5|2, 4, 8" }] }
expectedFailures:
    cells:
        ref: "#6018"
        reason: "there is no numIterates, and a formula is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error cells-unsupported at "<functionIterates name=\"b\" function=\"2x\" initialValue=\"1\" numIterates=\"3\"/>"'
            - 'after the load: unexpected error doenet-w0200 at "$a.numIterates"'
    js:
        ref: "#6018"
        reason: "neither property is there"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected warning doenet-w0200 at "$a.numIterates"'
            - 'after the load: unexpected warning doenet-w0200 at "$a.initialValue"'
```

```yaml case
name: the iterates, the final iterate, and with the initial value
doenetML: |
    <setup>
      <function name="f">2x</function>
      <functionIterates name="fi" function="$f" initialValue="1" numIterates="3"/>
    </setup>
    <p name="p">$fi.iterates|$fi.finalIterate|$fi.allIteratesWithInitial|$fi.iterates[2]|$fi.allIteratesWithInitial[1]</p>
expect:
    showsOf:
        - { name: p, shows: "2, 4, 8|8|1, 2, 4, 8|4|1" }
    references:
        - { ref: $fi.numItems, value: 3 }
```

```yaml case
name: with no iterates the final iterate is the initial value
doenetML: |
    <setup>
      <function name="f">2x</function>
      <functionIterates name="a" function="$f" initialValue="1" numIterates="0"/>
    </setup>
    <p name="p">[$a.iterates] [$a.finalIterate] [$a.allIteratesWithInitial] $a.numItems</p>
expect:
    showsOf:
        - { name: p, shows: "[] [1] [1] 0" }
```

```yaml case
name: an iterate outside the function's domain is a blank, and the next holds it as a part
doenetML: |
    <setup>
      <function name="f" domain="[0,10]">2x</function>
      <functionIterates name="fi" function="$f" initialValue="3" numIterates="4"/>
    </setup>
    <p name="p">[$fi.iterates] [$fi.finalIterate]</p>
expect:
    showsOf:
        - { name: p, shows: "[6, 12, ＿, 2 ＿] [2 ＿]" }
```

```yaml case
name: a numerical function's iterates after one outside its domain are blanks
doenetML: |
    <setup>
      <function name="f" domain="[0,10]" symbolic="false">2x</function>
      <functionIterates name="fi" function="$f" initialValue="3" numIterates="4"/>
    </setup>
    <p name="p">[$fi.iterates] [$fi.finalIterate]</p>
expect:
    showsOf:
        - { name: p, shows: "[6, 12, ＿, ＿] [＿]" }
expectedFailures:
    js:
        ref: "#3210"
        reason: "a numerical function evaluated at a blank is NaN"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a numerical function's iterates from an initial value with a symbol in it are NaN
principle: [functionIterates.iterates, evaluate.symbolic]
doenetML: |
    <mathInput name="u" prefill="(2,1)"/>
    <setup><function name="f" variables="x y" symbolic="false">(x y, x+y)</function><function name="g" symbolic="false">2x</function></setup>
    <p name="p"><functionIterates function="$f" initialValue="$u" numIterates="3"/></p><p name="q"><functionIterates function="$g" initialValue="a" numIterates="2"/></p>
expect:
    showsOf: [{ name: p, shows: "(2, 3), (6, 5), (30, 11)" }, { name: q, shows: "NaN, NaN" }]
    diagnostics: [{ level: info, marks: 'function="$f"' }]
steps:
    - { do: typeMath, name: u, value: "(2,1a)", expect: { showsOf: [{ name: p, shows: "(NaN, NaN), (NaN, NaN), (NaN, NaN)" }] } }
expectedFailures:
    js:
        ref: "#5841, #3949"
        reason: "blanks, not NaN; no info at load where a reader could cause it"
        fails:
            - "after the load: q shows"
            - 'no info at "function=\"$f\""'
    cells:
        ref: "#5841, #5180"
        reason: "blanks, not NaN; no info at load where a reader could cause it"
        fails:
            - 'after the load: q shows'
```

```yaml case
name: read as numbers, the iterates from one outside the domain on are blanks
doenetML: |
    <setup>
      <function name="f" domain="[0,10]">2x</function>
      <functionIterates name="fi" function="$f" initialValue="3" numIterates="4"/>
    </setup>
    <p name="p"><list type="number">$fi.iterates</list></p>
    <p name="q"><number>$fi.finalIterate</number></p>
expect:
    showsOf:
        - { name: p, shows: "6, 12, ＿, ＿" }
        - { name: q, shows: "＿" }
expectedFailures:
    js:
        ref: "#3210"
        reason: "a number computed from a blank is NaN"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
```

```yaml case
name: the iterates of a numerical function whose formula has a symbol that isn't its variable are NaN
principle: [functionIterates.iterates, evaluate.symbolic]
doenetML: |
    <setup><function name="f" symbolic="false">2x^2</function><function name="g" symbolic="false" variables="y">2x^2</function><functionIterates name="a" function="$f" initialValue="1/4" numIterates="3"/><functionIterates name="b" function="$g" initialValue="1/4" numIterates="3"/></setup>
    <p name="p">$a.iterates|$b.iterates|$$g(1)</p>
expect: { showsOf: [{ name: p, shows: "0.125, 0.0313, 0.00195|NaN, NaN, NaN|NaN" }] }
expectedFailures:
    cells:
        ref: "#5841"
        reason: "blanks, not NaN"
        fails:
            - "after the load: p shows"
```

### functionIterates.symbolic: as the function's `symbolic` says, or `forceSymbolic` and `forceNumeric`

**Statement.** The iterates are symbolic or numerical as an `<evaluate>` of the function is (evaluate.symbolic): as
the function's `symbolic` says, whatever it says with `forceSymbolic` or `forceNumeric` written. So `x/3` from 1
gives `1/3, 1/9`, and with `forceNumeric` decimals.

```yaml case
name: of a symbolic and a numerical function, forced either way
doenetML: |
    <setup><function name="f">x/3</function><function name="g" symbolic="false">x/3</function></setup>
    <p name="p"><functionIterates function="$f" initialValue="1" numIterates="2"/>|<functionIterates function="$g" initialValue="1" numIterates="2"/></p>
    <p name="q"><functionIterates function="$f" forceNumeric initialValue="1" numIterates="2"/>|<functionIterates function="$g" forceSymbolic initialValue="1" numIterates="2"/></p>
expect: { showsOf: [{ name: p, shows: '\frac{1}{3}, \frac{1}{9}|0.333, 0.111' }, { name: q, shows: '0.333, 0.111|\frac{1}{3}, \frac{1}{9}' }] }
expectedFailures:
    cells:
        ref: "#6002"
        reason: "neither does anything"
        fails:
            - 'after the load: q shows'
```

### functionIterates.collection: it is the list of its iterates

**Statement.** A `<functionIterates>` is many things, its iterates (LISTS-1.3): written in text,
or referred to, it shows them as a list; an index picks one (`$fi[2]`); `numItems` counts them;
and an operator over a list, such as `<sum>`, takes them. A literal index past the end of iterates
whose count is written (`$fi[4]` with `numIterates="3"`) names nothing: an error at the index, shown
in its place (DIAGNOSTICS-2.7). Where the count can change (`numIterates` from
a math input), an index past the end is a blank, with an info at the index, at load (VALUES-1.2,
DIAGNOSTICS-2.9). A name or
a property after it is its own (`$fi.x` names nothing, an error, LISTS-1.3, DIAGNOSTICS-2.7).

```yaml case
name: written in text it shows its iterates, and an index picks one
doenetML: |
    <setup><function name="f">2x</function></setup>
    <p name="p1"><functionIterates name="fi" function="$f" initialValue="1" numIterates="3"/></p>
    <p name="p2">$fi|<sum>$fi</sum>|$fi[2]|$fi.numItems</p>
expect:
    showsOf:
        - { name: p1, shows: "2, 4, 8" }
        - { name: p2, shows: "2, 4, 8|14|4|3" }
```

```yaml case
name: a literal index past the end of iterates whose count is written is an error
doenetML: |
    <setup>
      <function name="f">2x</function>
      <functionIterates name="fi" function="$f" initialValue="1" numIterates="3"/>
    </setup>
    <p name="p">$fi[4]</p>
expect:
    showsOf:
        - { name: p, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: "$fi[4]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a literal index past a fixed end is a silent ＿"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "$fi[4]"'
```

```yaml case
name: an index past the end of iterates whose count can change is a blank, with an info
doenetML: |
    <mathInput name="n" prefill="3"/>
    <setup>
      <function name="f">2x</function>
      <functionIterates name="fi" function="$f" initialValue="1" numIterates="$n"/>
    </setup>
    <p name="p">[$fi[4]]</p>
expect:
    showsOf:
        - { name: p, shows: "[＿]" }
    diagnostics:
        - { level: info, marks: "$fi[4]" }
        - { level: info, marks: 'numIterates="$n"' }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect:
          showsOf:
              - { name: p, shows: "[16]" }
expectedFailures:
    js:
        ref: "#1499"
        reason: "no info: an index past an end that can change is silent"
        fails:
            - 'no info at "$fi[4]"'
            - 'no info at "numIterates=\"$n\""'
```

```yaml case
name: a property after it is its own, and x is not
doenetML: |
    <setup>
      <function name="f">2x</function>
      <functionIterates name="fi" function="$f" initialValue="1" numIterates="2"/>
    </setup>
    <p>$fi.x</p>
expect:
    shows: "⟦⟧"
    diagnostics:
        - { level: error, marks: $fi.x }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a warning, with no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$fi.x"'
            - 'after the load: unexpected warning doenet-w0200 at "$fi.x"'
```

### functionIterates.follows: the iterates follow the function, the initial value and the count

**Statement.** The iterates are computed from the function's formula, the initial value and
`numIterates`, and computed again when one of them changes, through a reference to a math input
(VALUES-1.1). A reload shows what was shown before (SAVING-2.1).

```yaml case
name: the count, the initial value and the formula from math inputs, and a reload
doenetML: |
    <mathInput name="n" prefill="2"/>
    <mathInput name="x0" prefill="1"/>
    <mathInput name="k" prefill="2"/>
    <setup>
      <function name="f">$k x</function>
      <functionIterates name="fi" function="$f" initialValue="$x0" numIterates="$n"/>
    </setup>
    <p name="p">[$fi.iterates] [$fi.finalIterate]</p>
expect:
    showsOf:
        - { name: p, shows: "[2, 4] [4]" }
    diagnostics:
        - { level: info, marks: 'numIterates="$n"' }
        - { level: info, marks: 'function="$f"' }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect:
          showsOf:
              - { name: p, shows: "[2, 4, 8] [8]" }
    - do: typeMath
      name: x0
      value: "3"
      expect:
          showsOf:
              - { name: p, shows: "[6, 12, 24] [24]" }
    - do: typeMath
      name: k
      value: "10"
      expect:
          showsOf:
              - { name: p, shows: "[30, 300, 3000] [3000]" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "[30, 300, 3000] [3000]" }
    - do: typeMath
      name: n
      value: "0"
      expect:
          showsOf:
              - { name: p, shows: "[] [3]" }
expectedFailures:
    js:
        ref: "#3949, #4292"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numIterates=\"$n\""'
            - 'no info at "function=\"$f\""'
```

```yaml case
name: a function of two variables, its variables, a coefficient, the initial value and the count from math inputs
doenetML: |
    <mathInput name="x" prefill="x"/><mathInput name="y" prefill="y"/><mathInput name="a" prefill="3"/><mathInput name="u" prefill="(2,1)"/><mathInput name="n" prefill="2"/>
    <setup>
      <function name="f" variables="$x $y" simplify>($a$x-2$y, $x+4$y)</function>
      <functionIterates name="fi" function="$f" initialValue="$u" numIterates="$n"/>
    </setup>
    <p name="p">$fi.iterates</p>
expect: { showsOf: [{ name: p, shows: "( 4, 6 ), ( 0, 28 )" }], diagnostics: [{ level: info, marks: 'numIterates="$n"' }, { level: info, marks: 'function="$f"' }, { level: info, marks: 'variables="$x $y"' }] }
steps:
    - { do: typeMath, name: x, value: q, expect: { showsOf: [{ name: p, shows: "( 4, 6 ), ( 0, 28 )" }] } }
    - { do: typeMath, name: a, value: "-4", expect: { showsOf: [{ name: p, shows: "( -10, 6 ), ( 28, 14 )" }] } }
    - { do: typeMath, name: u, value: "(-8,9)", expect: { showsOf: [{ name: p, shows: "( 14, 28 ), ( -112, 126 )" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: p, shows: "( 14, 28 ), ( -112, 126 ), ( 196, 392 )" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "numIterates=\"$n\""'
            - 'no info at "function=\"$f\""'
            - 'no info at "variables=\"$x $y\""'
```

## Read as numbers

### functionIterates.number-list: the iterates in a number list are one entry each, displayed by the list

**Statement.** The iterates written in a number list are one entry each (LISTS-2.1), after any
entry written before them (a number, a reference): `$l[2]` is one iterate, `numItems` counts them
all. The list's `displayDecimals` and `padZeros` display each entry, an iterate as any other
(`1.10`; `1.1000` with `displayDecimals="4"`). `allIteratesWithInitial` in a number list is the
initial value, then the iterates. `<numberList>` is being phased out (LISTS' Tier 3), with a
warning at it; it acts as a `<list type="number">`.

```yaml case
name: the iterates in a number list, after a reference and after a number, with displayDecimals and padZeros
doenetML: |
    <setup>
      <number name="start">1</number>
      <function name="f">1.1x</function>
      <functionIterates name="it" function="$f" initialValue="$start" numIterates="2"/>
    </setup>
    <p name="pl"><numberList name="l" displayDecimals="2" padZeros>$start $it.iterates</numberList></p>
    <p name="pm"><numberList name="m" displayDecimals="2" padZeros>$it.iterates</numberList></p>
    <p name="pn"><numberList name="n" displayDecimals="2" padZeros>5 $it.iterates</numberList></p>
    <p name="pq"><numberList name="q" displayDecimals="4" padZeros>$start $it.iterates</numberList></p>
    <p name="p">$l.numItems $l[2] $l[3] | $m.numItems $m[1] | $n[1] $n[3]</p>
expect:
    showsOf:
        - { name: pl, shows: "1.00, 1.10, 1.21" }
        - { name: pm, shows: "1.10, 1.21" }
        - { name: pn, shows: "5.00, 1.10, 1.21" }
        - { name: pq, shows: "1.0000, 1.1000, 1.2100" }
        - { name: p, shows: "3 1.10 1.21 | 2 1.10 | 5.00 1.21" }
    diagnostics:
        - { level: warning, marks: '<numberList name="l" displayDecimals="2" padZeros>$start $it.iterates</numberList>' }
        - { level: warning, marks: '<numberList name="m" displayDecimals="2" padZeros>$it.iterates</numberList>' }
        - { level: warning, marks: '<numberList name="n" displayDecimals="2" padZeros>5 $it.iterates</numberList>' }
        - { level: warning, marks: '<numberList name="q" displayDecimals="4" padZeros>$start $it.iterates</numberList>' }
```

```yaml case
name: all the iterates with the initial value in a number list
doenetML: |
    <setup>
      <function name="f">2x</function>
      <functionIterates name="it" function="$f" initialValue="1" numIterates="3"/>
    </setup>
    <p name="pl"><numberList name="l">$it.allIteratesWithInitial</numberList></p>
    <p name="p">$l.numItems $l[1] $l[4]</p>
expect:
    showsOf:
        - { name: pl, shows: "1, 2, 4, 8" }
        - { name: p, shows: "4 1 8" }
    diagnostics:
        - { level: warning, marks: '<numberList name="l">$it.allIteratesWithInitial</numberList>' }
```

### functionIterates.as-a-number: an iterate read where a number is read is its value

**Statement.** An iterate (`$it.finalIterate`, `$it.iterates[2]`) read where a number is read is
its value (VALUES-1.1): as a `<number>`'s content, alone, displayed by the number's own
`displayDecimals` (`1.331` with `displayDecimals="4"`, where a number is shown by default as
`1.33`), or in an expression beside other references (`<number>$it.finalIterate +
$b</number>`, a function of a product, `round(100*$p*$it.finalIterate)/100`), and in an
`<intComma>`, which shows it with commas.

```yaml case
name: the final iterate in a number, alone, in an expression, and in an intComma
doenetML: |
    <setup>
      <number name="p">0.3</number>
      <number name="b">1</number>
      <function name="f">1.1x</function>
      <functionIterates name="it" function="$f" initialValue="1" numIterates="3"/>
      <function name="g">2x</function>
      <functionIterates name="jt" function="$g" initialValue="1" numIterates="3"/>
      <functionIterates name="big" function="$g" initialValue="1000" numIterates="3"/>
    </setup>
    <p name="p1"><number displayDecimals="2">$it.finalIterate</number> <number displayDecimals="4">$it.finalIterate</number></p>
    <p name="p2"><number>round(100*$p*$jt.finalIterate)/100</number></p>
    <p name="p3"><number>$jt.finalIterate + $b</number></p>
    <p name="p4"><number>$jt.iterates[2] + $b</number></p>
    <p name="p5"><intComma>$big.finalIterate</intComma></p>
expect:
    showsOf:
        - { name: p1, shows: "1.33 1.331" }
        - { name: p2, shows: "2.4" }
        - { name: p3, shows: "9" }
        - { name: p4, shows: "5" }
        - { name: p5, shows: "8,000" }
```

## In other lists

### functionIterates.in-a-list: the iterates in a list or a repeat are one entry each; in a math, a blank

**Statement.** The iterates written where a list is read are one entry each (LISTS-2.1): in a
`<list>` of maths or of any type, and as a repeat's `for`, each iterate is one entry, and each
iteration's value is that iterate. Written in a `<math>`, outside brackets, they are a list in a
math: an error at the reference, with a blank there (LISTS-1.7).

```yaml case
name: a math list and a list made from the iterates
doenetML: |
    <setup>
      <function name="f">2x</function>
      <functionIterates name="fi" function="$f" initialValue="1" numIterates="3"/>
      <list name="l" type="math">$fi.iterates</list>
      <list name="m">$fi.allIteratesWithInitial</list>
    </setup>
    <p name="p">$l.numItems $l[2] $m.numItems $m[1]</p>
expect:
    showsOf:
        - { name: p, shows: "3 4 4 1" }
```

```yaml case
name: a repeat over the iterates has one iteration each
doenetML: |
    <setup>
      <function name="f">2x</function>
      <functionIterates name="fi" function="$f" initialValue="1" numIterates="2"/>
    </setup>
    <p name="p"><repeat for="$fi.iterates" valueName="v">[$v]</repeat></p>
expect:
    showsOf:
        - { name: p, shows: "[2], [4]" }
```

```yaml case
name: the iterates in a math are an error, with a blank there
doenetML: |
    <setup>
      <function name="f">2x</function>
      <functionIterates name="fi" function="$f" initialValue="1" numIterates="3"/>
    </setup>
    <p name="p"><math>$fi.iterates</math></p>
expect:
    showsOf:
        - { name: p, shows: "＿ ⟦⟧" }
    diagnostics:
        - { level: error, marks: $fi.iterates }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'no error at "$fi.iterates"'
            - 'unexpected warning doenet-w0203 at "$fi.iterates"'
```

## Points

### functionIterates.vector: a function of n variables and n outputs iterates tuples, each read as a point

**Statement.** A function whose variables are as many as its outputs (`variables="u v"`, a
formula `(v, u+v)`) iterates from an initial value with that many entries, a tuple: each iterate is
a tuple. A vector in angle brackets, as the formula or the initial value, iterates as the tuple does
(point.coordinates); the initial value itself, in `allIteratesWithInitial`, is shown as written. An iterate is read as a point wherever a point is read: a point's content, an extend, a
repeat's value (`point.coordinates`); or one entry at a time (`$x[1]`).

```yaml case
name: each iterate is a tuple
doenetML: |
    <setup>
      <function name="f" variables="u v">(v, u+v)</function>
      <functionIterates name="fi" function="$f" initialValue="(1,1)" numIterates="4"/>
    </setup>
    <p name="p">$fi.iterates|$fi.finalIterate|$fi[2]</p>
expect:
    showsOf:
        - { name: p, shows: "( 1, 2 ), ( 2, 3 ), ( 3, 5 ), ( 5, 8 )|( 5, 8 )|( 2, 3 )" }
```

```yaml case
name: a point from an entry of each iterate, in a repeat
doenetML: |
    <setup>
      <function name="f" variables="u v">(v, u+v)</function>
      <functionIterates name="it" function="$f" initialValue="(1,1)" numIterates="2"/>
    </setup>
    <graph>
      <repeat for="$it.allIteratesWithInitial" valueName="x" indexName="i">
        <point>($i, $x[2])</point>
      </repeat>
    </graph>
    <p name="p"><repeat for="$it.allIteratesWithInitial" valueName="x" indexName="i"><point>($i, $x[2])</point></repeat></p>
expect:
    shows: "[graph: point, point, point] ( 1, 1 ), ( 2, 2 ), ( 3, 3 )"
    showsOf:
        - { name: p, shows: "( 1, 1 ), ( 2, 2 ), ( 3, 3 )" }
```

```yaml case
name: a point whose content or source is an iterate
doenetML: |
    <setup>
      <function name="f" variables="u v">(v, u+v)</function>
      <functionIterates name="fi" function="$f" initialValue="(1,1)" numIterates="2"/>
    </setup>
    <graph>
      <point name="P">$fi.finalIterate</point>
      <point name="Q" extend="$fi[1]"/>
      <repeat name="r" for="$fi.allIteratesWithInitial" valueName="t"><point name="R">$t</point></repeat>
    </graph>
expect:
    shows: "[graph: point, point, point, point, point]"
    renders:
        P: { coords: [2, 3] }
        Q: { coords: [1, 2] }
        $r[3].R: { coords: [2, 3] }
```

```yaml case
name: a formula and an initial value written as vectors in angle brackets iterate as tuples do, and the initial value is shown as written
doenetML: |
    <mathInput name="u" prefill="⟨2,1⟩"/><mathInput name="a" prefill="3"/><mathInput name="n" prefill="2"/>
    <setup>
      <function name="f" variables="x y" simplify>⟨$a x-2y, x+4y⟩</function>
      <functionIterates name="fi" function="$f" initialValue="$u" numIterates="$n"/>
      <function name="g" variables="x y">(y, x+y)</function>
      <functionIterates name="gi" function="$g" initialValue="⟨1,1⟩" numIterates="2"/>
    </setup>
    <p name="p">$fi.iterates</p>
    <p name="q">$gi.iterates|$gi.allIteratesWithInitial</p>
expect: { showsOf: [{ name: p, shows: "(4, 6), (0, 28)" }, { name: q, shows: "(1, 2), (2, 3)|\\langle 1, 1 \\rangle, (1, 2), (2, 3)" }], diagnostics: [{ level: info, marks: 'numIterates="$n"' }, { level: info, marks: 'function="$f"' }] }
steps:
    - { do: typeMath, name: u, value: "\\langle -8,9 \\rangle", expect: { showsOf: [{ name: p, shows: "(-42, 28), (-182, 70)" }] } }
    - { do: typeMath, name: a, value: "-4", expect: { showsOf: [{ name: p, shows: "(14, 28), (-112, 126)" }] } }
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: p, shows: "(14, 28), (-112, 126), (196, 392)" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "numIterates=\"$n\""'
            - 'no info at "function=\"$f\""'
```

## Attributes

### functionIterates.num-iterates: `numIterates` must be written, and is rounded; one below 0, or not a number, gives no iterates

**Statement.** `numIterates` is required: a `<functionIterates>` with no `numIterates` written is an
error at the tag, and it has no iterates, as one with no `function` is (functionIterates.function;
DIAGNOSTICS-2.1, DIAGNOSTICS-1.1); the rest of the document is shown (DIAGNOSTICS-2.5).
`numIterates=""` is read as not written, with a warning at it (DIAGNOSTICS-2.8), so it is that error
too. `numIterates` is a whole number of iterates: one that isn't whole is rounded (`2.6` is 3), with
no diagnostic (ATTRIBUTES-1.1). One written below 0, or one that isn't a number (`abc`), is an error
at `numIterates`, which says why there are none: no iterates, `finalIterate` the initial value
(DIAGNOSTICS-2.8). Where a value that changes (a math input) could be below 0, it is an info at
`numIterates`, at load, and while it is there are none, as for one written (DIAGNOSTICS-2.9).

```yaml case
name: with no numIterates, an error and no iterates
doenetML: |
    <setup>
      <function name="f">2x</function>
      <functionIterates name="fi" function="$f" initialValue="1"/>
    </setup>
    <p name="p">[$fi.iterates] $fi.numItems</p>
expect:
    showsOf:
        - { name: p, shows: "[] 0" }
    diagnostics:
        - { level: error, marks: '<functionIterates name="fi" function="$f" initialValue="1"/>' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "no error, and no iterates"
        fails:
            - 'after the load: no error at "<functionIterates name=\"fi\" function=\"$f\" initialValue=\"1\"/>"'
```

```yaml case
name: an empty numIterates is a warning at it, and the error for no numIterates
doenetML: |
    <setup>
      <function name="f">2x</function>
      <functionIterates name="fi" function="$f" initialValue="1" numIterates=""/>
    </setup>
    <p name="p">[$fi.iterates] $fi.numItems</p>
expect:
    showsOf:
        - { name: p, shows: "[] 0" }
    diagnostics:
        - { level: warning, marks: 'numIterates=""' }
        - { level: error, marks: '<functionIterates name="fi" function="$f" initialValue="1" numIterates=""/>' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "no warning and no error, and no iterates"
        fails:
            - 'after the load: no warning at "numIterates=\"\""'
            - 'after the load: no error at "<functionIterates name=\"fi\" function=\"$f\" initialValue=\"1\" numIterates=\"\"/>"'
```

```yaml case
name: a count that isn't whole is rounded
doenetML: |
    <setup>
      <function name="f">2x</function>
      <functionIterates name="fi" function="$f" initialValue="1" numIterates="2.6"/>
    </setup>
    <p name="p">[$fi.iterates] $fi.numItems</p>
expect:
    showsOf:
        - { name: p, shows: "[2, 4, 8] 3" }
```

```yaml case
name: a count below 0 is an error, and as if not written
doenetML: |
    <setup>
      <function name="f">2x</function>
      <functionIterates name="fi" function="$f" initialValue="1" numIterates="-2"/>
    </setup>
    <p name="p">[$fi.iterates] [$fi.finalIterate] $fi.numItems</p>
expect:
    showsOf:
        - { name: p, shows: "[] [1] 0" }
    diagnostics:
        - { level: error, marks: 'numIterates="-2"' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "no error, and the final iterate is a blank"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "numIterates=\"-2\""'
```

```yaml case
name: a count that isn't a number is an error, and as if not written
doenetML: |
    <setup>
      <function name="f">2x</function>
      <functionIterates name="fi" function="$f" initialValue="1" numIterates="abc"/>
    </setup>
    <p name="p">[$fi.iterates] [$fi.finalIterate] $fi.numItems</p>
expect:
    showsOf:
        - { name: p, shows: "[] [1] 0" }
    diagnostics:
        - { level: error, marks: 'numIterates="abc"' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "no error, and the final iterate is a blank"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "numIterates=\"abc\""'
```

```yaml case
name: a count from a math input is an info at load, as it may be below 0, which is none
doenetML: |
    <mathInput name="n" prefill="2"/>
    <setup>
      <function name="f">2x</function>
      <functionIterates name="fi" function="$f" initialValue="1" numIterates="$n"/>
    </setup>
    <p name="p">[$fi.iterates] [$fi.finalIterate]</p>
expect:
    showsOf:
        - { name: p, shows: "[2, 4] [4]" }
    diagnostics:
        - { level: info, marks: 'numIterates="$n"' }
steps:
    - do: typeMath
      name: n
      value: "-2"
      expect:
          showsOf:
              - { name: p, shows: "[] [1]" }
    - do: typeMath
      name: n
      value: "2"
      expect:
          showsOf:
              - { name: p, shows: "[2, 4] [4]" }
expectedFailures:
    js:
        ref: "#4292"
        reason: "no info, and the final iterate is a blank"
        fails:
            - 'after step 1 (typeMath): p shows'
            - 'no info at "numIterates=\"$n\""'
```

### functionIterates.function: with no `function` or no `initialValue` there are no iterates, and an error

**Statement.** A `<functionIterates>` with no `function`, or no `initialValue`, written is an error at the tag, and it has
no iterates (DIAGNOSTICS-2.1, DIAGNOSTICS-1.1), as one with no `numIterates` is
(functionIterates.num-iterates); the rest of the document is shown (DIAGNOSTICS-2.5). Either one written empty is
read as not written, with a warning at it (DIAGNOSTICS-2.8), so it is that error too. A formula written as `function`
(`function="2x"`) is the function with that formula (evaluate.value).

```yaml case
name: with no initialValue, or an empty one or an empty function, an error and no iterates
principle: DIAGNOSTICS-2.1
doenetML: |
    <setup><function name="f">2x</function><functionIterates name="a" function="$f" numIterates="2"/><functionIterates name="b" function="$f" initialValue="" numIterates="2"/><functionIterates name="c" function="" initialValue="1" numIterates="2"/></setup>
    <p name="p">[$a.iterates] $a.numItems|[$b.iterates] $b.numItems|[$c.iterates] $c.numItems</p>
expect:
    showsOf: [{ name: p, shows: "[] 0|[] 0|[] 0" }]
    diagnostics:
        - { level: error, marks: '<functionIterates name="a" function="$f" numIterates="2"/>' }
        - { level: error, marks: '<functionIterates name="b" function="$f" initialValue="" numIterates="2"/>' }
        - { level: warning, marks: 'initialValue=""' }
        - { level: error, marks: '<functionIterates name="c" function="" initialValue="1" numIterates="2"/>' }
        - { level: warning, marks: 'function=""' }
expectedFailures:
    cells:
        ref: "#6018"
        reason: "a reference to one in error is an error box, and nothing is said of an empty function"
        fails:
            - 'after the load: p shows'
            - 'after the load: no warning at "function=\"\""'
    js:
        ref: "#6018"
        reason: "blanks or zeros, with no diagnostic"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "<functionIterates name=\"a\" function=\"$f\" numIterates=\"2\"/>"'
            - 'after the load: no error at "<functionIterates name=\"b\" function=\"$f\" initialValue=\"\" numIterates=\"2\"/>"'
            - 'after the load: no warning at "initialValue=\"\""'
            - 'after the load: no error at "<functionIterates name=\"c\" function=\"\" initialValue=\"1\" numIterates=\"2\"/>"'
            - 'after the load: no warning at "function=\"\""'
```

```yaml case
name: with no function, an error and no iterates
doenetML: |
    <setup><functionIterates name="fi" initialValue="1" numIterates="2"/></setup>
    <p name="p">[$fi.iterates] $fi.numItems</p>
expect:
    showsOf:
        - { name: p, shows: "[] 0" }
    diagnostics:
        - { level: error, marks: '<functionIterates name="fi" initialValue="1" numIterates="2"/>' }
expectedFailures:
    js:
        ref: "#4291"
        reason: "the document does not load"
        fails:
            - "does not load"
```

### functionIterates.mismatch: a function whose inputs and outputs differ, or an initial value of another size, gives blank iterates

**Statement.** Iterating needs a function with as many outputs as inputs, and an initial value with
that many entries. A function whose numbers of inputs and outputs differ, or an initial value of
another size, is an error at `function` when the DoenetML fixes it, and each iterate is a blank
(DIAGNOSTICS-1.1, DIAGNOSTICS-2.8); when a value that changes decides it (an initial value from a
math input), an info at `function`, at load, with the iterates blank while the sizes don't agree
(DIAGNOSTICS-2.9).

```yaml case
name: a function of two inputs and one output, an error at function
doenetML: |
    <setup>
      <function name="f" variables="x y">x+y</function>
      <functionIterates name="fi" function="$f" initialValue="(1,2)" numIterates="2"/>
    </setup>
    <p name="p">[$fi.iterates]</p>
expect:
    showsOf:
        - { name: p, shows: "[＿, ＿]" }
    diagnostics:
        - { level: error, marks: 'function="$f"' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "a warning, not an error"
        fails:
            - 'after the load: no error at "function=\"$f\""'
            - 'after the load: unexpected warning doenet-w0056 at "function=\"$f\""'
```

```yaml case
name: an initial value of one entry for a function of two variables, an error at function
doenetML: |
    <setup>
      <function name="f" variables="u v">(v, u+v)</function>
      <functionIterates name="fi" function="$f" initialValue="1" numIterates="2"/>
    </setup>
    <p name="p">[$fi.iterates]</p>
expect:
    showsOf:
        - { name: p, shows: "[＿, ＿]" }
    diagnostics:
        - { level: error, marks: 'function="$f"' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "no error"
        fails:
            - 'after the load: no error at "function=\"$f\""'
```

```yaml case
name: an initial value of two entries for a function of one variable, an error at function
doenetML: |
    <setup>
      <function name="f">2x</function>
      <functionIterates name="fi" function="$f" initialValue="(1,2)" numIterates="2"/>
    </setup>
    <p name="p">[$fi.iterates]</p>
expect:
    showsOf:
        - { name: p, shows: "[＿, ＿]" }
    diagnostics:
        - { level: error, marks: 'function="$f"' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "the function is applied to each entry, with no error"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "function=\"$f\""'
```

```yaml case
name: an initial value from a math input, which may have another size, is an info at function at load
doenetML: |
    <mathInput name="x0" prefill="(1,1)"/>
    <setup>
      <function name="f" variables="u v">(v, u+v)</function>
      <functionIterates name="fi" function="$f" initialValue="$x0" numIterates="2"/>
    </setup>
    <p name="p">[$fi.iterates]</p>
expect:
    showsOf:
        - { name: p, shows: "[( 1, 2 ), ( 2, 3 )]" }
    diagnostics:
        - { level: info, marks: 'function="$f"' }
steps:
    - do: typeMath
      name: x0
      value: "3"
      expect:
          showsOf:
              - { name: p, shows: "[＿, ＿]" }
    - do: typeMath
      name: x0
      value: "(1,1)"
      expect:
          showsOf:
              - { name: p, shows: "[( 1, 2 ), ( 2, 3 )]" }
expectedFailures:
    js:
        ref: "#4292"
        reason: "no info"
        fails:
            - 'no info at "function=\"$f\""'
    cells:
        ref: "#4299"
        reason: "an initial value of another size gives iterates of blank pairs, not blanks"
        fails:
            - 'after step 1 (typeMath): p shows'
```

```yaml case
name: a formula, variables and an initial value from math inputs are an info at load, and the iterates blank until all three have one size
doenetML: |
    <mathInput list name="vars" prefill="x,y"/><mathInput name="k" prefill="(xy, x+y)"/><mathInput name="u" prefill="(2,1)"/>
    <setup>
      <function name="f" variables="$vars">$k</function>
      <functionIterates name="fi" function="$f" initialValue="$u" numIterates="2"/>
    </setup>
    <p name="p">[$fi.iterates]</p>
expect: { showsOf: [{ name: p, shows: "[( 2, 3 ), ( 6, 5 )]" }], diagnostics: [{ level: info, marks: function="$f" }, { level: info, marks: 'variables="$vars"' }] }
steps:
    - { do: typeMath, name: k, value: "(xy, x+yz, x-z)", expect: { showsOf: [{ name: p, shows: "[＿, ＿]" }] } }
    - { do: typeMath, name: vars, value: "x,y,z", expect: { showsOf: [{ name: p, shows: "[＿, ＿]" }] } }
    - { do: typeMath, name: u, value: "(2,1,-4)", expect: { showsOf: [{ name: p, shows: "[( 2, -2, 6 ), ( -4, -10, -4 )]" }] } }
expectedFailures:
    js:
        ref: "#4292, #3949"
        reason: "no info for an initial value of another size; an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "function=\"$f\""'
            - 'no info at "variables=\"$vars\""'
    cells:
        ref: "#4404, #4299"
        reason: "one variable is read from the reference, and the iterates are blank"
        fails:
            - 'after the load: p shows'
            - 'after step 3 (typeMath): p shows'
```

## Open items

- **A cap on `numIterates`**: whether there is one, and where, is not stated (#3576).
- **How iterates are rounded for display** without a list or a number around them
  (`displayDecimals` on the tag): not stated yet (#3983).
