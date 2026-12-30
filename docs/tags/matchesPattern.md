# `<matchesPattern>`

What a `<matchesPattern>` makes: `true` when a math has the form of a pattern, else `false`, and
what each placeholder of the pattern matched. This is a tag spec ([README](README.md)): each
statement has an id from what it says, `matchesPattern.value`, and under it the cases that check
it, run on the JavaScript core and the cells core.

A matchesPattern is a boolean, so what the principles state of a boolean holds of it: a bare
reference is its value (REFERENCES-1.3), it is never blank, and a matchesPattern of a blank is
`false` (VALUES-1.3). It holds nothing a reader enters, so a reload shows what its math and its
pattern give then. The cases type the math into a `<mathInput>` the matchesPattern reads, as an
author checks what a student writes.

## The value

### matchesPattern.value: `true` when its math has the form of the pattern, each blank of the pattern standing for any math

**Statement.** A `<matchesPattern>`'s content is one math: a reference (`$mi`), a math written as
text, or text and maths together, read as one math as a `<math>` reads its content. It is `true`
when that math has the form of `pattern`, and `false` when it doesn't, when its content is blank,
and when `pattern` isn't written. Without `parameters`, each blank `()` of the pattern is a
placeholder, matching any math, each on its own; the rest of the pattern must appear as it is
written. A placeholder matches a whole operand: `()x+()` matches `ax+x+x`, its second blank `x+x`,
but not `x+y`, where nothing is written before the `x` (`allowImplicitIdentities` allows that,
matchesPattern.options). An inequality matches one written the other way round: `()<()` matches
`x>y`, the same relation, its matches `y` and `x`. An equation matches with its sides either way
round while `allowPermutations` is on, as it is unless written `false`: `x^2+3x+1=y` matches
`y = () + () + ()`, its matches `x^2`, `3x` and `1`; with `allowPermutations="false"`, only the sides
in the pattern's order match. It follows its content and its pattern as they change.

```yaml case
name: true when the math has the form of the pattern, as the math changes
doenetML: |
    <mathInput name="e"/>
    <p name="p"><matchesPattern name="m" pattern="()x+()">$e</matchesPattern>|$m.patternMatches</p>
expect:
    showsOf: [{ name: p, shows: "false|" }]
    references:
        - { ref: $m, value: false }
steps:
    - do: typeMath
      name: e
      value: "2x+y"
      expect:
          showsOf: [{ name: p, shows: "true|2, y" }]
          references:
              - { ref: $m, value: true }
    - { do: typeMath, name: e, value: "x+y", expect: { showsOf: [{ name: p, shows: "false|" }] } }
    - { do: typeMath, name: e, value: "ax+x+x", expect: { showsOf: [{ name: p, shows: "true|a, x + x" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "true|a, x + x" }] } }
```

```yaml case
name: the content may be text, or text and maths together; with no pattern it is false
doenetML: |
    <p name="p1"><matchesPattern name="s" pattern="()^()">e^(x+2)</matchesPattern> $s.patternMatches</p>
    <p name="p2"><matchesPattern name="c" pattern="()^()">e^(<math>x</math>+<math>2</math>)</matchesPattern> $c.patternMatches</p>
    <p name="p3"><matchesPattern name="n">hello</matchesPattern></p>
expect:
    showsOf:
        - { name: p1, shows: "true e, x + 2" }
        - { name: p2, shows: "true e, x + 2" }
        - { name: p3, shows: "false" }
```

```yaml case
name: an inequality matches one written the other way round
doenetML: |
    <mathInput name="e" prefill="x>y"/>
    <p name="p"><matchesPattern name="m" pattern="()<()">$e</matchesPattern> $m.patternMatches</p>
expect: { showsOf: [{ name: p, shows: "true y, x" }] }
steps:
    - { do: typeMath, name: e, value: "q/r < st", expect: { showsOf: [{ name: p, shows: "true \\frac{q}{r}, s t" }] } }
```

```yaml case
name: an equation matches with its sides either way round, unless allowPermutations is false
doenetML: |
    <mathInput name="e" prefill="x^2+3x+1=y"/>
    <p name="p"><matchesPattern name="m" pattern="y = () + () + ()">$e</matchesPattern> $m.patternMatches|<matchesPattern pattern="y = () + () + ()" allowPermutations="false">$e</matchesPattern></p>
expect: { showsOf: [{ name: p, shows: "true x^{2}, 3 x, 1|false" }] }
steps:
    - { do: typeMath, name: e, value: "y=x^2+3x+1", expect: { showsOf: [{ name: p, shows: "true x^{2}, 3 x, 1|true" }] } }
expectedFailures:
    js:
        ref: "#5112"
        reason: "an equation matches only with its sides in the pattern's order"
        fails:
            - 'after the load: p shows "false |false", expected "true x^{2}, 3 x, 1|false"'
    cells:
        ref: "#5113"
        reason: "an equation matches only with its sides in the pattern's order"
        fails:
            - 'after the load: p shows "false |false", expected "true x^{2}, 3 x, 1|false"'
```

```yaml case
name: a pattern read from an input is followed as it changes
doenetML: |
    <mathInput name="pat" prefill="ax+a"/><mathInput name="e" prefill="3x+3"/>
    <p name="p"><matchesPattern name="m" pattern="$pat" parameters="a">$e</matchesPattern> $m.patternMatches</p>
expect: { showsOf: [{ name: p, shows: "true 3" }], diagnostics: [{ level: info, marks: 'parameters="a"' }] }
steps:
    - { do: typeMath, name: pat, value: "ax^2+a", expect: { showsOf: [{ name: p, shows: "false " }] } }
    - { do: typeMath, name: e, value: "3x^2+3", expect: { showsOf: [{ name: p, shows: "true 3" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "parameters=\"a\""'
```

### matchesPattern.matches: `patternMatches` is what each placeholder matched, in order, and `numMatches` how many

**Statement.** `$m.patternMatches` is a list of maths, one for each placeholder: in the order the
blanks are written in the pattern, or, with `parameters`, the order the parameters are named
(matchesPattern.parameters). Its entries are read by index, `$m.patternMatches[2]`
(PROPERTIES-1.5). `$m.numMatches` is how many entries it has. While the math doesn't match, the
list is empty and `numMatches` is `0`, and an index into it gives a blank.

```yaml case
name: the matches are listed in order, and are empty while there is no match
doenetML: |
    <mathInput name="e" prefill="2x+y"/>
    <p name="p"><matchesPattern name="m" pattern="()x+()">$e</matchesPattern>|$m.patternMatches[2]|$m.numMatches</p>
expect:
    showsOf: [{ name: p, shows: "true|y|2" }]
    references:
        - { ref: "$m.patternMatches[1]", value: 2 }
    diagnostics:
        - { level: info, marks: '$m.patternMatches[2]' }
steps:
    - do: typeMath
      name: e
      value: "x+y"
      expect: { showsOf: [{ name: p, shows: "false|＿|0" }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "$m.patternMatches[2]"'
```

## What a placeholder matches

### matchesPattern.options: `allowPermutations`, `allowImplicitIdentities`, `requireNumericMatches`, `requireVariableMatches` and `excludeMatches` say what matches

**Statement.** The attributes below say what counts as a match. Each is `false` unless written,
except `allowPermutations`:

- `allowPermutations` (`true` unless written `false`): the terms of a sum and the factors of a
  product match in any order, so `()x+()` matches `y+2x`; with `false`, only in the pattern's
  order.
- `allowImplicitIdentities`: a placeholder may match an identity that isn't written, `1` for a
  factor and `0` for a term, so `()x+()` matches `x` with the matches `1` and `0`.
- `requireNumericMatches`: each placeholder matches only a number, a math with no variable in it
  (`3`, `\sqrt{3}`, `1+2`), where `π` and `e` count as numbers and `i` doesn't.
- `requireVariableMatches`: each placeholder matches only one variable, `π`, `e` and `i` among
  them.
- `excludeMatches`: a list of variables; a match that has one of them in it isn't a match.

They hold with `parameters` too.

```yaml case
name: the attributes that say what matches
doenetML: |
    <mathInput name="e" prefill="y+2x"/>
    <p name="p"><matchesPattern name="m" pattern="()x+()">$e</matchesPattern>|<matchesPattern name="a" pattern="()x+()" allowPermutations="false">$e</matchesPattern>|<matchesPattern name="b" pattern="()x+()" allowImplicitIdentities>$e</matchesPattern>|<matchesPattern name="c" pattern="()x+()" requireNumericMatches>$e</matchesPattern>|<matchesPattern name="d" pattern="()x+()" requireVariableMatches>$e</matchesPattern>|<matchesPattern name="f" pattern="()x+()" requireVariableMatches excludeMatches="x">$e</matchesPattern></p>
    <p name="q">$b.patternMatches</p>
expect:
    showsOf:
        - { name: p, shows: "true|false|true|false|false|false" }
        - { name: q, shows: "2, y" }
steps:
    - do: typeMath
      name: e
      value: "x"
      expect:
          showsOf:
              - { name: p, shows: "false|false|true|false|false|false" }
              - { name: q, shows: "1, 0" }
    - { do: typeMath, name: e, value: "ax+b", expect: { showsOf: [{ name: p, shows: "true|true|true|false|true|true" }] } }
    - { do: typeMath, name: e, value: "ax+x", expect: { showsOf: [{ name: p, shows: "true|true|true|false|true|false" }] } }
    - { do: typeMath, name: e, value: "\\pi x+\\sqrt{3}", expect: { showsOf: [{ name: p, shows: "true|true|true|true|false|false" }] } }
    - { do: typeMath, name: e, value: "x*2+y", expect: { showsOf: [{ name: p, shows: "true|false|true|false|false|false" }] } }
```

```yaml case
name: pi and e are numbers, i isn't, and all three are variables
doenetML: |
    <mathInput name="e"/>
    <p name="p"><matchesPattern pattern="cx+c" parameters="c" requireNumericMatches>$e</matchesPattern>|<matchesPattern pattern="cx+c" parameters="c" requireVariableMatches>$e</matchesPattern>|<matchesPattern pattern="cx+c" parameters="c" excludeMatches="q">$e</matchesPattern></p>
expect: { showsOf: [{ name: p, shows: "false|false|false" }] }
steps:
    - { do: typeMath, name: e, value: "\\pi x+\\pi", expect: { showsOf: [{ name: p, shows: "true|true|true" }] } }
    - { do: typeMath, name: e, value: "ex+e", expect: { showsOf: [{ name: p, shows: "true|true|true" }] } }
    - { do: typeMath, name: e, value: "ix+i", expect: { showsOf: [{ name: p, shows: "false|true|true" }] } }
    - { do: typeMath, name: e, value: "3x+3", expect: { showsOf: [{ name: p, shows: "true|false|true" }] } }
    - { do: typeMath, name: e, value: "qx+q", expect: { showsOf: [{ name: p, shows: "false|true|false" }] } }
```

```yaml case
name: with parameters, implicit identities and the order of terms
doenetML: |
    <mathInput name="e" prefill="x+1"/>
    <p name="p"><matchesPattern name="i" pattern="ax+a" parameters="a" allowImplicitIdentities>$e</matchesPattern> $i.patternMatches|<matchesPattern name="j" pattern="ax+b" parameters="a b" allowImplicitIdentities>$e</matchesPattern> $j.patternMatches|<matchesPattern pattern="ax+a" parameters="a" allowPermutations="false">$e</matchesPattern></p>
expect: { showsOf: [{ name: p, shows: "true 1|true 1, 1|false" }] }
steps:
    - { do: typeMath, name: e, value: "3x", expect: { showsOf: [{ name: p, shows: "false |true 3, 0|false" }] } }
    - { do: typeMath, name: e, value: "3+3x", expect: { showsOf: [{ name: p, shows: "true 3|true 3, 3|false" }] } }
    - { do: typeMath, name: e, value: "3x+3", expect: { showsOf: [{ name: p, shows: "true 3|true 3, 3|true" }] } }
```

```yaml case
principle: ATTRIBUTES-1.2
name: an attribute that says what matches follows a reference
doenetML: |
    <mathInput name="e" prefill="y+2x"/><booleanInput name="b" prefill="true"/>
    <p name="p"><matchesPattern pattern="()x+()" allowPermutations="$b">$e</matchesPattern>|<matchesPattern pattern="()x+()" requireNumericMatches="$b">$e</matchesPattern></p>
expect: { showsOf: [{ name: p, shows: "true|false" }] }
steps:
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "false|true" }] } }
```

```yaml case
name: two patterns joined by or, each filling in what is implicit, give the coefficients of a quadratic with or without a linear term, and a match by its entry name has a warning
principle: [matchesPattern.options, matchesPattern.value, PROPERTIES-1.5]
doenetML: |
    <mathInput name="e"/><p name="p"><boolean><matchesPattern name="a" pattern="()x^2+()x+()" allowImplicitIdentities>$e</matchesPattern> or <matchesPattern name="b" pattern="()x^2+()" allowImplicitIdentities>$e</matchesPattern></boolean></p>
    <p name="q"><conditionalContent><case condition="$a">$a.patternMatches[1] $a.patternMatches[2] $a.patternMatch3</case><case condition="$b">$b.patternMatches[1] 0 $b.patternMatches[2]</case></conditionalContent></p>
expect: { showsOf: [{ name: p, shows: "false" }, { name: q, shows: "" }], diagnostics: &d [{ level: warning, marks: $a.patternMatch3 }] }
steps:
    - { do: typeMath, name: e, value: "x^2", expect: { showsOf: [{ name: p, shows: "true" }, { name: q, shows: "1 0 0" }], diagnostics: *d } }
    - { do: typeMath, name: e, value: "3x^2+2x+5", expect: { showsOf: [{ name: p, shows: "true" }, { name: q, shows: "3 2 5" }], diagnostics: *d } }
    - { do: typeMath, name: e, value: "x^3+2", expect: { showsOf: [{ name: p, shows: "false" }, { name: q, shows: "" }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#3446"
        reason: "read with no warning"
        fails:
            - 'no warning at "$a.patternMatch3"'
    cells:
        ref: "#5872"
        reason: "the entry name is an error"
        fails:
            - 'after the load: q shows'
            - 'no warning at "$a.patternMatch3"'
            - 'unexpected error doenet-e0106 at "$a.patternMatch3"'
            - 'after step 1 (typeMath): q shows'
            - 'after step 2 (typeMath): q shows'
            - 'after step 3 (typeMath): q shows'
            - 'after the load: unexpected info doenet-i0054 at "$a.patternMatches[1]"'
            - 'after the load: unexpected info doenet-i0054 at "$a.patternMatches[2]"'
            - 'after the load: unexpected info doenet-i0054 at "$b.patternMatches[1]"'
            - 'after the load: unexpected info doenet-i0054 at "$b.patternMatches[2]"'
            - 'after step 1 (typeMath): unexpected info doenet-i0054 at "$a.patternMatches[1]"'
            - 'after step 1 (typeMath): unexpected info doenet-i0054 at "$a.patternMatches[2]"'
            - 'after step 1 (typeMath): unexpected info doenet-i0054 at "$b.patternMatches[1]"'
            - 'after step 1 (typeMath): unexpected info doenet-i0054 at "$b.patternMatches[2]"'
            - 'after step 2 (typeMath): unexpected info doenet-i0054 at "$a.patternMatches[1]"'
            - 'after step 2 (typeMath): unexpected info doenet-i0054 at "$a.patternMatches[2]"'
            - 'after step 2 (typeMath): unexpected info doenet-i0054 at "$b.patternMatches[1]"'
            - 'after step 2 (typeMath): unexpected info doenet-i0054 at "$b.patternMatches[2]"'
            - 'after step 3 (typeMath): unexpected info doenet-i0054 at "$a.patternMatches[1]"'
            - 'after step 3 (typeMath): unexpected info doenet-i0054 at "$a.patternMatches[2]"'
            - 'after step 3 (typeMath): unexpected info doenet-i0054 at "$b.patternMatches[1]"'
            - 'after step 3 (typeMath): unexpected info doenet-i0054 at "$b.patternMatches[2]"'
```

### matchesPattern.parameters: `parameters` names the placeholders, each matching the same math wherever it stands

**Statement.** `parameters` is a list of variable names, separated by spaces or by commas
(LISTS-1.6). With it, each name listed is a placeholder wherever it stands in the pattern, and
nothing else is: every other symbol, and a blank `()`, must appear as written. A parameter that
stands in more than one place must match the same math in each, so `sin(a)^2+cos(a)^2` with
`parameters="a"` matches `\sin(3t)^2+\cos(3t)^2` but not `\sin(x)^2+\cos(y)^2`. A name of a
function can be a parameter (`f(x)+f(y)` matches `\sin(x)+\sin(y)`), and so can a subscripted
variable (`x_1`), as a parameter apart from its base `x`. `patternMatches` lists what each
parameter matched, in the order the parameters are named; a name listed twice is one parameter, at
its first place. Written empty, `parameters=""` is an empty list: the pattern has
no placeholders, and its blanks are matched as written. A pattern or parameters read from a reference
are followed as they change.

```yaml case
name: a parameter matches the same math wherever it stands, and others are literal
doenetML: |
    <mathInput name="e"/>
    <p name="p"><matchesPattern name="m" pattern="sin(a)^2+cos(a)^2" parameters="a">$e</matchesPattern> $m.patternMatches|<matchesPattern name="k" pattern="sin(xz)+exp(xa)+y" parameters="x y">$e</matchesPattern> $k.patternMatches|<matchesPattern name="f" pattern="f(x)+f(y)" parameters="f">$e</matchesPattern> $f.patternMatches</p>
expect: { showsOf: [{ name: p, shows: "false |false |false " }] }
steps:
    - { do: typeMath, name: e, value: "\\cos(3t)^2+\\sin(3t)^2", expect: { showsOf: [{ name: p, shows: "true 3 t|false |false " }] } }
    - { do: typeMath, name: e, value: "\\sin(x)^2+\\cos(y)^2", expect: { showsOf: [{ name: p, shows: "false |false |false " }] } }
    - { do: typeMath, name: e, value: "\\sin(qz)+\\exp(qa)+9", expect: { showsOf: [{ name: p, shows: "false |true q, 9|false " }] } }
    - { do: typeMath, name: e, value: "\\sin(qz)+\\exp(ra)+9", expect: { showsOf: [{ name: p, shows: "false |false |false " }] } }
    - { do: typeMath, name: e, value: "\\sin(z)+\\exp(a)+9", expect: { showsOf: [{ name: p, shows: "false |false |false " }] } }
    - { do: typeMath, name: e, value: "\\sin(x)+\\sin(y)", expect: { showsOf: [{ name: p, shows: "false |false |true \\sin" }] } }
    - { do: typeMath, name: e, value: "\\sin(x)+\\cos(y)", expect: { showsOf: [{ name: p, shows: "false |false |false " }] } }
```

```yaml case
name: parameters in the order named, separated by spaces or commas, a name listed twice once, and subscripted names apart
doenetML: |
    <math functionSymbols="P" name="pat">P(a|b)</math>
    <math functionSymbols="P" name="e">P(x|y)</math>
    <p name="p1"><matchesPattern name="m1" pattern="$pat" parameters="b,a">$e</matchesPattern> $m1.patternMatches|<matchesPattern name="m2" pattern="$pat" parameters="a b">$e</matchesPattern> $m2.patternMatches</p>
    <p name="p2"><matchesPattern name="c" pattern="ax+b" parameters="a b a">3x+5</matchesPattern> $c.patternMatches|$c.numMatches</p>
    <p name="p3"><matchesPattern name="s" pattern="x+x_1 x" parameters="x x_1">q+rq</matchesPattern> $s.patternMatches|<matchesPattern pattern="x+x_1 x" parameters="x x_1">q+rs</matchesPattern></p>
    <p name="p4"><matchesPattern name="t" pattern="x_1+x_2 x_1" parameters="x_1 x_2">q+rq</matchesPattern> $t.patternMatches|<matchesPattern pattern="x_1+x_2 x_1" parameters="x_1 x_2">q+rs</matchesPattern></p>
expect:
    showsOf:
        - { name: p1, shows: "true y, x|true x, y" }
        - { name: p2, shows: "true 3, 5|2" }
        - { name: p3, shows: "true q, r|false" }
        - { name: p4, shows: "true q, r|false" }
```

```yaml case
name: with parameters, a blank in the pattern is matched as written
doenetML: |
    <mathInput name="e"/>
    <p name="p"><matchesPattern name="m" pattern="ax+()" parameters="a">$e</matchesPattern> $m.patternMatches|<matchesPattern name="n" pattern="ax+()" parameters="a" matchExpressionWithBlanks>$e</matchesPattern> $n.patternMatches</p>
expect: { showsOf: [{ name: p, shows: "false |false " }] }
steps:
    - { do: typeMath, name: e, value: "3x+5", expect: { showsOf: [{ name: p, shows: "false |false " }] } }
    - { do: typeMath, name: e, value: "3x+", expect: { showsOf: [{ name: p, shows: "false |true 3" }] } }
```

```yaml case
name: parameters written empty is an empty list, so the pattern has no placeholders
doenetML: <p><matchesPattern pattern="3x+()" parameters="">3x+5</matchesPattern> <matchesPattern pattern="3x+()">3x+5</matchesPattern> <matchesPattern pattern="3x+5" parameters="">3x+5</matchesPattern></p>
expect: { shows: "false true true" }
```

```yaml case
name: a symbol of several letters in the pattern beside a parameter is matched as written
doenetML: |
    <p name="p"><matchesPattern pattern="AAA b + b" parameters="b">AAA 3 + 3</matchesPattern> <matchesPattern pattern="AAA b + b" parameters="b">AAA 3 + 4</matchesPattern> <matchesPattern pattern="AAA b + b" parameters="b">c 3 + 3</matchesPattern></p>
expect: { showsOf: [{ name: p, shows: "true false false" }] }
```

### matchesPattern.parameter-warnings: a parameter the pattern lacks is a warning at `parameters`, and an entry that isn't a variable is an error there, left out

**Statement.** A parameter written in `parameters` that the pattern doesn't have keeps its place in
`patternMatches`, where it matches a blank, and is a warning at `parameters`. An entry of
`parameters` that isn't a variable name (a number, an expression such as `x^2`, a blank `()`, a
primed name such as `f'`) is no parameter: the pattern is matched as if that entry weren't written,
so a blank in the pattern stays one to match as written. Such an entry is an error at `parameters`,
as one bad entry of any list attribute is (ATTRIBUTES-1.1), and an error box follows the
matchesPattern (DIAGNOSTICS-1.2). Several are one error, which names each. Where a reader could make
the pattern lack a parameter, as `parameters` or `pattern` comes from an input, it is an info at
`parameters` instead, at load (DIAGNOSTICS-2.9).

```yaml case
name: a parameter the pattern lacks matches a blank, with a warning
doenetML: |
    <p name="p1"><matchesPattern name="a" pattern="ax" parameters="a b">3x</matchesPattern> $a.patternMatches|$a.numMatches</p>
expect:
    showsOf:
        - { name: p1, shows: "true 3, ＿|2" }
    diagnostics:
        - { level: warning, marks: parameters="a b" }
expectedFailures:
    cells:
        ref: "#4904"
        reason: "a parameter the pattern lacks gets no warning"
        fails:
            - 'after the load: no warning at "parameters=\"a b\""'
```

```yaml case
principle: ATTRIBUTES-1.1
name: an entry of parameters that isn't a variable is left out, with an error at parameters
doenetML: |
    <p name="p1"><matchesPattern name="a" pattern="yx" parameters="x^2 y">3x</matchesPattern> $a.patternMatches|$a.numMatches</p>
expect:
    showsOf:
        - { name: p1, shows: "true⟦⟧ 3|1" }
    diagnostics:
        - { level: error, marks: parameters="x^2 y" }
expectedFailures:
    js:
        ref: "#5114"
        reason: "a warning at parameters, and no error box"
        fails:
            - 'after the load: p1 shows "true 3|1", expected "true⟦⟧ 3|1"'
            - 'after the load: no error at "parameters=\"x^2 y\""'
            - 'after the load: unexpected warning doenet-w0017 at "parameters=\"x^2 y\""'
```

```yaml case
name: a parameter the pattern may come to lack, as an input gives parameters or the pattern, is an info at load
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="par" prefill="a"/><mathInput name="pat" prefill="a+b"/>
    <p name="p1"><matchesPattern name="m" pattern="a x" parameters="$par">3x</matchesPattern> $m.patternMatches[1]</p>
    <p name="p2"><matchesPattern name="n" pattern="$pat" parameters="b">a+4</matchesPattern> $n.patternMatches[1]</p>
expect:
    showsOf:
        - { name: p1, shows: "true 3" }
        - { name: p2, shows: "true 4" }
    diagnostics:
        - { level: info, marks: parameters="$par" }
        - { level: info, marks: parameters="b" }
        - { level: info, marks: '$m.patternMatches[1]' }
        - { level: info, marks: '$n.patternMatches[1]' }
steps:
    - { do: typeMath, name: par, value: "x", expect: { showsOf: [{ name: p1, shows: "false ＿" }] } }
    - { do: typeMath, name: pat, value: "a+4", expect: { showsOf: [{ name: p2, shows: "true ＿" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "parameters=\"$par\""'
            - 'no info at "parameters=\"b\""'
            - 'no info at "$m.patternMatches[1]"'
            - 'no info at "$n.patternMatches[1]"'
```

```yaml case
name: several entries of parameters that aren't variables are one error, naming each
principle: [ATTRIBUTES-1.1, DIAGNOSTICS-2.4]
doenetML: <matchesPattern pattern="yx" parameters="2 x^2 y">3x</matchesPattern>
expect: { shows: "true ⟦⟧", diagnostics: [{ level: error, marks: 'parameters="2 x^2 y"', quotes: ["2", "x^2"] }] }
expectedFailures:
    js:
        ref: "#5252, #3072"
        reason: "two warnings, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "parameters=\"2 x^2 y\"" quoting ["2","x^2"]'
            - 'after the load: unexpected warning doenet-w0017 at "parameters=\"2 x^2 y\""'
```

```yaml case
name: an entry of parameters an input gives, which may not be a variable, is an info at load, and is no parameter while it isn't one
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="p" prefill="2"/><p name="q"><matchesPattern pattern="ax" parameters="$p">3x</matchesPattern></p>
expect:
    showsOf: [{ name: q, shows: "false" }]
    diagnostics:
        - { level: info, marks: 'parameters="$p"' }
steps:
    - { do: typeMath, name: p, value: "a", expect: { showsOf: [{ name: q, shows: "true" }] } }
    - { do: typeMath, name: p, value: "2", expect: { showsOf: [{ name: q, shows: "false" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (typeMath): no info at "parameters=\"$p\""'
```

```yaml case
name: a primed name and a blank as a parameter are left out, with an error at parameters, and the pattern is matched as written
doenetML: |
    <p name="p"><matchesPattern pattern="f'(x)+f'(y)" parameters="f'">g(x)+g(y)</matchesPattern>|<matchesPattern pattern="f'(x)+f'(y)" parameters="f'">f'(x)+f'(y)</matchesPattern>|<matchesPattern pattern="()x" parameters="()">3x</matchesPattern></p>
expect:
    showsOf: [{ name: p, shows: "false⟦⟧|true⟦⟧|false⟦⟧" }]
    diagnostics: [{ level: error, marks: parameters="f'" }, { level: error, marks: parameters="f'" }, { level: error, marks: parameters="()" }]
expectedFailures:
    js:
        ref: "#5114"
        reason: "a warning at parameters, and no error box"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "parameters=\"f''\""'
            - 'after the load: no error at "parameters=\"()\""'
            - 'after the load: unexpected warning doenet-w0017 at "parameters=\"f''\""'
            - 'after the load: unexpected warning doenet-w0017 at "parameters=\"()\""'
```

### matchesPattern.blanks: a math with a blank in it matches only with `matchExpressionWithBlanks`

**Statement.** A math with a blank in it, such as an entry not finished (`^2`), doesn't match,
even a pattern whose placeholder would take the blank. With `matchExpressionWithBlanks` it can: a
placeholder matches the blank, and its match is a blank. A math with no blank matches as it would
without the attribute.

```yaml case
name: a math with a blank matches only with matchExpressionWithBlanks
doenetML: |
    <mathInput name="e"/>
    <p name="p"><matchesPattern name="m" pattern="()^2">$e</matchesPattern> $m.patternMatches|<matchesPattern name="b" pattern="()^2" matchExpressionWithBlanks>$e</matchesPattern> $b.patternMatches</p>
expect: { showsOf: [{ name: p, shows: "false |false " }] }
steps:
    - { do: typeMath, name: e, value: "^2", expect: { showsOf: [{ name: p, shows: "false |true ＿" }] } }
    - { do: typeMath, name: e, value: "(x+1)^2", expect: { showsOf: [{ name: p, shows: "true x + 1|true x + 1" }] } }
```

## In an answer

### matchesPattern.answer: in an award's `<when>`, it credits what the student wrote by its form

**Statement.** A matchesPattern in an `<award>`'s `<when>` reading an input of the answer is a
condition on the form of the entry: the award is earned when the entry, at the submission, matches
(ANSWERS-1.1).

```yaml case
name: an award earned by the form of the entry
doenetML: |
    <answer name="ans"><mathInput name="mi"/><award><when><matchesPattern pattern="y = m x + b" parameters="m b" requireNumericMatches>$mi</matchesPattern></when></award></answer>
    <p name="p">$ans.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: typeMath, name: mi, value: "y=3x+0", expect: { showsOf: [{ name: p, shows: "0" }] } }
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: typeMath, name: mi, value: "y=3x", expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "0" }] } }
    - { do: typeMath, name: mi, value: "y=ax+2", expect: { showsOf: [{ name: p, shows: "0" }] } }
    - { do: submit, name: ans, expect: { showsOf: [{ name: p, shows: "0" }] } }
```

## Open items

- **The compare attributes a matchesPattern takes** (`symbolicEquality`, `allowedErrorInNumbers`,
  `caseInsensitiveMatch`, …): what each does, if anything, is not stated.
