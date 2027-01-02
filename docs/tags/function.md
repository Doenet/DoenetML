# `<function>`

What a `<function>` does: how its formula and its variables are written, what an evaluation
`$$f(2)` gives, what its `domain` restricts, how it is drawn in a graph and in text, and what it
gives as properties. This is a tag spec ([README](README.md)): each statement has an id from what
it says, `function.formula`, and under it the cases that check it, run on the JavaScript core and
the cells core. The statements are grouped under headings that carry no id. What every tag shares
(a reference, an extend that writes its own attributes, a reload, being drawn in its style with its
label) is stated by the principles; a statement here names the principle, and its cases check only
what is particular to a function. Its derivative, the function operators and a function made of
pieces have specs of their own ([`<derivative>`](derivative.md),
[`<clampFunction>`](clampFunction.md), [`<wrapFunctionPeriodic>`](wrapFunctionPeriodic.md),
[`<piecewiseFunction>`](piecewiseFunction.md)).

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws, `[graph: curve]`; `renders` is what a function in a graph is drawn as (its label, its style,
the `x` range it is drawn over, its `extent`, and points it `passesThrough`); a reference check is
a reference's exact `value`, written at the end of the document without changing it. An evaluation
`$$f(2)` is no reference a check can read: the cases write it in a paragraph and check what that
shows. A function written outside a graph draws its formula; most cases put the function in a
`<setup>` or a graph and check what a paragraph shows.

## Formula

### function.formula: the content is a formula in its variable, `x` unless written

**Statement.** A function's content is its formula, a math in its variable, `x` unless `variable`
or `variables` names another: written as text, as a `<math>`, or as a reference to a math or to
another function, whose formula it then is. `$f.formula` is the formula. A function with no content
is the function 0. Content that can't be read as an expression makes the formula a `<math>` of it is, `x^＿` for `x^` and
a blank for `x+(`, with the same warning (DIAGNOSTICS-2.8). A function of one variable has `numInputs` 1, and one whose formula is one value
has `numOutputs` 1. A list among a formula's content (a `<list>`, a `<sequence>`) is a type
mismatch, an error at it, with a blank there (LISTS-1.7). A function read where a math is read (the
content of a `<math>`) is its formula (VALUES-1.1).

```yaml case
name: a formula that can't be read is what a math of it is, with a warning
principle: DIAGNOSTICS-2.1
doenetML: |
    <setup><function name="f">x^</function><function name="g">x+(</function></setup>
    <p name="p">$f.formula|<math>$$f(2)</math>|$g.formula|<math>$$g(2)</math></p>
expect:
    showsOf: [{ name: p, shows: "x^{＿}|2^{＿}|＿|＿" }]
    diagnostics:
        - { level: warning, marks: '<function name="f">x^</function>' }
        - { level: warning, marks: '<function name="g">x+(</function>' }
expectedFailures:
    cells:
        ref: "#6023"
        reason: "an error, and no function"
        fails:
            - 'after the load: p shows'
            - 'after the load: no warning at "<function name=\"f\">x^</function>"'
            - 'after the load: no warning at "<function name=\"g\">x+(</function>"'
            - 'after the load: unexpected error cells-bad-math at "<function name=\"f\">x^</function>"'
            - 'after the load: unexpected error cells-bad-math at "<function name=\"g\">x+(</function>"'
    js:
        ref: "#6023"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<function name=\"f\">x^</function>"'
            - 'after the load: no warning at "<function name=\"g\">x+(</function>"'
```

```yaml case
name: the formula, the number of inputs and of outputs
doenetML: |
    <setup><function name="f">(x+1)(x-1)</function></setup>
    <p name="p">$f.formula</p>
expect:
    showsOf:
        - { name: p, shows: "(x + 1) (x - 1)" }
    references:
        - { ref: $f.numInputs, value: 1 }
        - { ref: $f.numOutputs, value: 1 }
```

```yaml case
name: a formula written as a math, or from another function
doenetML: |
    <setup>
      <function name="f"><math>x^2+1</math></function>
      <function name="g" variable="t">t^3</function>
      <function name="h">$g</function>
    </setup>
    <p name="p">$$f(2) $$h(2)</p>
expect:
    showsOf:
        - { name: p, shows: "5 8" }
```

```yaml case
name: with no formula the function is 0
doenetML: |
    <setup><function name="f"/></setup>
    <p name="p">$$f(2) $f.formula</p>
expect:
    showsOf:
        - { name: p, shows: "0 0" }
```

```yaml case
name: a function read as a math is its formula
doenetML: |
    <setup><function name="f">x^2+1</function></setup>
    <math name="m1">$f</math>
    <math name="m2">2$f</math>
expect:
    references:
        - { ref: $m1, value: "x^2+1" }
        - { ref: $m2, value: "2(x^2+1)" }
```

```yaml case
name: a formula written with references, tags and maths in its text
doenetML: |
    <setup>
      <number name="a">3</number><math name="b">2</math><math name="v">q</math>
      <function name="f1">$a/(1+e^(-x/$b))</function>
      <function name="f2"><number>3</number>/(1+e^(-x/<math>2</math>))</function>
      <function name="f3"><math>$a/(1+e^(-x/$b))</math></function>
      <function name="g" variable="$v">$v^$b sin(pi $v/$b)/100</function>
    </setup>
    <p name="p">$$f1(0) $$f2(0) $$f3(0)|$$g(3)</p>
    <math name="m1">$$f1(z)</math><math name="m2">$$f2(z)</math><math name="m3">$$f3(z)</math>
expect:
    showsOf:
        - { name: p, shows: "\\frac{3}{2} \\frac{3}{2} \\frac{3}{2}|-\\frac{9}{100}" }
    references:
        - { ref: $f1.numInputs, value: 1 }
        - { ref: $m1, value: "3/(1+e^(-z/2))" }
        - { ref: $m2, value: "3/(1+e^(-z/2))" }
        - { ref: $m3, value: "3/(1+e^(-z/2))" }
```

```yaml case
principle: VALUES-1.2
name: a formula that a case decides, with nothing shown the function 0
doenetML: |
    <booleanInput name="b"/>
    <setup>
      <function name="f"><math><conditionalContent><case condition="$b">x</case><else>x^2</else></conditionalContent></math></function>
      <function name="g">$f</function>
      <function name="h"><conditionalContent condition="$b">$f</conditionalContent></function>
    </setup>
    <p name="p">$$f(6), $$g(6), $$h(6)</p>
expect: { showsOf: [{ name: p, shows: "36, 36, 0" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "6, 6, 6" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "36, 36, 0" }] } }
```

```yaml case
principle: [LISTS-1.7, DIAGNOSTICS-2.1]
name: a list written in a formula is an error, with a blank there, and the function has no extrema
doenetML: |
    <setup><function name="f"><math>1</math><list type="number">3 1 2</list></function><function name="g"><math>1</math><sequence to="3"/></function><function name="h"><math>1</math><shuffle>1 2 3</shuffle></function><function name="k"><math>1</math><repeat for="1 2" valueName="v">$v</repeat></function></setup>
    <p name="p">$f.formula|$g.formula|$h.formula|$k.formula</p>
    <p name="q">$f.numExtrema $g.numExtrema $h.numExtrema $k.numExtrema</p>
expect:
    showsOf: [{ name: p, shows: "1 ＿|1 ＿|1 ＿|1 ＿" }, { name: q, shows: "0 0 0 0" }]
    diagnostics:
        - { level: error, marks: '<list type="number">3 1 2</list>' }
        - { level: error, marks: '<sequence to="3"/>' }
        - { level: error, marks: '<shuffle>1 2 3</shuffle>' }
        - { level: error, marks: '<repeat for="1 2" valueName="v">$v</repeat>' }
expectedFailures:
    js:
        ref: "#3311"
        reason: "a warning, with no error box"
        fails:
            - 'no error at "<list type=\"number\">3 1 2</list>"'
            - 'no error at "<sequence to=\"3\"/>"'
            - 'no error at "<shuffle>1 2 3</shuffle>"'
            - 'no error at "<repeat for=\"1 2\" valueName=\"v\">$v</repeat>"'
            - 'unexpected warning doenet-w0203 at "<list type=\"number\">3 1 2</list>"'
            - 'unexpected warning doenet-w0203 at "<sequence to=\"3\"/>"'
            - 'unexpected warning doenet-w0203 at "<shuffle>1 2 3</shuffle>"'
            - 'unexpected warning doenet-w0203 at "<repeat for=\"1 2\" valueName=\"v\">$v</repeat>"'
```

```yaml case
principle: VALUES-1.2
name: a math that holds a function with no formula is a blank, and so is a function whose formula it is
doenetML: |
    <booleanInput name="b"/>
    <setup>
      <function name="f"><math><function through="(0,1) (5,7)"/></math></function>
      <function name="g"><math><conditionalContent><case condition="$b"><function through="(0,1) (5,7)"/></case><else><function maxima="(3,1)"/></else></conditionalContent></math></function>
    </setup>
    <p name="p">$$f(3)|$$g(3)</p>
expect: { showsOf: [{ name: p, shows: "＿|＿" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "＿|＿" }] } }
```

### function.variables: `variable` or `variables` names the variable; any other symbol is a constant

**Statement.** `variable` (or `variables`, the same for one variable) names the function's
variable, a symbol, written as text or as a reference to a math holding one (ATTRIBUTES-1.2). A
symbol of the formula that isn't its variable is a constant: `<function variables="t">x^2</function>`
is `x^2` wherever it is evaluated. `variables` names several, one per input, and the function then
takes that many arguments, in that order. A variable that isn't a symbol (`variables="2"`) is an
error at `variables`, and the function is made as if it weren't written, its variable `x`
(DIAGNOSTICS-2.8). So is an empty `variables=""`: a function has a variable, so an empty list isn't
a value `variables` can have. A variable a reference gives that isn't a symbol is a warning there, or an
info at load where a reader can change it (DIAGNOSTICS-2.1, DIAGNOSTICS-2.9).

```yaml case
name: the variable named by variables, and a symbol that isn't it is a constant
doenetML: |
    <setup>
      <function name="f" variables="t">t^2</function>
      <function name="g" variables="t">x^2</function>
      <function name="h" variable="y">x/y</function>
    </setup>
    <p name="p">$$f(3) $$g(3) $$h(3)</p>
expect:
    showsOf:
        - { name: p, shows: "9 x^{2} \\frac{x}{3}" }
```

```yaml case
name: several variables take that many arguments, in order
doenetML: |
    <setup>
      <function name="f" variables="y x">x/y</function>
      <function name="g" variables="x y">(x+y, x-y)</function>
    </setup>
    <p name="p">$$f(3,7) $$g(3,4)</p>
expect:
    showsOf:
        - { name: p, shows: "\\frac{7}{3} ( 7, -1 )" }
    references:
        - { ref: $f.numInputs, value: 2 }
        - { ref: $g.numOutputs, value: 2 }
```

```yaml case
name: a variable written as a reference to a math
doenetML: |
    <setup>
      <math name="v">s</math>
      <function name="f" variables="$v">s^2+1</function>
    </setup>
    <p name="p">$$f(2)</p>
expect:
    showsOf:
        - { name: p, shows: "5" }
```

```yaml case
name: a variable that isn't a symbol is an error at variables, and the variable is x
doenetML: |
    <setup><function name="f" variables="2">x^2</function></setup>
    <p name="p">$$f(3)</p>
expect:
    showsOf:
        - { name: p, shows: "9" }
    diagnostics:
        - { level: error, marks: 'variables="2"' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "a warning at variables, not an error, and the variable is 2"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "variables=\"2\""'
            - 'after the load: unexpected warning doenet-w0017 at "variables=\"2\""'
```

```yaml case
name: an empty variables is an error at variables, and the variable is x
doenetML: |
    <setup><function name="f" variables="">x^2</function></setup>
    <p name="p">$$f(3)</p>
expect:
    showsOf:
        - { name: p, shows: "9" }
    diagnostics:
        - { level: error, marks: 'variables=""' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "no diagnostic"
        fails:
            - 'after the load: no error at "variables=\"\""'
```

```yaml case
name: a variable that is an expression is an error at the attribute written
doenetML: |
    <setup><function name="f" variables="sin(x)">x</function><function name="g" variable="cos(x)">2x</function></setup>
    <p name="p">$$f(3) $$g(3)</p>
expect:
    showsOf: [{ name: p, shows: "3 6" }]
    diagnostics:
        - { level: error, marks: 'variables="sin(x)"' }
        - { level: error, marks: 'variable="cos(x)"' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "a warning at the attribute, not an error, and the variable is the expression"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "variables=\"sin(x)\""'
            - 'after the load: no error at "variable=\"cos(x)\""'
            - 'after the load: unexpected warning doenet-w0017 at "variables=\"sin(x)\""'
            - 'after the load: unexpected warning doenet-w0017 at "variable=\"cos(x)\""'
```

```yaml case
principle: REFERENCES-1.5
name: an extend's variables are its own, more, fewer or in another order than its source's
doenetML: |
    <setup>
      <function name="f1">xyz</function>
      <function name="f2" extend="$f1" variables="x y"/>
      <function name="f3" extend="$f2" variables="x y z"/>
      <function name="f4" extend="$f3" variables="z y"/>
      <function name="f5" extend="$f4" variables="y"/>
    </setup>
    <p name="p">$$f1(a)|$$f2(a,b)|$$f3(a,b,c)|$$f4(a,b)|$$f5(a)</p>
    <p name="q">$f1.variables|$f2.variables|$f3.variables|$f4.variables|$f5.variables</p>
expect:
    showsOf:
        - { name: p, shows: "a y z|a b z|a b c|a b x|a x z" }
        - { name: q, shows: "x|x, y|x, y, z|z, y|y" }
    references:
        - { ref: $f4.numInputs, value: 2 }
        - { ref: $f5.numInputs, value: 1 }
```

```yaml case
name: a variable written as a reference to a text that isn't one symbol is a warning at variables, and the variable is x
principle: DIAGNOSTICS-2.1
doenetML: |
    <setup><text name="v">x y</text><function name="f" variables="$v">x+y</function></setup>
    <p name="p">$$f(1)</p>
expect: { showsOf: [{ name: p, shows: "y + 1" }], diagnostics: [{ level: warning, marks: 'variables="$v"' }] }
expectedFailures:
    js:
        ref: "#4292"
        reason: "the function's variable is the text"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#5354"
        reason: "no diagnostic, and a blank"
        fails:
            - "after the load: p shows"
            - 'no warning at "variables=\"$v\""'
```

### function.from-function: a function made from another is that function, in its variable unless one is written

**Statement.** A function whose content is a reference to another function is that function: it has
its variables and its domain. A `domain` written on it is its own, narrower or wider than the
other's, as on an extend (function.domain). With `variable` or `variables` written on it, a function
that has a formula is that formula in the variable written, so a symbol of it that isn't the
variable is a constant (function.variables): made from `st^3` in `t`, `<function
variable="s">$f</function>` is `st^3` in `s`, as it is when made from `$f.formula`. One interpolated
through points (function.interpolated) has no formula, only values, so `<function
variable="y">$f</function>` is the same function, of `y`.

```yaml case
name: it keeps the variable and the domain of the function it is made from, and an extend does too
doenetML: |
    <setup>
      <function name="f" variables="t">st^3</function>
      <function name="g">$f</function>
      <function name="h" extend="$g"/>
      <function name="k" domain="[0,1]">x^2</function>
      <function name="l">$k</function>
    </setup>
    <p name="p">$$f(u)|$$g(u)|$$h(u)|$$l(1) $$l(2)</p>
    <p name="q">$f.variable $g.variable $h.variable</p>
expect:
    showsOf:
        - { name: p, shows: "s u^{3}|s u^{3}|s u^{3}|1 ＿" }
        - { name: q, shows: "t t t" }
```

```yaml case
name: a variable written on a function made from one with a formula says which symbol of the formula it is
doenetML: |
    <setup>
      <function name="f" variables="t">st^3</function>
      <function name="g" variable="s">$f</function>
      <function name="h" variable="s">$f.formula</function>
      <function name="k" extend="$h"/>
    </setup>
    <math name="mg">$$g(u)</math><math name="mh">$$h(u)</math><math name="mk">$$k(u)</math>
    <p name="q">$g.variable $h.variable $k.variable</p>
expect:
    showsOf: [{ name: q, shows: "s s s" }]
    references:
        - { ref: $mg, value: "u t^3" }
        - { ref: $mh, value: "u t^3" }
        - { ref: $mk, value: "u t^3" }
expectedFailures:
    js:
        ref: "#4863"
        reason: "the function made from a reference is evaluated in the variable of its source"
        fails:
            - "after the load: $mg is"
```

```yaml case
principle: function.interpolated
name: a function interpolated through points is the same function of the variable written
doenetML: |
    <setup>
      <function name="f" minima="(2)"/>
      <function name="f2">$f</function>
      <function name="f3" variables="s">$f</function>
      <function name="f4" extend="$f3"/>
      <function name="g" variable="x_1" minima="(2)"/>
      <function name="h" variable="x_2">$g</function>
      <derivative name="d">$f3</derivative><derivative name="dh">$h</derivative>
      <function name="k" variable="y">$f3</function>
      <derivative name="ds" derivVariable="s">$f3</derivative><derivative name="dx" derivVariable="x">$f3</derivative><derivative name="dyy" derivVariables="y y">$k</derivative>
    </setup>
    <p name="p">$$f(0) $$f(1) $$f(2)|$$f2(0) $$f2(1) $$f2(2)|$$f3(0) $$f3(1) $$f3(2)|$$f4(0) $$f4(1) $$f4(2)|$$h(1) $$h(2)|$$d(1) $$dh(1)</p>
    <p name="r">$$k(1) $$k(2)|$$ds(1) $$dx(1) $$dyy(1)</p>
    <p name="q">$f.variable $f2.variable $f3.variable $f4.variable</p>
expect:
    showsOf:
        - { name: p, shows: "2 3 6|2 3 6|2 3 6|2 3 6|3 6|2 2" }
        - { name: r, shows: "3 6|2 0 2" }
        - { name: q, shows: "x x s s" }
```

```yaml case
name: a domain written on it is its own, narrower or wider, as an extend's is
doenetML: |
    <graph><function name="f" domain="[0,1]">x^2</function><function name="g" domain="[0,3]">$f</function><function name="h" extend="$f" domain="[0,3]"/><function name="k" domain="[0,0.5]">$f</function></graph>
    <p name="p">$$f(0.5) $$f(2)|$$g(2) $$g(4)|$$h(2) $$h(4)|$$k(0.5) $$k(1)</p>
expect:
    showsOf: [{ name: p, shows: "0.25 ＿|4 ＿|4 ＿|0.25 ＿" }]
    renders: { g: { extent: [0, 3], passesThrough: [[2, 4]] }, k: { extent: [0, 0.5] } }
expectedFailures:
    js:
        ref: "#5270"
        reason: "the values keep the domain of the function it is made from"
        fails:
            - "after the load: p shows"
            - "after the load: renders g: passesThrough"
```

### function.several-inputs: `numInputs` counts its inputs, and `domain` has one interval for each

**Statement.** `numInputs` gives a function several inputs. Its variables are those `variables`
names, in order; the rest have names of their own: `x`, then `x` and `y`, then `x`, `y` and `z`, and
from four on `x_1`, `x_2`, …. With fewer named than `numInputs`, each one left is what it would be
with none named, `numInputs="4" variables="x y z"` having the variables `x`, `y`, `z` and `x_4`, but
for a name already taken: `numInputs="2" variables="y"` has `y` and `x_2`. With more named than `numInputs`, the first ones are its
variables, and the rest are constants, with a warning at `variables` (DIAGNOSTICS-2.1). With no `numInputs`, there are as
many as `variables` names. `$f.numInputs` and `$f.variables` are the count and the
names. A count written as anything but a whole number from 1 is an error at `numInputs`, read as not
written (DIAGNOSTICS-2.8). An extend that writes `numInputs` has that many (REFERENCES-1.5), and so
has a function made from another (function.from-function): it keeps the other's variables and their
intervals, those added come after them, and those left out are constants. `domain` is then a list of
intervals, one per input in order, and an evaluation at numbers is a blank when any of them is
outside its interval; with a symbol for any input it is the formula (function.domain). A list with
fewer or more intervals than inputs, or with an entry that isn't an interval, is an error at `domain`, and
the function is defined everywhere (function.domain-invalid); where a reader can change
`numInputs`, so that there are too few, it is an info there, at load (DIAGNOSTICS-2.9).

```yaml case
name: more variables than inputs is a warning at variables, and those past the count are constants
principle: DIAGNOSTICS-2.1
doenetML: |
    <setup><function name="f" numInputs="2" variables="x y z">x+y+z</function><function name="g" numInputs="1" variables="s t">s t</function></setup>
    <p name="p">$f.numInputs $f.variables|$$f(1,2)|$g.variables|$$g(3)</p>
expect:
    showsOf: [{ name: p, shows: "2 x, y|z + 3|s|3 t" }]
    diagnostics: [{ level: warning, marks: 'variables="x y z"' }, { level: warning, marks: 'variables="s t"' }]
expectedFailures:
    cells:
        ref: "#6023"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "variables=\"x y z\""'
            - 'after the load: no warning at "variables=\"s t\""'
    js:
        ref: "#6023"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "variables=\"x y z\""'
            - 'after the load: no warning at "variables=\"s t\""'
```

```yaml case
name: the variables of one to four inputs, named or not
doenetML: |
    <setup>
      <function name="f1" numInputs="1">3x</function>
      <function name="f2" numInputs="2">x-y</function>
      <function name="g2" numInputs="2" variables="q r">q-r</function>
      <function name="h2" variables="q r">q-r</function>
      <function name="k2" numInputs="2" variables="y">y</function>
      <function name="f3" numInputs="3">z(x-y)</function>
      <function name="f4" numInputs="4">x_3(x_1-x_2)+x_4</function>
    </setup>
    <p name="p">$$f1(5)|$$f2(5,3)|$$g2(5,3)|$$h2(5,3)|$$f3(5,3,7)|$$f4(5,3,7,1)</p>
    <p name="q">$f1.variables|$f2.variables|$g2.variables|$k2.variables|$f3.variables|$f4.variables</p>
expect:
    showsOf:
        - { name: p, shows: "15|2|2|2|14|15" }
        - { name: q, shows: "x|x, y|q, r|y, x_{2}|x, y, z|x_{1}, x_{2}, x_{3}, x_{4}" }
    references:
        - { ref: $f1.numInputs, value: 1 }
        - { ref: $h2.numInputs, value: 2 }
        - { ref: $f4.numInputs, value: 4 }
```

```yaml case
name: four inputs with three of them named
doenetML: |
    <setup><function name="f" numInputs="4" variables="x y z">z(x-y)+x_4</function><function name="g" numInputs="4" variables="x y z" domain="[-5,1] [2,4) (4,7] (-8,-4)">x+y+z+x_4</function></setup>
    <p name="p">$$f(5,3,7,1)|$$g(-5,2,7,-4) $$g(-5,2,7,-5)</p>
    <p name="q">$f.variables</p>
expect:
    showsOf:
        - { name: p, shows: "15|＿ -1" }
        - { name: q, shows: "x, y, z, x_{4}" }
```

```yaml case
name: numInputs from a number a reader can change follows it, and the function takes as many arguments
principle: [ATTRIBUTES-1.2, LISTS-1.7]
doenetML: |
    <number name="n">2</number><mathInput name="mi" bindValueTo="$n"/><setup><function name="f" numInputs="$n">x+y</function></setup>
    <p name="p">$f.numInputs|$$f(1,2)|$$f(1)</p>
expect: { showsOf: [{ name: p, shows: "2|3|＿" }], diagnostics: [{ level: info, marks: 'numInputs="$n"' }, { level: info, marks: "$$f(1,2)" }, { level: info, marks: "$$f(1)" }] }
steps:
    - { do: typeMath, name: mi, value: "3", expect: { showsOf: [{ name: p, shows: "3|＿|＿" }] } }
    - { do: typeMath, name: mi, value: "1", expect: { showsOf: [{ name: p, shows: "1|＿|y + 1" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "1|＿|y + 1" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "numInputs=\"$n\""'
            - 'after the load: no info at "$$f(1,2)"'
            - 'after step 2 (typeMath): no info at "$$f(1)"'
            - 'after step 3 (reload): no info at "$$f(1)"'
```

```yaml case
name: numInputs from the numOutputs of the function, of its extend or of another is that count
principle: ATTRIBUTES-1.2
doenetML: |
    <setup>
      <function name="f" numInputs="$f.numOutputs" variables="x y">(x+y, x-y)</function><function name="g" extend="$f"/>
      <function name="h" numInputs="$k.numOutputs" variables="x y">(x+y, x-y)</function><function name="k" extend="$h"/>
      <function name="v">(2x,2)</function><function name="j" numInputs="$v.numOutputs">x+y</function>
    </setup>
    <p name="p">$f.numInputs|$$f(3,1)|$$g(5,2)</p><p name="q">$k.numInputs|$$h(3,1)|$$k(5,2)</p><p name="r">$j.numInputs|$$j(1,2)</p>
expect: { showsOf: [{ name: p, shows: "2|(4, 2)|(7, 3)" }, { name: q, shows: "2|(4, 2)|(7, 3)" }, { name: r, shows: "2|3" }] }
```

```yaml case
principle: REFERENCES-1.5
name: an extend's numInputs is its own
doenetML: |
    <setup>
      <function name="f1">xyz</function>
      <function name="f2" extend="$f1" numInputs="2"/>
      <function name="f3" extend="$f2" numInputs="3"/>
    </setup>
    <p name="p">$$f1(a)|$$f2(a,b)|$$f3(a,b,c)</p>
    <p name="q">$f1.variables|$f2.variables|$f3.variables</p>
expect:
    showsOf:
        - { name: p, shows: "a y z|a b z|a b c" }
        - { name: q, shows: "x|x, y|x, y, z" }
```

```yaml case
principle: function.domain
name: a domain of one interval per input, open or closed at each end
doenetML: |
    <setup>
      <function name="f" variables="q r" domain="(-4,2] [1,3)">q+r</function>
      <function name="g" variables="q r s" domain="(2,5) [-4,4] [-3,-1)">q+r+s</function>
    </setup>
    <p name="p">$$f(-4,2) $$f(3,2) $$f(0,3) $$f(2,1) $$f(-3,2) $$f(-4,w)|$$g(5,3,-3) $$g(4,3,-3) $$g(3,2,-1) $$g(3,2,-2)</p>
expect: { showsOf: [{ name: p, shows: "＿ ＿ ＿ 3 -1 w - 4|＿ 4 ＿ 3" }] }
```

```yaml case
name: a domain with too few intervals for a numInputs a reader can change is an info at it, at load, and the function is defined everywhere while there are too few
principle: [function.domain-invalid, DIAGNOSTICS-2.9]
doenetML: |
    <number name="n">2</number><mathInput name="mi" bindValueTo="$n"/><setup><function name="f" numInputs="$n" domain="(0,1)">x+y</function></setup>
    <p name="p">$f.numInputs|$$f(9,9)|$$f(0.5)</p>
expect: { showsOf: [{ name: p, shows: "2|18|＿" }], diagnostics: [{ level: info, marks: 'numInputs="$n"' }, { level: info, marks: 'domain="(0,1)"' }, { level: info, marks: "$$f(9,9)" }, { level: info, marks: "$$f(0.5)" }] }
steps:
    - { do: typeMath, name: mi, value: "1", expect: { showsOf: [{ name: p, shows: "1|＿|y + 0.5" }] } }
    - { do: typeMath, name: mi, value: "2", expect: { showsOf: [{ name: p, shows: "2|18|＿" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "numInputs=\"$n\""'
            - 'after step 1 (typeMath): no info at "domain=\"(0,1)\""'
            - 'after the load: no info at "$$f(9,9)"'
            - 'after step 2 (typeMath): no info at "$$f(9,9)"'
            - 'after step 1 (typeMath): no info at "$$f(0.5)"'
```

```yaml case
principle: [function.domain-invalid, DIAGNOSTICS-2.8]
name: too few intervals, or an entry that isn't one, is an error, and an empty domain a warning
doenetML: |
    <setup>
      <function name="f1" numInputs="2" domain="(3,4)">x+y</function>
      <function name="f2" numInputs="2" domain="(3,4,5) (6,7)">x+y</function>
      <function name="f3" numInputs="2" domain="">x+y</function>
      <function name="f4" domain="(3,4,5)">x</function>
      <function name="f5" domain="(">x</function>
    </setup>
    <p name="p">$$f1(9,9) $$f2(9,9) $$f3(9,9) $$f4(9) $$f5(9)</p>
expect:
    showsOf: [{ name: p, shows: "18 18 18 9 9" }]
    diagnostics:
        - { level: error, marks: 'domain="(3,4)"' }
        - { level: error, marks: 'domain="(3,4,5) (6,7)"' }
        - { level: warning, marks: 'domain=""' }
        - { level: error, marks: 'domain="(3,4,5)"' }
        - { level: error, marks: 'domain="("' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "warnings at domain, not one error"
        fails:
            - 'after the load: no error at "domain=\"(3,4)\""'
            - 'after the load: no error at "domain=\"(3,4,5) (6,7)\""'
            - 'after the load: no error at "domain=\"(3,4,5)\""'
            - 'after the load: no error at "domain=\"(\""'
            - 'after the load: unexpected warning doenet-i0058 at "domain=\"(\""'
            - 'after the load: unexpected warning doenet-w0038 at "domain=\"(3,4)\""'
            - 'after the load: unexpected warning doenet-w0039 at "domain=\"(3,4,5) (6,7)\""'
            - 'after the load: unexpected warning doenet-w0039 at "domain=\"(3,4,5)\""'
            - 'after the load: unexpected warning doenet-w0106 at "domain=\"(\""'
            - 'after the load: unexpected warning doenet-w0038 at "domain=\"(\""'
```

```yaml case
principle: function.from-function
name: a function given more inputs than the one it is made from doesn't use the others
doenetML: |
    <setup>
      <function name="f">x^2</function>
      <function name="g" numInputs="2">$f</function>
      <function name="fy" variable="y">y^2</function>
      <function name="gy" numInputs="2">$fy</function>
      <function name="f3" variables="x y z">x+y+z</function>
      <function name="g3" numInputs="4">$f3</function>
    </setup>
    <p name="p">$$g(3,5), $$g3(1,2,3,4), $$gy(3,5)</p>
    <p name="q">$g.variables|$g3.variables|$gy.variables</p>
expect: { showsOf: [{ name: p, shows: "9, 6, 9" }, { name: q, shows: "x, y|x, y, z, x_{4}|y, x_{2}" }] }
```

```yaml case
principle: function.from-function
name: a function given more inputs than the one it is made from keeps its domain for the inputs they share
doenetML: |
    <setup>
      <function name="f" variables="x y z" domain="(0,1) (0,2) (0,3)">x+y+z</function>
      <function name="g" variables="x y z w">$f</function>
      <function name="h" domain="(0,1)">x</function>
      <function name="k" numInputs="2">$h</function>
    </setup>
    <p name="p">$$g(0.5,1.5,2.5,9) $$g(0.5,1.5,3.5,9)</p>
    <p name="q">$$k(0.5,9) $$k(9,9)</p>
expect:
    showsOf:
        - { name: p, shows: "4.5 ＿" }
        - { name: q, shows: "0.5 ＿" }
expectedFailures:
    js:
        ref: "#5203"
        reason: "the domain of a function of one variable is ignored"
        fails:
            - "after the load: q shows"
```

```yaml case
principle: function.from-function
name: a function given fewer inputs than the one it is made from keeps their intervals of its domain, and the other variables are constants
doenetML: |
    <setup>
      <function name="f" variables="x y z" domain="(0,1) (0,2) (0,3)">x+y+z</function>
      <function name="g" numInputs="2">$f</function>
    </setup>
    <p name="p">$$g(0.5,1.5) $$g(0.5,2.5)</p>
expect: { showsOf: [{ name: p, shows: "z + 2 ＿" }] }
expectedFailures:
    js:
        ref: "#5203"
        reason: "the document stops at the evaluation"
        fails:
            - "does not load"
```

```yaml case
name: with its variables and its formula from a reader's inputs, numInputs and numOutputs follow them
principle: [function.several-inputs, function.outputs]
doenetML: |
    <mathInput list name="v" prefill="x,y"/><mathInput name="e" prefill="(x+y, x-y)"/><setup><function name="f" variables="$v">$e</function></setup>
    <p name="p">$f.numInputs $f.numOutputs</p>
expect: { showsOf: [{ name: p, shows: "2 2" }], diagnostics: [{ level: info, marks: 'variables="$v"' }] }
steps:
    - { do: typeMath, name: v, value: "x,y,z", expect: { showsOf: [{ name: p, shows: "3 2" }] } }
    - { do: typeMath, name: e, value: "(x,y,z,x)", expect: { showsOf: [{ name: p, shows: "3 4" }] } }
    - { do: typeMath, name: v, value: "z", expect: { showsOf: [{ name: p, shows: "1 4" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave the variables unusable, and nothing says so at load"
        fails:
            - 'no info at "variables=\"$v\""'
```

### function.outputs: a formula that is a tuple or a vector gives the function several outputs

**Statement.** A function whose formula is a tuple, `(x^2, x^3)`, or a vector, `⟨x^2, x^3⟩`, has an
output for each of its entries, and `$f.numOutputs` counts them, whatever its number of inputs. Its
value at an input is the tuple or the vector of the entries' values (function.evaluate). Writing
`numOutputs` with that count changes nothing. Written as any other, it is an error at the attribute,
read as not written (DIAGNOSTICS-2.8); from a value a reader can change, it is an info at load, and
read as not written while it is another (DIAGNOSTICS-2.9). So it is beside a formula a reader types,
whose number of outputs is theirs to change: `numOutputs="2"` has an info at load.

```yaml case
name: two and three outputs, of one input and of two
doenetML: |
    <setup>
      <function name="f">(x^2, x^3)</function>
      <function name="g" variables="t" numOutputs="2">(t^2, t^3)</function>
      <function name="h" variable="t">(t^2, t^3, t^4)</function>
      <function name="k" numInputs="2">(x^2y^3, x^3y^2)</function>
    </setup>
    <p name="p">$$f(-5) $$f(3)|$$g(-5)|$$h(3)|$$k(-5,2) $$k(3,-4)</p>
    <math name="fz">$$f(z)</math><math name="hz">$$h(z)</math><math name="kz">$$k(z,w)</math>
expect:
    showsOf:
        - { name: p, shows: "( 25, -125 ) ( 9, 27 )|( 25, -125 )|( 9, 27, 81 )|( 200, -500 ) ( -576, 432 )" }
    references:
        - { ref: $f.numInputs, value: 1 }
        - { ref: $f.numOutputs, value: 2 }
        - { ref: $g.numOutputs, value: 2 }
        - { ref: $h.numOutputs, value: 3 }
        - { ref: $k.numInputs, value: 2 }
        - { ref: $k.numOutputs, value: 2 }
        - { ref: $fz, value: "(z^2, z^3)" }
        - { ref: $hz, value: "(z^2, z^3, z^4)" }
        - { ref: $kz, value: "(z^2 w^3, z^3 w^2)" }
```

```yaml case
name: numOutputs from a number a reader can change is an info at load, and read as not written while it isn't the formula's count
principle: [ATTRIBUTES-1.2, DIAGNOSTICS-2.9]
doenetML: |
    <number name="n">2</number><mathInput name="mi" bindValueTo="$n"/><setup><function name="f" numOutputs="$n">(x, x+1)</function></setup>
    <p name="p">$f.numOutputs</p>
expect: { showsOf: [{ name: p, shows: "2" }], diagnostics: [{ level: info, marks: 'numOutputs="$n"' }] }
steps:
    - { do: typeMath, name: mi, value: "3", expect: { showsOf: [{ name: p, shows: "2" }] } }
expectedFailures:
    js:
        ref: "#3949, #5422"
        reason: "no info at load where a reader could cause it, and the count is taken as it is"
        fails:
            - 'no info at "numOutputs=\"$n\""'
            - "after step 1 (typeMath): p shows"
```

```yaml case
name: numOutputs beside a formula a reader types is an info at load, and read as not written while the formula has another count
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="mi" prefill="(x,2x)"/><setup><function name="f" numOutputs="2">$mi</function></setup>
    <p name="p">$$f(3) | $f.numOutputs</p>
expect: { showsOf: [{ name: p, shows: "(3,6) | 2" }], diagnostics: [{ level: info, marks: 'numOutputs="2"' }] }
steps:
    - { do: typeMath, name: mi, value: "x", expect: { showsOf: [{ name: p, shows: "3 | 1" }] } }
    - { do: typeMath, name: mi, value: "(x,1,2)", expect: { showsOf: [{ name: p, shows: "(3,1,2) | 3" }] } }
    - { do: typeMath, name: mi, value: "(x,3)", expect: { showsOf: [{ name: p, shows: "(3,3) | 2" }] } }
expectedFailures:
    js:
        ref: "#3949, #5422"
        reason: "no info at load where a reader could cause it, and the count is taken as it is"
        fails:
            - 'no info at "numOutputs=\"2\""'
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
```

```yaml case
name: a numInputs or a numOutputs the function can't have is an error at it, read as not written
principle: DIAGNOSTICS-2.8
doenetML: |
    <setup>
      <function name="f" numInputs="0">x</function><function name="f1" numInputs="-1">x</function><function name="f2" numInputs="1.5">x</function>
      <function name="g" numOutputs="3">(x,x^2)</function><function name="g1" numOutputs="1">(x,x^2)</function><function name="g2" numOutputs="2">x</function><function name="g0" numOutputs="0">x</function>
      <function name="k" numInputs="1" numOutputs=" 2 ">(x,x^2)</function>
    </setup>
    <p name="p">$f.numInputs, $$f(2)|$f1.numInputs|$f2.numInputs|$k.numInputs</p><p name="q">$g.numOutputs|$$g(2)|$g1.numOutputs|$$g1(2)|$g2.numOutputs|$$g2(2)|$g0.numOutputs|$k.numOutputs</p>
expect:
    showsOf: [{ name: p, shows: "1, 2|1|1|1" }, { name: q, shows: "2|(2, 4)|2|(2, 4)|1|2|1|2" }]
    diagnostics:
        - { level: error, marks: 'numInputs="0"' }
        - { level: error, marks: 'numInputs="-1"' }
        - { level: error, marks: 'numInputs="1.5"' }
        - { level: error, marks: 'numOutputs="3"' }
        - { level: error, marks: 'numOutputs="1"' }
        - { level: error, marks: 'numOutputs="2"' }
        - { level: error, marks: 'numOutputs="0"' }
expectedFailures:
    js:
        ref: "#5422"
        reason: "each count is taken as written, with no error"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: no error at "numInputs=\"0\""'
            - 'after the load: no error at "numInputs=\"-1\""'
            - 'after the load: no error at "numInputs=\"1.5\""'
            - 'after the load: no error at "numOutputs=\"3\""'
            - 'after the load: no error at "numOutputs=\"1\""'
            - 'after the load: no error at "numOutputs=\"2\""'
            - 'after the load: no error at "numOutputs=\"0\""'
            - 'after the load: unexpected warning doenet-w0249 at "$$f(2)"'
```

```yaml case
name: a formula written as a vector
doenetML: |
    <setup><function name="f" variables="s t">⟨s^2t^3, s^3t^2, st⟩</function></setup>
    <math name="m">$$f(-5,2)</math><math name="n">$$f(z,w)</math>
expect:
    references:
        - { ref: $f.numInputs, value: 2 }
        - { ref: $f.numOutputs, value: 3 }
        - { ref: $m.x, value: 200 }
        - { ref: $m.y, value: -500 }
        - { ref: $m.z, value: -10 }
        - { ref: $n.x, value: "z^2 w^3" }
        - { ref: $n.z, value: "z w" }
```

```yaml case
name: a formula that evaluates a function whose formula is a tuple has the tuple's outputs, alone or in a sum, numerical too
doenetML: |
    <setup><function name="f">(x^2,x^3)</function><function name="g">$$f(x)</function><function name="h">$$f(x)+2$$f(x+1)</function></setup>
    <setup><function name="k" variables="x y">(x+y,x y)</function><function name="u" variables="x y">$$k(x,y)</function><function name="v" variables="x y"><evaluate function="$k" input="y x+1"/></function></setup>
    <setup><function name="n" symbolic="false">(x^2,x^3)</function><function name="w" symbolic="false">$$n(x)</function></setup>
    <p name="p">$$g(2) $$h(2) $$u(1,2) $$v(1,2)|$g.numOutputs $h.numOutputs $u.numOutputs $v.numOutputs</p><p name="q">$$w(2) $w.numOutputs</p>
expect: { showsOf: [{ name: p, shows: "(4, 8) (22, 62) (3, 2) (4, 4)|2 2 2 2" }, { name: q, shows: "(4, 8) 2" }] }
expectedFailures:
    js:
        ref: "#5834"
        reason: "a sum has 1 output"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#5834"
        reason: "each has 1 output, and the numerical one is NaN"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
```

```yaml case
name: a numerical function evaluating a function of several outputs has those outputs
principle: evaluate.symbolic
doenetML: |
    <setup><function name="v">(2x, x^2)</function><function name="g" symbolic="false"><evaluate function="$v" input="x"/></function></setup>
    <p name="p">$$g(3)</p>
expect:
    showsOf: [{ name: p, shows: "(6, 9)" }]
expectedFailures:
    cells:
        ref: "#2851"
        reason: "it is NaN, with no diagnostic"
        fails:
            - "after the load: p shows"
```

```yaml case
principle: [ATTRIBUTES-1.2, DIAGNOSTICS-2.9]
name: numOutputs from a math input is an info at load, and read as not written while it isn't the formula's count
doenetML: |
    <mathInput name="n" prefill="2"/><setup><function name="f" numOutputs="$n">(x, x+1)</function></setup>
    <p name="p">$f.numOutputs|$$f(3)</p>
expect: { showsOf: [{ name: p, shows: "2|( 3, 4 )" }], diagnostics: [{ level: info, marks: 'numOutputs="$n"' }] }
steps:
    - { do: typeMath, name: n, value: "3", expect: { showsOf: [{ name: p, shows: "2|( 3, 4 )" }] } }
expectedFailures:
    js:
        ref: "#3949, #5422"
        reason: "no info at load, and the count is taken as it is"
        fails:
            - 'no info at "numOutputs=\"$n\""'
            - "after step 1 (typeMath): p shows"
    cells:
        ref: "#5422"
        reason: "the function is refused"
        fails:
            - "after the load: p shows"
            - 'no info at "numOutputs=\"$n\""'
            - 'unexpected error cells-banned at "<function'
            - "after step 1 (typeMath): p shows"
```

### function.formula-follows: a formula written from a value follows it, and a reload keeps it

**Statement.** A formula that holds a reference (to a number, a math, a math input) is computed
from it, and computed again when it changes (VALUES-1.1): an evaluation and the curve drawn in a
graph follow it. A reload shows what was shown before (SAVING-2.1).

```yaml case
name: a formula holding a math input follows what is typed, and a reload keeps it
doenetML: |
    <mathInput name="a" prefill="2"/>
    <setup><function name="f">$a x^2</function></setup>
    <p name="p">$$f(3)</p>
expect:
    showsOf:
        - { name: p, shows: "18" }
steps:
    - do: typeMath
      name: a
      value: "5"
      expect:
          showsOf:
              - { name: p, shows: "45" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "45" }
```

```yaml case
name: a formula that is a math input's value
doenetML: |
    <mathInput name="mi" prefill="x^2"/>
    <setup><function name="f">$mi</function></setup>
    <p name="p">$$f(3)</p>
expect:
    showsOf:
        - { name: p, shows: "9" }
steps:
    - do: typeMath
      name: mi
      value: x+1
      expect:
          showsOf:
              - { name: p, shows: "4" }
```

```yaml case
name: the curve drawn follows the formula
doenetML: |
    <mathInput name="a" prefill="1"/>
    <graph><function name="f">$a x^2</function></graph>
expect:
    renders:
        f: { kind: curve, passesThrough: [[1, 1], [2, 4]] }
steps:
    - do: typeMath
      name: a
      value: "2"
      expect:
          renders:
              f: { passesThrough: [[1, 2], [2, 8]] }
    - do: reload
      expect:
          renders:
              f: { passesThrough: [[1, 2], [2, 8]] }
```

```yaml case
name: a function whose formula is a math input's value is evaluated again in every iteration of a repeat as it changes
doenetML: |
    <mathInput name="mi" prefill="t^2"/><setup><function name="f" variables="t">$mi</function></setup><p name="p"><repeat for="1 2 3" valueName="v"><number>$$f($v)+<abs>$v-2</abs></number></repeat></p>
expect: { showsOf: [{ name: p, shows: "2, 4, 10" }] }
steps:
    - { do: typeMath, name: mi, value: "3t", expect: { showsOf: [{ name: p, shows: "4, 6, 10" }] } }
```

## Evaluating

### function.evaluate: `$$f(2)` is the formula at 2, simplified

**Statement.** `$$f(a)` is the function's formula with its variable replaced by `a`, simplified: a
number gives a number (`$$f(2)` of `x^2+1` is `5`), a symbol a formula in it (`$$f(z)` is `z^2+1`),
and a function whose formula is a tuple gives a tuple. It is that value wherever it is written, in a
paragraph, in a `<number>`, in a `<math>`. An argument that is a reference is computed again when it
changes (VALUES-1.1). More arguments than the function has inputs is a blank, with an error at the
evaluation (LISTS-1.7), and so are fewer: `$$f()` has none, too few for a function of one input or
more. `$$f` with no parentheses after it evaluates nothing: it is an error, not `$f` (NAMES-1.3).

```yaml case
name: a number, a symbol and an expression as the argument
doenetML: |
    <setup><function name="f">x^2+3x-2</function></setup>
    <p name="p">$$f(3)|$$f(z)|$$f(x)</p>
expect:
    showsOf:
        - { name: p, shows: "16|z^{2} + 3 z - 2|x^{2} + 3 x - 2" }
```

```yaml case
name: an evaluation in a number and in a math is the simplified value
doenetML: |
    <setup><function name="f">x^2+1</function></setup>
    <p name="p"><number>$$f(2)</number> <math>$$f(2)</math> <math>$$f(2)+1</math></p>
expect:
    showsOf:
        - { name: p, shows: "5 5 5 + 1" }
```

```yaml case
principle: [evaluate.symbolic, REFERENCES-1.5]
name: symbolic or numerical, as the function or an extend of it writes
doenetML: |
    <setup><function name="a" symbolic="false">sin(x)</function><function name="b" extend="$a" symbolic/><function name="c" extend="$b" symbolic="false"/><function name="d">sin(x)</function><function name="e" extend="$d" symbolic="false"/><function name="f" extend="$e" symbolic/></setup>
    <p name="p">$$a(1)|$$b(1)|$$c(1)|$$d(1)|$$e(1)|$$f(1)</p>
expect:
    showsOf: [{ name: p, shows: "0.841|\\sin(1)|0.841|\\sin(1)|0.841|\\sin(1)" }]
    references:
        - { ref: $a.symbolic, value: false }
        - { ref: $b.symbolic, value: true }
        - { ref: $d.symbolic, value: true }
        - { ref: $e.symbolic, value: false }
```

```yaml case
name: an argument from a math input follows what is typed
doenetML: |
    <setup><function name="f">x^2</function></setup>
    <mathInput name="a" prefill="2"/>
    <p name="p">$$f($a)</p>
expect:
    showsOf:
        - { name: p, shows: "4" }
steps:
    - do: typeMath
      name: a
      value: "5"
      expect:
          showsOf:
              - { name: p, shows: "25" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "25" }
```

```yaml case
name: too many arguments is a blank, with an error
doenetML: |
    <setup><function name="f">x^2</function></setup>
    <p name="p">$$f(1,2)</p>
expect:
    showsOf:
        - { name: p, shows: "＿⟦⟧" }
    diagnostics:
        - { level: error, marks: "$$f(1,2)" }
expectedFailures:
    cells:
        ref: "#5981"
        reason: "a wrong number of arguments is a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$$f(1,2)"'
            - 'after the load: unexpected warning doenet-w0249 at "$$f(1,2)"'
    js:
        ref: "#5981"
        reason: "a wrong number of arguments is a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$$f(1,2)"'
            - 'after the load: unexpected warning doenet-w0249 at "$$f(1,2)"'
```

```yaml case
name: a tag or a function call written as an argument, first or last, is the argument, and a comment beside it isn't shown
doenetML: |
    <setup><function name="f" variables="x">x^2</function><function name="g" variables="a b">a+b</function></setup>
    <p>$$f(3)|$$f(<math>3</math>)|$$f(<!-- c --><math>3</math>)</p>
    <p>$$g($$f(<math>3</math>), 1)|$$g(1, $$f(<math>3</math>))</p>
expect: { shows: "9|9|9 10|10" }
```

```yaml case
name: with no arguments between the parentheses an evaluation has too few, a blank with an error, for a function of two inputs or of one
principle: [LISTS-1.7, DIAGNOSTICS-2.1]
doenetML: |
    <setup><function name="f" variables="x y">x+y</function><function name="g">2x</function></setup>
    <p name="p">$$f()|$$g()|$$g(1)</p>
expect:
    showsOf: [{ name: p, shows: "＿⟦⟧|＿⟦⟧|2" }]
    diagnostics: [{ level: error, marks: "$$f()" }, { level: error, marks: "$$g()" }]
expectedFailures:
    cells:
        ref: "#5981"
        reason: "a wrong number of arguments is a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$$f()"'
            - 'after the load: no error at "$$g()"'
            - 'after the load: unexpected warning doenet-e0072 at "$$f()"'
            - 'after the load: unexpected warning doenet-e0072 at "$$g()"'
    js:
        ref: "#2851, #5981"
        reason: "a function of one input is given a blank, with no warning; a wrong number of arguments is a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$$f()"'
            - 'after the load: no error at "$$g()"'
            - 'after the load: unexpected warning doenet-w0249 at "$$f()"'
```

```yaml case
name: a function whose formula evaluates one of three variables, with a domain or without, at its own variable and numbers, has the values and the maximum of the formula written directly
principle: [function.evaluate, function.extrema]
doenetML: |
    <setup>
        <function name="n" variables="x mu sigma">1/(sigma*sqrt(2pi))*e^(-0.5*((x-mu)/sigma)^2)</function><function name="d" extend="$n" domain="[-50,50] [-50,50] [0.1,50]"/>
        <function name="f">$$n(x, 0, 1)</function><function name="g" variables="t">2$$n(t, 1, 2) + 1</function><function name="h"><evaluate function="$n" input="x 0 1"/></function><function name="k">$$d(x, 0, 1)</function>
    </setup>
    <p name="p"><number>$$f(0)</number> <number>$$g(1)</number> <number>$$h(2)</number> <number>$$k(2)</number></p><p name="q">$$k(51)</p>
    <p name="r">$f.maxima $f.numMinima|$g.maxima $g.numMinima|$k.maxima $k.numMinima</p>
expect: { showsOf: [{ name: p, shows: "0.399 1.4 0.054 0.054" }, { name: q, shows: "＿" }, { name: r, shows: "(0, 0.399) 0|(1, 1.4) 0|(0, 0.399) 0" }] }
expectedFailures:
    cells:
        ref: "#4843"
        reason: "the domain isn't applied"
        fails:
            - "after the load: q shows"
```

```yaml case
name: formulas that evaluate a function at a sum, with subscripted variables, and that add an evaluation of a function with a domain
doenetML: |
    <setup><function name="g" variables="x_1">x_1^2</function><function name="f">$$g(x+1)</function><function name="h">x^2</function><function name="k" variables="x_1">$$h(x_1+1) + x_1</function></setup>
    <setup><function name="c" domain="[0,10]">x^3</function><function name="m">$$h(x+1) + $$c(x)</function></setup>
    <p name="p">$$f(2) $$k(2) $$m(2)</p>
expect: { showsOf: [{ name: p, shows: "9 11 17" }] }
```

```yaml case
name: a function whose formula is a reference to an evaluate at its variable, alone or in a sum, is evaluated at its own argument
doenetML: |
    <setup><function name="g">x^2</function><function name="n" symbolic="false">x^2</function><evaluate name="e" function="$g" input="x"/><evaluate name="o" function="$n" input="x"/></setup>
    <setup><function name="a">$e</function><function name="b">$e+1</function><function name="c">$o</function><function name="d">$o+1</function></setup>
    <p name="p">$$a(2) $$b(2) $$c(2) $$d(2)</p>
expect: { showsOf: [{ name: p, shows: "4 5 4 5" }] }
```

## Domain

### function.domain: `domain` restricts it to one interval; outside it a value is a blank

**Statement.** `domain`, an interval, open or closed at each end (`[0,2)`), with `infinity`, `∞` or
`oo` for an end that has none (`(0,infinity)`), is where the function is defined: at a number
outside it the function's value is a blank (VALUES-1.2), whatever its kind, a numerical one
(`symbolic="false"`) and one through points too, never `NaN`, which is for a computation with no
value, as `0/0`. An evaluation at a symbol is the formula, whatever the domain. An empty interval
(`(2,1)`) is defined nowhere. A domain written as a reference to an `<interval>`, or to a math or a math
input whose value is an interval (`[0,1]`, or `(0,1)`, read as an interval here), is that interval (ATTRIBUTES-1.2), and an end written from a reference is computed again when it changes
(VALUES-1.1). An extend that writes `domain` has its own, and its source keeps its own
(REFERENCES-1.5). In a graph the curve is drawn over its domain only. The domain applies wherever
the function is evaluated: an evaluation in a `<math>`, and one in another function's formula,
inside a `<math>` there too, is a blank outside it, held as a part of what it is in (VALUES-2.3):
`$$f(x)+1` of a function `f` on `(0,2]` is `＿ + 1` at 3.

```yaml case
name: a domain from a math or a math input holding an interval follows it
principle: [ATTRIBUTES-1.2, DIAGNOSTICS-2.9]
doenetML: |
    <mathInput name="d" prefill="[0,1]"/>
    <setup><math name="m">(0,2]</math><function name="f" domain="$m">x^2</function><function name="g" domain="$d">x^2</function></setup>
    <p name="p">$$f(0)|$$f(2)|$$f(5)</p><p name="q">$$g(1)|$$g(5)</p>
expect:
    showsOf: [{ name: p, shows: "＿|4|＿" }, { name: q, shows: "1|＿" }]
    diagnostics: [{ level: info, marks: 'domain="$d"' }]
steps:
    - { do: typeMath, name: d, value: "[2,6]", expect: { showsOf: [{ name: q, shows: "＿|25" }] } }
    - { do: typeMath, name: d, value: "7", expect: { showsOf: [{ name: q, shows: "1|25" }] } }
expectedFailures:
    cells:
        ref: "#6018"
        reason: "a math isn't read as an interval"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: unexpected warning doenet-w0039 at "<function name=\"f\" domain=\"$m\">x^2</function>"'
            - 'after the load: unexpected warning doenet-w0039 at "<function name=\"g\" domain=\"$d\">x^2</function>"'
            - 'after step 1 (typeMath): q shows'
            - 'after step 1 (typeMath): unexpected warning doenet-w0039 at "<function name=\"f\" domain=\"$m\">x^2</function>"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0039 at "<function name=\"g\" domain=\"$d\">x^2</function>"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0039 at "<function name=\"f\" domain=\"$m\">x^2</function>"'
            - 'after step 2 (typeMath): unexpected warning doenet-w0039 at "<function name=\"g\" domain=\"$d\">x^2</function>"'
    js:
        ref: "#6018"
        reason: "a math isn't read as an interval"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
            - 'after the load: unexpected warning doenet-w0038 at "domain=\"$m\""'
            - 'after the load: unexpected warning doenet-w0106 at "domain=\"$m\""'
            - 'after the load: unexpected warning doenet-w0106 at "domain=\"$d\""'
            - 'after step 1 (typeMath): q shows'
            - 'after step 1 (typeMath): unexpected warning doenet-w0038 at "domain=\"$m\""'
            - 'after step 1 (typeMath): unexpected warning doenet-w0106 at "domain=\"$m\""'
            - 'after step 1 (typeMath): unexpected warning doenet-w0106 at "domain=\"$d\""'
            - 'after step 2 (typeMath): unexpected warning doenet-w0038 at "domain=\"$m\""'
            - 'after step 2 (typeMath): unexpected warning doenet-w0106 at "domain=\"$m\""'
            - 'after step 2 (typeMath): unexpected warning doenet-w0106 at "domain=\"$d\""'
```

```yaml case
name: a closed interval, its ends and outside it
doenetML: |
    <setup><function name="f" domain="[0,2]">x^2</function></setup>
    <p name="p">$$f(-1)|$$f(0)|$$f(1)|$$f(2)|$$f(3)</p>
expect:
    showsOf:
        - { name: p, shows: "＿|0|1|4|＿" }
```

```yaml case
name: an open end leaves it out, and infinity is an end that has none
doenetML: |
    <setup>
      <function name="f" domain="(0,2]">x^2</function>
      <function name="g" domain="(0,infinity)">x^2</function>
      <function name="h" domain="(-oo,0]">x^2</function>
      <function name="k" domain="[1,∞)">x^2</function>
    </setup>
    <p name="p">$$f(0) $$f(2)|$$g(0) $$g(100)|$$h(-100) $$h(1)|$$k(0) $$k(100)</p>
expect:
    showsOf:
        - { name: p, shows: "＿ 4|＿ 10000|10000 ＿|＿ 10000" }
```

```yaml case
name: at a symbol the domain is not applied
doenetML: |
    <setup><function name="f" domain="[-4,2)">x^2-8</function></setup>
    <p name="p">$$f(a) $$f(-5) $$f(-4)</p>
expect:
    showsOf:
        - { name: p, shows: "a^{2} - 8 ＿ 8" }
```

```yaml case
name: an empty interval is defined nowhere
doenetML: |
    <setup><function name="f" domain="(2,1)">x^2</function></setup>
    <p name="p">$$f(1.5)</p>
expect:
    showsOf:
        - { name: p, shows: "＿" }
```

```yaml case
name: a domain from a math input follows what is typed
doenetML: |
    <mathInput name="b" prefill="1"/>
    <setup><function name="f" domain="[0,$b]">x^2</function></setup>
    <p name="p">$$f(2)</p>
expect:
    showsOf:
        - { name: p, shows: "＿" }
    diagnostics:
        - { level: info, marks: 'domain="[0,$b]"' }
steps:
    - do: typeMath
      name: b
      value: "2"
      expect:
          showsOf:
              - { name: p, shows: "4" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "4" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "domain=\"[0,$b]\""'
```

```yaml case
name: a domain written as a reference to an interval
doenetML: |
    <setup>
      <interval name="i">[0,1]</interval>
      <function name="f" domain="$i">x^2</function>
    </setup>
    <p name="p">$$f(5) $$f(0.5)</p>
expect:
    showsOf:
        - { name: p, shows: "＿ 0.25" }
```

```yaml case
name: an extend's domain is its own
doenetML: |
    <setup>
      <function name="f">x^2</function>
      <function name="g" extend="$f" domain="[0,1]"/>
    </setup>
    <p name="p">$$f(2) $$g(2) $$g(1)</p>
expect:
    showsOf:
        - { name: p, shows: "4 ＿ 1" }
```

```yaml case
name: in a graph the curve is drawn over its domain
doenetML: |
    <graph>
      <function name="f" domain="[0,2]">x^2</function>
      <function name="g">x^3</function>
    </graph>
expect:
    shows: "[graph: curve, curve]"
    renders:
        f: { extent: [0, 2], passesThrough: [[1, 1], [2, 4], [3, null], [-1, null]] }
        g: { extent: [null, null], passesThrough: [[-1, -1], [2, 8]] }
```

```yaml case
name: a domain past the graph's edge, or empty, is drawn nowhere in it
doenetML: |
    <graph xMin="-5" xMax="5">
      <function name="f" domain="[10,20]">x</function>
      <function name="g" domain="(2,1)">x^2</function>
      <function name="h" domain="[3,20]">x^3</function>
    </graph>
expect:
    renders:
        f: { extent: null, passesThrough: [[15, null]] }
        g: { extent: null, passesThrough: [[1.5, null]] }
        h: { extent: [3, null], passesThrough: [[4, 64], [8, null]] }
```

```yaml case
principle: [VALUES-1.2, VALUES-2.3]
name: the domain applies inside a math, and in a function whose formula evaluates the function, inside a math too
doenetML: |
    <setup><function name="f" domain="(0,2]">x^2</function>
    <function name="fa">$$f(x)</function><function name="fxp1">$$f(x+1)</function><function name="fp1">$$f(x)+1</function><function name="fp1a">$$f(x)+<math>1</math></function><function name="fxp1p1">$$f(x+1)+1</function><function name="fm"><math>$$f(x)</math></function><function name="fp1m"><math>$$f(x)+1</math></function></setup>
    <p name="p1"><math>$$f(3)</math>|<math>$$f(1)</math>|<math>$$f(3)+1</math></p>
    <p name="p2">$$fa(0) $$fa(1) $$fa(2) $$fa(3)|$$fxp1(0) $$fxp1(1) $$fxp1(2) $$fxp1(3)|$$fp1(0) $$fp1(1) $$fp1(2) $$fp1(3)</p>
    <p name="p3">$$fp1a(0) $$fp1a(1) $$fp1a(2) $$fp1a(3)|$$fxp1p1(0) $$fxp1p1(1) $$fxp1p1(2) $$fxp1p1(3)</p>
    <p name="p4">$$fm(0) $$fm(1) $$fm(2) $$fm(3)|$$fp1m(0) $$fp1m(1) $$fp1m(2) $$fp1m(3)</p>
    <p name="p5"><evaluate function="$fa" input="3"/>|<evaluate function="$fm" input="0"/>|<evaluate function="$fp1m" input="3"/></p>
expect:
    showsOf:
        - { name: p1, shows: "＿|1|＿ + 1" }
        - { name: p2, shows: "＿ 1 4 ＿|1 4 ＿ ＿|＿ + 1 2 5 ＿ + 1" }
        - { name: p3, shows: "＿ + 1 2 5 ＿ + 1|2 5 ＿ + 1 ＿ + 1" }
        - { name: p4, shows: "＿ 1 4 ＿|＿ + 1 2 5 ＿ + 1" }
        - { name: p5, shows: "＿|＿|＿ + 1" }
expectedFailures:
    js:
        ref: "#4842"
        reason: "the domain is ignored inside a math in a formula"
        fails:
            - "after the load: p4 shows"
            - "after the load: p5 shows"
    cells:
        ref: "#4843"
        reason: "the domain is ignored in a formula"
        fails:
            - "after the load: p4 shows"
            - "after the load: p5 shows"
```

```yaml case
principle: VALUES-2.3
name: outside its domain a numerical function, or one through points, is a blank as one with a formula is
doenetML: |
    <setup>
      <function name="a" domain="[0,2)">x^2</function><function name="b" domain="[0,2)" symbolic="false">x^2</function><function name="c" domain="[0,2)" through="(0,0) (1,1)"/>
      <function name="d" domain="(0,1) (0,1)" numInputs="2" symbolic="false">x y</function><function name="e" symbolic="false">$$b(x)+1</function><function name="g">$$b(x)+y</function>
    </setup>
    <p name="p">$$a(1) $$a(2) $$a(3)|$$b(1) $$b(2) $$b(3)|$$c(1) $$c(2) $$c(3)|$$d(0.5,0.5) $$d(0.5,2)</p><p name="q"><number>$$b(3)</number> <evaluate function="$c" input="3"/> <math>$$b(3)+1</math></p><p name="r">$$e(1) $$e(3)|$$g(3)</p>
expect:
    showsOf:
        - { name: p, shows: "1 ＿ ＿|1 ＿ ＿|1 ＿ ＿|0.25 ＿" }
        - { name: q, shows: "＿ ＿ ＿ + 1" }
        - { name: r, shows: "2 ＿|＿ + y" }
expectedFailures:
    js:
        ref: "#5268"
        reason: "NaN, not a blank"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after the load: r shows"
    cells:
        ref: "#5268"
        reason: "NaN, not a blank"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after the load: r shows"
```

### function.domain-invalid: a domain that isn't an interval is an error, and the function is defined everywhere

**Statement.** A `domain` written as something that isn't an interval (`domain="hello"`,
`domain="5"`), or as more intervals than the function has inputs (`domain="[0,1] [2,3]"`), is an error at `domain`, and the function is made as if `domain` weren't written,
defined everywhere (DIAGNOSTICS-2.8). `domain=""` is as if not written, with a warning at it
(DIAGNOSTICS-2.8). A domain written from a value (a reference to an `<interval>` holding a math
input) that could stop being an interval is an info at `domain`, at load, and while it isn't one the
function is defined everywhere (DIAGNOSTICS-2.8, DIAGNOSTICS-2.9).

```yaml case
name: a domain of more intervals than inputs is an error, and the function is defined everywhere
principle: [DIAGNOSTICS-2.8, function.several-inputs]
doenetML: |
    <setup><function name="f" domain="[0,1] [2,3]">x</function><function name="g" numInputs="2" domain="[0,1] [2,3] [4,5]">x+y</function></setup>
    <p name="p">$$f(5)|$$g(5,5)</p>
expect:
    showsOf: [{ name: p, shows: "5|10" }]
    diagnostics:
        - { level: error, marks: 'domain="[0,1] [2,3]"' }
        - { level: error, marks: 'domain="[0,1] [2,3] [4,5]"' }
expectedFailures:
    js:
        ref: "#6018"
        reason: "the first intervals are used, silently"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "domain=\"[0,1] [2,3]\""'
            - 'after the load: no error at "domain=\"[0,1] [2,3] [4,5]\""'
```

```yaml case
name: a domain that isn't an interval is an error, and the function is defined everywhere
doenetML: |
    <setup><function name="f" domain="hello">x^2</function></setup>
    <p name="p">$$f(5)</p>
expect:
    showsOf:
        - { name: p, shows: "25" }
    diagnostics:
        - { level: error, marks: 'domain="hello"' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "two warnings at domain, not one error"
        fails:
            - 'after the load: no error at "domain=\"hello\""'
            - 'after the load: unexpected warning doenet-w0106 at "domain=\"hello\""'
            - 'after the load: unexpected warning doenet-w0038 at "domain=\"hello\""'
```

```yaml case
name: a domain that is a number is an error
doenetML: |
    <setup><function name="f" domain="5">x^2</function></setup>
    <p name="p">$$f(3)</p>
expect:
    showsOf:
        - { name: p, shows: "9" }
    diagnostics:
        - { level: error, marks: 'domain="5"' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "two warnings at domain, not one error"
        fails:
            - 'after the load: no error at "domain=\"5\""'
            - 'after the load: unexpected warning doenet-w0106 at "domain=\"5\""'
            - 'after the load: unexpected warning doenet-w0038 at "domain=\"5\""'
```

```yaml case
name: an empty domain is as if not written, with a warning
doenetML: |
    <setup><function name="f" domain="">x^2</function></setup>
    <p name="p">$$f(5)</p>
expect:
    showsOf:
        - { name: p, shows: "25" }
    diagnostics:
        - { level: warning, marks: 'domain=""' }
```

```yaml case
name: a domain from an interval that a reader can make none is an info at load, and the function is defined everywhere while it is none
doenetML: |
    <mathInput name="d" prefill="[0,1]"/>
    <setup>
      <interval name="i">$d</interval>
      <function name="f" domain="$i">x^2</function>
    </setup>
    <p name="p">$$f(5) $$f(0.5)</p>
expect:
    showsOf:
        - { name: p, shows: "＿ 0.25" }
    diagnostics:
        - { level: info, marks: 'domain="$i"' }
steps:
    - do: typeMath
      name: d
      value: hello
      expect:
          showsOf:
              - { name: p, shows: "25 0.25" }
    - do: typeMath
      name: d
      value: "[0,1]"
      expect:
          showsOf:
              - { name: p, shows: "＿ 0.25" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "domain=\"$i\""'
```

```yaml case
name: a domain closed by a brace is an error, and the function is defined everywhere
doenetML: <function name="f" domain="[0,2}">x^2</function><p name="p">$$f(-1)</p>
expect:
    showsOf: [{ name: p, shows: "1" }]
    diagnostics:
        - { level: error, marks: 'domain="[0,2}"' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "a warning, not an error"
        fails:
            - 'after the load: no error at "domain=\"[0,2}\""'
            - 'after the load: unexpected warning doenet-w0039 at "domain=\"[0,2}\""'
```

## Drawing

### function.graph: in a graph a function is drawn as a curve, in its style, with its label

**Statement.** In a graph a function is drawn as a curve, `y` its value at `x`, over its domain
(function.domain), in its style: `styleNumber` chooses the style, and `lineWidth` its line's width
(INHERITANCE-1.11). `labelIsName` labels it with its name (INHERITANCE-1.9). `$f` written in a
graph draws it again, and an extend that writes `styleNumber` is drawn in its own style
(REFERENCES-1.5). Whether a reader can drag a function's curve is not stated here.

```yaml case
name: a function in a graph is a curve through its values
doenetML: <graph><function name="f">x^2+1</function></graph>
expect:
    shows: "[graph: curve]"
    renders:
        f:
            kind: curve
            label: ""
            passesThrough: [[0, 1], [1, 2], [-2, 5]]
            style: { lineColor: "#1f5dff", lineWidth: 4, lineStyle: solid }
```

```yaml case
name: styleNumber and lineWidth, and labelIsName
doenetML: <graph><function name="f" styleNumber="2" lineWidth="5" labelIsName>x^2+1</function></graph>
expect:
    renders:
        f: { label: f, style: { lineColor: "#D4042D", lineWidth: 5 } }
```

```yaml case
name: a reference and an extend in a graph draw it again, the extend in its own style
doenetML: |
    <setup><function name="f">x^2</function></setup>
    <graph>
      $f
      <function name="g" extend="$f" styleNumber="3"/>
    </graph>
expect:
    shows: "[graph: curve, curve]"
    renders:
        g: { passesThrough: [[2, 4]], style: { lineColor: "#a6510c" } }
```

```yaml case
principle: INHERITANCE-1.9
name: a label written in a function, before or after its formula, isn't read into it and may show it
doenetML: |
    <graph>
      <function name="f">x^2<label>Hello $f.formula</label></function>
      <function name="g"><label>Hi $g.formula</label><math>x^3</math></function>
      <function name="h">$f<label>$h.formula</label></function>
      <function name="k" through="(0,2) (2,1) (3,2)"><label><m>\int f</m></label></function>
    </graph>
    <p name="p">$$f(2) $$g(2) $$h(2) $$k(2)</p>
expect:
    showsOf: [{ name: p, shows: "4 8 4 1" }]
    renders:
        f: { label: "Hello \\(x^{2}\\)" }
        g: { label: "Hi \\(x^{3}\\)" }
        h: { label: "\\(x^{2}\\)" }
        k: { label: "\\(\\int f\\)" }
```

```yaml case
name: a root is drawn where it has a real value
doenetML: |
    <graph><function name="a">nthroot(x,3)</function><function name="b">cbrt(x)</function><function name="c">nthroot(x,2)</function></graph>
expect:
    renders:
        a: { passesThrough: [[8, 2], [-8, -2]] }
        b: { passesThrough: [[8, 2], [-8, -2]] }
        c: { passesThrough: [[9, 3], [-9, null]] }
```

```yaml case
name: functions written outside a graph and collected into it are drawn over their own domains, or to its edges
principle: LISTS-1.2
doenetML: |
    <section name="sec">
      <function name="f" domain="[0,100]">x/10</function>
      <function name="h">x/10</function>
      <function name="k" domain="[20,100]">x/10</function>
    </section>
    <graph xMin="-20" xMax="110"><collect name="c" componentType="function" from="$sec"/></graph>
expect:
    renders:
        "c[1]": { extent: [0, 100] }
        "c[2]": { extent: [null, null] }
        "c[3]": { extent: [20, 100] }
```

```yaml case
name: a piecewise function, and a function written in another graph, are drawn over their own domains too
principle: LISTS-1.2
doenetML: |
    <graph name="g"><shortDescription>a line</shortDescription><function domain="[0,100]">x/10</function></graph>
    <section name="sec"><piecewiseFunction><function domain="[0,50)">x/10</function><function domain="[50,100]">5</function></piecewiseFunction></section>
    <graph xMin="-20" xMax="110"><collect name="c" componentType="function" from="$g"/><collect name="d" componentType="piecewiseFunction" from="$sec"/></graph>
expect:
    renders:
        "c[1]": { extent: [0, 100] }
        "d[1]": { extent: [0, 100] }
```

```yaml case
name: a function in a list or a shuffle in a graph is drawn as its curve
principle: LISTS-1.8
doenetML: |
    <function name="f" domain="[0,2]">x/10</function>
    <graph><list name="l">$f</list></graph>
    <graph><shuffle name="s">$f</shuffle></graph>
expect:
    renders: { "l[1]": { kind: curve, extent: [0, 2] }, "s[1]": { kind: curve, extent: [0, 2] } }
expectedFailures:
    cells:
        ref: "#5639"
        reason: "it is drawn as its formula"
        fails:
            - "after the load: renders l[1]: it is drawn as a math"
            - "after the load: renders s[1]: it is drawn as a math"
```

```yaml case
name: a function's label and the style of its styleNumber are its curve's, whatever its variable is called
doenetML: <graph><function name="f">x^2</function><function name="g" variables="t" styleNumber="2"><label>g</label>t^3</function></graph>
expect:
    renders:
        f: { label: "", passesThrough: [[-2, 4], [3, 9]], style: { lineColor: "#1f5dff" } }
        g: { label: g, passesThrough: [[-2, -8], [2, 8]], style: { lineColor: "#D4042D" } }
```

### function.jumps: where its value jumps, a function's curve breaks

**Statement.** Where the value of a function jumps, nothing is drawn between its values on the two sides: the
curve goes up to the jump at the one value, and on from it at the other. That holds where two pieces of a
`<piecewiseFunction>` meet and where a formula jumps, as `floor(x/2)` does. Where the pieces leave a gap,
each is drawn to its end and nothing in the gap. A line across a jump would show values the function
doesn't have. Whether the end of a piece is marked as in it or not, by a filled or an open circle, is not stated.

```yaml case
name: the curve of a piecewiseFunction breaks where its pieces meet at different values
doenetML: |
    <graph xMin="-1" xMax="10" yMin="-1" yMax="7">
      <piecewiseFunction name="f"><function domain="[0,3)">2</function><function domain="[3,8]">5</function></piecewiseFunction>
    </graph>
expect: { renders: { f: { passesThrough: [[1, 2], [2.99, 2], [2.999, 2], [3.001, 5], [3.01, 5], [6, 5]] } } }
```

```yaml case
name: the curve of a formula breaks where it jumps
doenetML: |
    <graph xMin="-1" xMax="10" yMin="-1" yMax="7">
      <function name="f" domain="[0,9]">floor(x/2)</function>
    </graph>
expect: { renders: { f: { passesThrough: [[1, 0], [1.999, 0], [2.001, 1], [5.999, 2], [6.001, 3], [7, 3]] } } }
```

```yaml case
name: pieces with a gap between them are each drawn to their end, and nothing in the gap
doenetML: |
    <graph xMin="-1" xMax="10" yMin="-1" yMax="7">
      <piecewiseFunction name="f"><function domain="[0,3]">2</function><function domain="[4,8]">5</function></piecewiseFunction>
    </graph>
expect: { renders: { f: { passesThrough: [[1, 2], [2.99, 2], [3.01, null], [3.5, null], [3.99, null], [4.01, 5], [6, 5]] } } }
```

### function.text: outside a graph a function is drawn as its formula

**Statement.** Outside a graph a function is drawn as its formula, in the text around it, and so is
`$f` written there. A function written in an `<m>` is typeset as its formula there. The formula is
shown with the function's display settings, which a function made from it, an extend and an extend of
`$f.formula` keep unless they write their own (INHERITANCE-1.8, REFERENCES-1.5). A `styleNumber`
written on one drawn in text does nothing there, with an info at it (INHERITANCE-1.11).

```yaml case
name: a function in text is drawn as its formula
doenetML: |
    <p name="p1"><function name="f">x^2+1</function></p>
    <p name="p2">$f</p>
expect:
    showsOf:
        - { name: p1, shows: "x^{2} + 1" }
        - { name: p2, shows: "x^{2} + 1" }
```

```yaml case
name: a function in an m is typeset as its formula
doenetML: <p name="p"><m>f(x) = <function>x^2+1</function></m></p>
expect:
    showsOf:
        - { name: p, shows: "f(x) = x^{2} + 1" }
```

```yaml case
name: a styleNumber on a function drawn in text does nothing there, with no diagnostic
doenetML: <p name="p"><m>f(x) = <function styleNumber="2">x^2+1</function></m></p>
expect:
    showsOf:
        - { name: p, shows: "f(x) = x^{2} + 1" }
expectedFailures:
    js:
        ref: "#5961"
        reason: "an info that the style colors it only in a graph"
        fails:
            - 'unexpected info doenet-i0067 at "styleNumber=\"2\""'
    cells:
        ref: "#5961"
        reason: "an info that the style colors it only in a graph"
        fails:
            - 'unexpected info doenet-i0067 at "styleNumber=\"2\""'
```

```yaml case
principle: [INHERITANCE-1.8, REFERENCES-1.5]
name: a formula is shown with the function's display settings, or those written on an extend, a function made from it or an extend of its formula
doenetML: |
    <setup>
      <function name="f1">255.029847 sin(0.52952342x) + 3</function>
      <function name="f2" displayDigits="4">255.029847 sin(0.52952342x) + 3</function>
      <function name="f3" displayDigits="4" padZeros>255.029847 sin(0.52952342x) + 3</function>
      <function name="f4" displayDecimals="3">255.029847 sin(0.52952342x) + 3</function>
      <function name="f5" displayDecimals="3" padZeros>255.029847 sin(0.52952342x) + 3</function>
    </setup>
    <p name="p">$f1|$f2|$f3|$f4|$f5</p>
    <p name="q"><function extend="$f2" displayDigits="6"/>|<function extend="$f5" displayDigits="6"/>|<function extend="$f3" displayDecimals="7"/>|<function extend="$f4" padZeros/>|<function extend="$f3" padZeros="false"/></p>
    <p name="r"><function displayDigits="6">$f2</function>|<function displayDigits="6">$f5</function>|<function displayDecimals="7">$f3</function>|<function padZeros>$f4</function>|<function padZeros="false">$f3</function></p>
    <p name="s"><math extend="$f2.formula" displayDigits="6"/>|<math extend="$f5.formula" displayDigits="6"/>|<math extend="$f3.formula" displayDecimals="7"/>|<math extend="$f4.formula" padZeros/>|<math extend="$f3.formula" padZeros="false"/></p>
expect:
    showsOf:
        - { name: p, shows: "255.03 \\sin(0.53 x) + 3|255 \\sin(0.5295 x) + 3|255.0 \\sin(0.5295 x) + 3.000|255.03 \\sin(0.53 x) + 3|255.030 \\sin(0.530 x) + 3.000" }
        - { name: q, shows: "255.03 \\sin(0.529523 x) + 3|255.030 \\sin(0.529523 x) + 3.00000|255.0298470 \\sin(0.5295234 x) + 3.0000000|255.030 \\sin(0.530 x) + 3.000|255 \\sin(0.5295 x) + 3" }
        - { name: r, shows: "255.03 \\sin(0.529523 x) + 3|255.030 \\sin(0.529523 x) + 3.00000|255.0298470 \\sin(0.5295234 x) + 3.0000000|255.030 \\sin(0.530 x) + 3.000|255 \\sin(0.5295 x) + 3" }
        - { name: s, shows: "255.03 \\sin(0.529523 x) + 3|255.030 \\sin(0.529523 x) + 3.00000|255.0298470 \\sin(0.5295234 x) + 3.0000000|255.030 \\sin(0.530 x) + 3.000|255 \\sin(0.5295 x) + 3" }
```

```yaml case
principle: INHERITANCE-1.8
name: avoidScientificNotation writes a formula's numbers out
doenetML: |
    <p name="p"><function>0.000000000007x + 2000000000000000000000</function>|<function avoidScientificNotation>0.000000000007x + 2000000000000000000000</function></p>
expect:
    showsOf: [{ name: p, shows: "7 10^{-12} x + 2 10^{21}|0.000000000007 x + 2000000000000000000000" }]
```

## Properties

### function.properties: its formula, variables, domain and counts are properties; `lineWidth` is not

**Statement.** A function's properties (PROPERTIES-1.1) include `formula` (function.formula),
`variables`, its variables, one per input, `variable`, the first, `domain`, and `numInputs` and
`numOutputs`. What reading `domain` gives isn't stated yet (#4757, how a subset of R^n is represented). `lineWidth` is not a property: `$f.lineWidth` names nothing, an error
(PROPERTIES-2.1, DIAGNOSTICS-2.7).

```yaml case
name: the variables as properties
doenetML: |
    <setup>
      <function name="f" variables="s t">s+t</function>
      <function name="g">x^2</function>
    </setup>
    <p name="p">$f.variables</p>
expect:
    showsOf:
        - { name: p, shows: "s, t" }
    references:
        - { ref: "$f.variables[2]", value: t }
        - { ref: $g.variable, value: x }
```

```yaml case
name: lineWidth is not a property
doenetML: |
    <setup><function name="f" lineWidth="5">x^2</function></setup>
    <p>$f.lineWidth</p>
expect:
    shows: "⟦⟧"
    diagnostics:
        - { level: error, marks: $f.lineWidth }
```

### function.style-description: its style in words

**Statement.** `styleDescription` describes a function's style in words, its line's width and
color: `thick blue` for style 1, `red` for style 2. A `lineWidth` of 1 or less is `thin`, of 4 or
more `thick`, and between them no word. `styleDescriptionWithNoun` adds the noun, `function`
(`thick blue function`). A style defined with a `<styleDefinition>` is described by what it
defines (`thin dashed green`).

```yaml case
name: style 1, style 2, and line widths
doenetML: |
    <setup>
      <function name="a">x</function>
      <function name="b" styleNumber="2">x</function>
      <function name="c" lineWidth="1">x</function>
      <function name="d" lineWidth="2">x</function>
    </setup>
    <p name="p">$a.styleDescription | $a.styleDescriptionWithNoun | $b.styleDescription | $c.styleDescription | $d.styleDescription</p>
expect:
    showsOf:
        - { name: p, shows: "thick blue | thick blue function | red | thin blue | blue" }
```

```yaml case
name: a style defined with a styleDefinition
doenetML: |
    <setup>
      <styleDefinition styleNumber="3" lineColor="green" lineStyle="dashed" lineWidth="1"/>
      <function name="f" styleNumber="3">x</function>
    </setup>
    <p name="p">$f.styleDescription | $f.styleDescriptionWithNoun</p>
expect:
    showsOf:
        - { name: p, shows: "thin dashed green | thin dashed green function" }
```

## In other tags

### function.as-a-math: a function read where a math is read is its formula

**Statement.** A function written where a math is read, as another tag's content or attribute, is
its formula there (function.formula, VALUES-1.1): a point's coordinate written as `$f` is the
formula.

```yaml case
name: a function as a point's coordinate is its formula
doenetML: |
    <setup><function name="f">x^2+1</function></setup>
    <point name="P">($f, 1)</point>
    <p name="p">$P</p>
expect:
    showsOf:
        - { name: p, shows: "( x^{2} + 1, 1 )" }
```

### function.constrain-to: a point constrained to a function keeps its `x`, held to the function's domain

**Statement.** A point constrained to a function (`<constrainTo>$f</constrainTo>`,
point.constraints) keeps its `x`, and its `y` is the function's value there, whatever the function's
variable is named. So it needs only an `x`: a point whose `y` is a blank (`(2,_)`, or `(2,)`) is on
the function too. With an `x` outside the function's domain it goes to the nearest end: at an end
the domain includes, exactly there; at one it leaves out, just inside it, within a thousandth of a
unit for a domain a few units wide. Where the formula has no real value at its `x`, as
`sqrt(x)sqrt(5-x)` has none at 6, the point is somewhere on the curve; where is not stated.

```yaml case
principle: point.constraints
name: a function interpolated through points, and a formula in another variable, dragged
doenetML: |
    <graph>
      <function name="f" maxima="(5,6)" through="(0,5) (8,4)"/>
      <point name="P" x="1" y="2"><constrainTo>$f</constrainTo></point>
      <function name="g" variable="u">log(2u)</function>
      <point name="Q" x="sqrt(2)" y="1"><constrainTo>$g</constrainTo></point>
    </graph>
expect:
    renders:
        P: { coords: [1, 5.36] }
    references:
        - { ref: $Q.y, value: 1.0397207708399179 }
steps:
    - { do: drag, name: P, to: [-8, 8], expect: { renders: { P: { coords: [-8, -0.76] } } } }
    - { do: drag, name: P, to: [8, 8], expect: { renders: { P: { coords: [8, 4] } } } }
    - { do: drag, name: Q, to: [8, 8], expect: { renders: { Q: { coords: [8, 2.772588722239781] } } } }
```

```yaml case
principle: [point.constraints, function.domain]
name: held to the ends of a closed domain, and just inside those of an open one
doenetML: |
    <graph>
      <function name="f" variable="u" domain="[-4,7]">2u</function>
      <point name="P" x="1" y="2"><constrainTo>$f</constrainTo></point>
      <function name="g" domain="(-4,7)">x</function>
      <point name="Q" x="1" y="2"><constrainTo>$g</constrainTo></point>
      <point name="R" x="-9" y="2"><constrainTo>$f</constrainTo></point>
      <function name="h" maxima="(5,6)" through="(0,5) (8,4)" domain="[-4,7)"/>
      <point name="S" x="1" y="2"><constrainTo>$h</constrainTo></point>
    </graph>
    <p name="p"><boolean>$Q.x > -4 and $Q.x < -3.999</boolean> <boolean>$Q.x < 7 and $Q.x > 6.999</boolean> <boolean>$Q.y = $Q.x</boolean></p>
expect:
    showsOf: [{ name: p, shows: "false false true" }]
    renders: { P: { coords: [1, 2] }, Q: { coords: [1, 1] }, R: { coords: [-4, -8] }, S: { coords: [1, 5.36] } }
steps:
    - { do: drag, name: P, to: [-8, 8], expect: { renders: { P: { coords: [-4, -8] } } } }
    - { do: drag, name: P, to: [6, 8], expect: { renders: { P: { coords: [6, 12] } } } }
    - { do: drag, name: P, to: [8, -4], expect: { renders: { P: { coords: [7, 14] } } } }
    - { do: drag, name: Q, to: [-8, 8], expect: { showsOf: [{ name: p, shows: "true false true" }] } }
    - { do: drag, name: Q, to: [8, -4], expect: { showsOf: [{ name: p, shows: "false true true" }] } }
    - { do: drag, name: S, to: [-8, 8], expect: { renders: { S: { coords: [-4, 2.76] } } } }
```

```yaml case
principle: point.constraints
name: where the formula has no real value, the point stays on the curve
doenetML: |
    <graph>
      <function name="f">sqrt(x)sqrt(5-x)</function>
      <point name="P" x="1" y="2"><constrainTo>$f</constrainTo></point>
    </graph>
    <p name="p"><boolean>abs($P.y - sqrt($P.x)sqrt(5-$P.x)) < 0.000001</boolean></p>
expect:
    showsOf: [{ name: p, shows: "true" }]
    renders: { P: { coords: [1, 2] } }
steps:
    - { do: drag, name: P, to: [-1, 8], expect: { showsOf: [{ name: p, shows: "true" }] } }
    - { do: drag, name: P, to: [6, 8], expect: { showsOf: [{ name: p, shows: "true" }] } }
    - { do: drag, name: P, to: [8, -4], expect: { showsOf: [{ name: p, shows: "true" }] } }
    - { do: drag, name: P, to: [4, 0], expect: { renders: { P: { coords: [4, 2] } } } }
```

```yaml case
principle: VALUES-2.3
name: a point with a blank for its y is on the function, and one with a blank for its x is on a flipped curve
doenetML: |
    <mathInput name="mi"/>
    <graph><function name="f">x^2</function><curve name="c" flipFunction>x^2</curve><point name="P">(2,)<constrainTo>$f</constrainTo></point><point name="Q">(3,$mi)<constrainTo>$f</constrainTo></point><point name="R">(,2)<constrainTo>$c</constrainTo></point></graph>
    <p name="p">($P.x,$P.y) ($Q.x,$Q.y) ($R.x,$R.y)</p>
expect:
    showsOf: [{ name: p, shows: "(2,4) (3,9) (4,2)" }]
    renders: { P: { coords: [2, 4] } }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { showsOf: [{ name: p, shows: "(2,4) (3,9) (4,2)" }] } }
    - { do: typeMath, name: mi, value: "", expect: { showsOf: [{ name: p, shows: "(2,4) (3,9) (4,2)" }] } }
```

```yaml case
principle: VALUES-2.3
name: a y written as the blank _ is on the function too
doenetML: |
    <graph><function name="f">x^2</function><point name="P">(2,_)<constrainTo>$f</constrainTo></point></graph>
    <p name="p">($P.x,$P.y)</p>
expect: { showsOf: [{ name: p, shows: "(2,4)" }] }
```

### function.piecewise-piece: a function in a `<piecewiseFunction>` is the piece on its domain

**Statement.** A `<function>` written in a `<piecewiseFunction>` is one of its pieces, defined on
the function's `domain`: the piecewise function's value at a number is the value of the piece whose
domain holds it, and in a graph it is drawn as one curve. In text it is drawn as its cases, a line for
each piece. A piece with no formula, such as one made `through` points, has `＿` on its line, and the
other pieces are drawn as they are. What else a `<piecewiseFunction>` does is in
[its own spec](piecewiseFunction.md).

```yaml case
name: each piece on its domain, drawn in a graph and evaluated
doenetML: |
    <graph>
      <piecewiseFunction name="pf">
        <function domain="(-infinity,0)">-x</function>
        <function domain="[0,infinity)">x^2</function>
      </piecewiseFunction>
    </graph>
    <p name="p">$$pf(-2) $$pf(3)</p>
expect:
    shows: "[graph: curve] 2 9"
    showsOf:
        - { name: p, shows: "2 9" }
```

```yaml case
name: a piece with no formula is a blank on its line, and the other pieces are drawn
doenetML: |
    <setup><piecewiseFunction name="pf"><function domain="[0,1]">x+5</function><function through="(0,0) (1,1) (2,0)"/></piecewiseFunction></setup>
    <p name="p">$pf</p><p name="q">$$pf(0.5) $$pf(2)</p>
expect: { showsOf: [{ name: p, shows: "«a»x+5«b»＿«c»" }, { name: q, shows: "5.5 0" }] }
expectedFailures:
    cells:
        ref: "#4828"
        reason: "the whole function is drawn as a blank"
        fails:
            - "after the load: p shows"
```

## Interpolation and extrema

### function.interpolated: with no formula, `through`, `minima` and `maxima` give points it passes through

**Statement.** A function with no formula, written with `through`, `minima` or `maxima`, each a
list of points, is not the function 0 (function.formula) but a function of its variable that
passes through each point written, with a local minimum at each point of `minima` and a local
maximum at each point of `maxima`; `extrema` gives points that are either
(function.interpolated-points). With one point of `minima` alone it is the parabola with its
vertex there, `minima="(3,4)"` taking the values of `(x-3)^2+4`, and with one point of `maxima`
alone the parabola opening down, `maxima="(-1,2)"` those of `-(x+1)^2+2`. How it goes between its
points and past them is function.interpolated-shape. A formula written beside these points isn't used, with
a warning at the function (DIAGNOSTICS-2.1). A third coordinate of a point in `through` is dropped, with a
warning at the attribute.

```yaml case
name: a parabola through one extremum, and a function through points and extrema
doenetML: |
    <setup>
      <function name="f" minima="(3,4)"/>
      <function name="g" maxima="(-1,2)"/>
      <function name="h" minima="(3,4)" through="(-1,5) (4,2)" maxima="(1,0)"/>
    </setup>
    <p name="p">$$f(1) $$f(3) $$g(0) $$g(-1)|$$h(-1) $$h(1) $$h(3) $$h(4)</p>
expect:
    showsOf:
        - { name: p, shows: "8 4 1 2|5 0 4 2" }
```

```yaml case
name: a third coordinate in through is dropped, with a warning
principle: DIAGNOSTICS-2.1
doenetML: <setup><function name="f" through="(1,2) (5,6,7) (3,0)"/></setup><p name="p">$$f(1) $$f(5) $$f(3)</p>
expect:
    showsOf: [{ name: p, shows: "2 6 0" }]
    diagnostics: [{ level: warning, marks: 'through="(1,2) (5,6,7) (3,0)"' }]
expectedFailures:
    js:
        ref: "#4803"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "through=\"(1,2) (5,6,7) (3,0)\""'
```

```yaml case
name: a formula beside points is ignored, with a warning at the function, and a function whose formula evaluates that one has its points
principle: [function.interpolated, DIAGNOSTICS-2.1]
doenetML: |
    <setup><function name="f" maxima="(2,3)">x^2</function><function name="g" through="(0,0) (1,1)">x^2</function><function name="h">$$f(x+1)+1</function></setup><p name="p">$$f(2) $$f(0)|$$g(3)|$$h(1)</p>
expect:
    showsOf: [{ name: p, shows: "3 -1|3|4" }]
    diagnostics: [{ level: warning, marks: '<function name="f" maxima="(2,3)">x^2</function>' }, { level: warning, marks: '<function name="g" through="(0,0) (1,1)">x^2</function>' }]
expectedFailures:
    js:
        ref: "#5870"
        reason: "no diagnostic"
        fails:
            - 'after the load: no warning at "<function name=\"f\" maxima=\"(2,3)\">x^2</function>"'
            - 'after the load: no warning at "<function name=\"g\" through=\"(0,0) (1,1)\">x^2</function>"'
```

### function.interpolated-points: `minima`, `maxima` and `extrema` say where it turns, and may leave a coordinate out

**Statement.** The points of `minima` are local minima of an interpolated function
(function.interpolated), those of `maxima` local maxima, and those of `extrema` either, whichever
fits beside the points next to them (for one with nothing before it, see the open items); one
extremum alone is a maximum. An extremum may leave out a
coordinate: `(2,)` gives where it is and `(,2)`, or `(2)`, how high. Alone, the coordinate left out
is 0. Beside others, it is chosen to fit: a height left out is the height that lets the points
beside it be what they are, and a place left out is between two of them or past the last one, as the
cases show. An extremum written is at least `yScale` (function.interpolated-shape) above or below each
point next to it. Where the points written don't allow that (two minima, or a minimum above the maximum
next to it, or less than `yScale` below it), the function turns between them, and `$f.maxima` and
`$f.minima` list the turns added with those written. The points of `through`, `minima`, `maxima` and `extrema` may be references to
points, which the function follows (VALUES-1.1), and an extend that writes one of the attributes has
its own (REFERENCES-1.5).

```yaml case
name: one extremum, with a coordinate left out or not
doenetML: |
    <setup>
      <function name="a" minima="(2)"/><function name="b" minima="( ,2)"/><function name="c" minima="(,2)"/>
      <function name="d" minima="(2, )"/><function name="e" minima="(2,)"/><function name="f" minima="(2,-3)"/>
      <function name="g" maxima="(3)"/><function name="h" extrema="(2,-3)"/>
    </setup>
    <p name="p">$$a(-2) $$a(0) $$a(1)|$$b(-2) $$b(0) $$b(1)|$$c(-2) $$c(0) $$c(1)</p>
    <p name="q">$$d(0) $$d(2) $$d(3)|$$e(0) $$e(2) $$e(3)|$$f(0) $$f(2) $$f(3)|$$g(0) $$g(1) $$g(2)|$$h(0) $$h(2) $$h(3)</p>
expect:
    showsOf:
        - { name: p, shows: "6 2 3|6 2 3|6 2 3" }
        - { name: q, shows: "4 0 1|4 0 1|1 -3 -2|3 2 -1|-7 -3 -4" }
```

```yaml case
name: two extrema, each kind written or left to extrema
doenetML: |
    <setup>
      <function name="a" minima="(0,0)" maxima="(1,1)"/><function name="b" minima="(0,0)" extrema="(1,1)"/><function name="c" extrema="(0,0)" maxima="(1,1)"/>
      <function name="d" extrema="(0,0) (1,0)"/><function name="e" extrema="(0,0) (1,2)"/><function name="f" extrema="(0,0) (1,-2)"/>
    </setup>
    <p name="p">$$a(-2) $$a(0) $$a(0.5) $$a(1) $$a(3)|$$b(-2) $$b(0) $$b(0.5) $$b(1) $$b(3)|$$c(-2) $$c(0) $$c(0.5) $$c(1) $$c(3)</p>
    <p name="q">$$d(-2) $$d(0) $$d(0.5) $$d(1) $$d(3)|$$e(-2) $$e(0) $$e(0.5) $$e(1) $$e(3)|$$f(-2) $$f(0) $$f(0.5) $$f(1) $$f(3)</p>
expect:
    showsOf:
        - { name: p, shows: "4 0 0.5 1 -3|4 0 0.5 1 -3|4 0 0.5 1 -3" }
        - { name: q, shows: "-4 0 -1 0 -4|4 0 1 2 -2|-4 0 -1 -2 2" }
```

```yaml case
principle: function.extrema
name: two minima with a height left out, and a maximum between them with its place left out
doenetML: |
    <setup>
      <function name="a" minima="(-2, ) (2, 1)"/>
      <function name="b" minima="(-2, ) (2,1)" maxima="( , 5)"/>
      <function name="c" minima="(-2,) (2, 1)" extrema="(,5)"/>
    </setup>
    <p name="p">$$a(-4) $$a(-2) $$a(0) $$a(2) $$a(4)|$$b(-4) $$b(-2) $$b(0) $$b(2) $$b(4)|$$c(-4) $$c(-2) $$c(0) $$c(2) $$c(4)</p>
    <p name="q">$a.minima|$a.maxima|$b.maxima|$c.maxima</p>
expect:
    showsOf:
        - { name: p, shows: "5 1 2 1 5|5 1 5 1 5|5 1 5 1 5" }
        - { name: q, shows: "( -2, 1 ), ( 2, 1 )|( 0, 2 )|( 0, 5 )|( 0, 5 )" }
```

```yaml case
principle: function.extrema
name: a place left out that fits between no two points is past the last one, with more turns if it needs them
doenetML: |
    <setup>
      <function name="a" minima="(0,0)" maxima="(,5)"/><function name="b" through="(0,0) (3,1)" maxima="(,5)"/><function name="c" minima="(0,0)" maxima="(,5) (,7)"/>
      <function name="d" minima="(0,0) (4,1) (8,2)" maxima="(,5)"/><function name="e" minima="(0,3)" maxima="(,2)"/>
    </setup>
    <p name="p">$a.maxima|$b.maxima|$c.maxima|$d.maxima|$e.maxima</p>
expect: { showsOf: [{ name: p, shows: "( 1, 5 )|( 4, 5 )|( 1, 5 ), ( 3, 7 )|( 2, 5 ), ( 6, 3 )|( 0.667, 4 ), ( 2, 2 )" }] }
```

```yaml case
principle: function.extrema
name: a maximum beside a higher minimum, or a minimum beside a lower maximum, is joined to it by two more turns, or by one with extrema
doenetML: |
    <setup>
      <function name="a" maxima="(-2,1)" minima="(2,2)"/><function name="b" minima="(-2,3)" maxima="(2,2)"/>
      <function name="c" maxima="(-2,1)" extrema="(2,2)"/><function name="d" minima="(-2,3)" extrema="(2,2)"/><function name="e" extrema="(-2,3)" maxima="(2,2)"/>
    </setup>
    <p name="p">$$a(-3) $$a(-2) $$a(-2/3) $$a(0) $$a(2/3) $$a(2) $$a(3)|$$b(-3) $$b(-2) $$b(-2/3) $$b(0) $$b(2/3) $$b(2) $$b(3)</p>
    <p name="q">$$c(-3) $$c(-2) $$c(0) $$c(2) $$c(3)|$$d(-3) $$d(-2) $$d(0) $$d(2) $$d(3)|$$e(-3) $$e(-2) $$e(0) $$e(2) $$e(3)</p>
expect:
    showsOf:
        - { name: p, shows: "0 1 0 1.5 3 2 3|4 3 4 2.5 1 2 1" }
        - { name: q, shows: "0 1 0 2 1|4 3 4 2 3|2 3 1 2 1" }
```

```yaml case
principle: function.extrema
name: an extremum less than yScale above or below the point beside it is joined to it by more turns
doenetML: |
    <setup>
      <function name="a" minima="(0,0)" maxima="(3,0.5)"/><function name="b" yScale="0.5" minima="(0,0)" maxima="(3,0.5)"/>
      <function name="c" through="(0,0)" maxima="(4,0.5)"/><function name="d" yScale="0.5" through="(0,0)" maxima="(4,0.5)"/>
      <function name="e" yScale="2" maxima="(0,1)" minima="(3,0)"/><function name="f" yScale="2" minima="(0,1)" through="(4,2)"/>
    </setup>
    <p name="p">$a.extrema|$b.extrema|$c.extrema|$d.extrema</p><p name="q">$e.extrema|$f.extrema</p>
expect:
    showsOf:
        - { name: p, shows: "( 0, 0 ), ( 1, 1 ), ( 2, -0.5 ), ( 3, 0.5 )|( 0, 0 ), ( 3, 0.5 )|( 2, -0.5 ), ( 4, 0.5 )|( 4, 0.5 )" }
        - { name: q, shows: "( 0, 1 ), ( 1, -1 ), ( 2, 2 ), ( 3, 0 )|( 0, 1 ), ( 2, 3 )" }
```

```yaml case
principle: REFERENCES-1.5
name: extrema read from points and from an extend of one, and an extend that writes its own
doenetML: |
    <setup>
      <point name="A">(3,-2)</point><point name="B" extend="$A" x="5"/><point name="C" extend="$A" y="2"/>
      <function name="f" extrema="$A $B"/><function name="g" extrema="$B $C"/>
      <function name="h" minima="(2,3)" maxima="(4,4)"/><function name="k" extend="$h" maxima="(0,4)"/><function name="l" extend="$h" minima="(6,3)"/>
      <function name="m" through="(0,2) (2,1) (3,2)"/><function name="n" extend="$m" through="(1,5) (4,2)"/><function name="o" extend="$m" throughSlopes="1 2 -3"/>
    </setup>
    <p name="p">$$f(2) $$f(3) $$f(4) $$f(5) $$f(6)|$$g(2) $$g(3) $$g(4) $$g(5) $$g(6)</p>
    <p name="q">$$h(1) $$h(2) $$h(3) $$h(4) $$h(5)|$$k(-1) $$k(0) $$k(1) $$k(2) $$k(3)|$$l(3) $$l(4) $$l(5) $$l(6) $$l(7)</p>
    <p name="r">$$m(0) $$m(2) $$m(3)|$$n(-1) $$n(1) $$n(3) $$n(4)|$$o(-2) $$o(0) $$o(2) $$o(3) $$o(5)</p>
expect:
    showsOf:
        - { name: p, shows: "-3 -2 -3 -2 -3|1 2 0 -2 -1" }
        - { name: q, shows: "4 3 3.5 4 3|3 4 3.5 3 4|3 4 3.5 3 4" }
        - { name: r, shows: "2 1 2|7 5 3 2|0 2 1 2 -4" }
```

```yaml case
principle: [function.extrema, VALUES-1.1]
name: two functions whose points read each other's extrema follow a drag
doenetML: |
    <graph>
      <point name="A">(1,2)</point><point name="B">(3,4)</point><point name="C">(-5,7)</point><point name="D">(8,-1)</point>
      <function name="f1" yScale="5" maxima="($f2.numMaxima,$f2.numMinima)" through="(-8,5) (9,10)"/>
      <function name="f2" yScale="$f1.yScale" through="$A $B $C $D" maxima="(0, )"/>
    </graph>
    <p name="p">$f1.numMaxima $f1.numMinima|$f2.numMaxima $f2.numMinima|$f1.maxima|$f2.xScale $f2.yScale</p>
expect: { showsOf: [{ name: p, shows: "1 2|2 1|( 2, 1 )|1 5" }] }
steps:
    - { do: drag, name: A, to: [2, 6], expect: { showsOf: [{ name: p, shows: "1 2|1 0|( 1, 0 )|1 5" }] } }
    - { do: drag, name: B, to: [3, 7], expect: { showsOf: [{ name: p, shows: "1 2|2 1|( 2, 1 )|1 5" }] } }
    - { do: drag, name: C, to: [9, 0], expect: { showsOf: [{ name: p, shows: "1 2|2 2|( 2, 2 )|1 5" }] } }
```

### function.interpolated-shape: between its points it turns nowhere it needn't, and past them it goes on as it was

**Statement.** Between two neighboring points an interpolated function only rises or only falls,
unless it must turn between them (function.interpolated-points), or `throughSlopes` makes it
(function.through-slopes). Past its first or last point it goes on as a line, with its slope there,
when that point is one of `through`, and as half a parabola when it is an extremum. Through one point
alone it is constant, and through two alone it is the line through them. `xScale` and `yScale`,
positive numbers, `1` unless written, are the parabola's width and height: `minima="(a,b)"` is
`yScale ((x-a)/xScale)^2 + b`. `$f.xScale` and `$f.yScale` are the two.

```yaml case
name: xScale and yScale of a minimum and of a maximum, and as properties, an extend's too
doenetML: |
    <mathInput name="s" prefill="3"/>
    <setup><function name="a" xScale="$s" minima="(2)"/><function name="b" xScale="3" yScale="5" minima="(2)"/><function name="c" xScale="3" maxima="(3)"/><function name="d" xScale="3" yScale="5" maxima="(3)"/><function name="e" extend="$a"/></setup>
    <p name="p">$$a(0) $$a(6) $$a(-6)|$$b(0) $$b(3) $$b(-6)|$$c(0) $$c(3) $$c(-6)|$$d(0) $$d(3) $$d(-6)</p>
    <p name="q">$a.xScale $a.yScale|$b.xScale $b.yScale|$e.xScale</p>
expect:
    showsOf:
        - { name: p, shows: "2 6 6|2 7 22|3 2 -1|3 -2 -17" }
        - { name: q, shows: "3 1|3 5|3" }
    diagnostics: [{ level: info, marks: 'xScale="$s"' }]
steps:
    - { do: typeMath, name: s, value: "6", expect: { showsOf: [{ name: p, shows: "2 3 3|2 7 22|3 2 -1|3 -2 -17" }, { name: q, shows: "6 1|3 5|6" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "xScale=\"$s\""'
```

```yaml case
name: one point, two points, and points with a maximum among them
doenetML: |
    <setup>
      <function name="a" through="(-6,-1)"/><function name="b" through="(0,0) (2,4)"/><function name="c" through="(0,2) (2,1) (3,2)"/>
      <function name="d" maxima="(-2,2)" through="(-5,0) (-6,-1) (0,0) (1,0)"/>
    </setup>
    <p name="p">$$a(-12) $$a(-6) $$a(12)|$$b(-1) $$b(1) $$b(5)|$$c(-2) $$c(-1) $$c(0) $$c(2) $$c(3) $$c(4) $$c(5)</p>
    <p name="q">$$d(-6) $$d(-5) $$d(-2) $$d(0) $$d(1) $$d(2) $$d(3)</p>
    <p name="r"><math simplify>$$d(-8) - 2$$d(-7) + $$d(-6)</math></p>
expect:
    showsOf:
        - { name: p, shows: "-1 -1 -1|-2 2 10|4 3 2 1 2 4 6" }
        - { name: q, shows: "-1 0 2 0 0 0 0" }
        - { name: r, shows: "0" }
```

```yaml case
principle: function.extrema
name: through points that only rise, it only rises
doenetML: |
    <setup><function name="f" through="(-5,0) (-4,0.1) (-3,0.3) (-2,3) (-1,3.1) (0,3.2) (1,5)" maxima="(6,6)"/></setup>
    <p name="p">$$f(-5) $$f(-4) $$f(-3) $$f(-2) $$f(-1) $$f(0) $$f(1) $$f(6) $$f(7) $$f(8)</p>
    <p name="q">$f.numMinima|$f.maxima</p>
expect:
    showsOf:
        - { name: p, shows: "0 0.1 0.3 3 3.1 3.2 5 6 5 2" }
        - { name: q, shows: "0|( 6, 6 )" }
```

```yaml case
name: an xScale from an empty input is 1 until a number is typed, with an info at load, and an extend's follows it
principle: [function.interpolated-shape, DIAGNOSTICS-2.9]
doenetML: |
    <mathInput name="mi"/><setup><function name="f" minima="(0,1)" xScale="$mi"/><function name="g" extend="$f"/></setup><p name="p">$f.xScale $g.xScale $$g(2)</p>
expect: { showsOf: [{ name: p, shows: "1 1 5" }], diagnostics: [{ level: info, marks: 'xScale="$mi"' }] }
steps:
    - { do: typeMath, name: mi, value: "2", expect: { showsOf: [{ name: p, shows: "2 2 2" }] } }
    - { do: typeMath, name: mi, value: "", expect: { showsOf: [{ name: p, shows: "1 1 5" }] } }
expectedFailures:
    js:
        ref: "#5837"
        reason: "NaN, with no info"
        fails:
            - "after the load: p shows"
            - 'no info at "xScale=\"$mi\""'
            - "after step 2 (typeMath): p shows"
    cells:
        ref: "#5837"
        reason: "a blank"
        fails:
            - "after the load: p shows"
            - "after step 2 (typeMath): p shows"
```

### function.through-slopes: `throughSlopes` gives the slope at each `through` point

**Statement.** `throughSlopes` lists the function's slope at each point of `through`, in order. A
point with none has the slope that fits the points beside it. Slopes that can't be had by only
rising or only falling make the function turn between its points. A slope read from a value follows
it (VALUES-1.1). While that value is a blank or isn't a number, it is as if that slope weren't given, with
an info at `throughSlopes` at load (DIAGNOSTICS-2.9).

```yaml case
principle: derivative.interpolated
name: the slopes at one point and at three, and past them
doenetML: |
    <setup>
      <function name="a" through="(-6,-1)" throughSlopes="3"/>
      <function name="b" through="(0,2) (2,1) (3,2)" throughSlopes="0.5 2 -1"/><derivative name="d">$b</derivative>
      <function name="c" through="(0,0) (1,1) (2,0)" throughSlopes="1"/><derivative name="e">$c</derivative>
    </setup>
    <p name="p">$$a(-12) $$a(-6) $$a(-2) $$a(12)|$$b(-2) $$b(0) $$b(2) $$b(3) $$b(5)|$$d(0) $$d(2) $$d(3)|$$c(-1) $$c(0)|$$e(0) $$e(1) $$e(2)</p>
expect: { showsOf: [{ name: p, shows: "-19 -1 11 53|1 2 1 2 0|0.5 2 -1|-1 0|1 0 -2" }] }
```

```yaml case
name: slopes from a slider
doenetML: |
    <slider name="s" from="-3" to="3" step="1" initialValue="2"/>
    <setup><function name="f" through="(-6,-1)" throughSlopes="$s"/><function name="g" through="(-6,-1) (3,8)" throughSlopes="$s $s"/><derivative name="d">$g</derivative></setup>
    <p name="p">$$f(-12) $$f(-2)|$$g(-9) $$g(-6) $$g(3) $$g(6)|$$d(-6) $$d(3)</p>
expect: { showsOf: [{ name: p, shows: "-13 7|-7 -1 8 14|2 2" }] }
steps:
    - { do: slide, name: s, to: -3, expect: { showsOf: [{ name: p, shows: "17 -13|8 -1 8 -1|-3 -3" }] } }
```

```yaml case
name: a slope from an input that is empty is as if it weren't given, with an info at load, and follows what is typed
principle: [function.through-slopes, DIAGNOSTICS-2.9]
doenetML: |
    <mathInput name="mi"/><setup><function name="f" through="(1,2)" throughSlopes="$mi"/><function name="g" through="(1,2) (3,4)" throughSlopes="$mi 1"/></setup><p name="p">$$f(2) $$g(2)</p>
expect: { showsOf: [{ name: p, shows: "2 3" }], diagnostics: [{ level: info, marks: 'throughSlopes="$mi"' }, { level: info, marks: 'throughSlopes="$mi 1"' }] }
steps:
    - { do: typeMath, name: mi, value: "2", expect: { showsOf: [{ name: p, shows: "4 3.25" }] } }
    - { do: typeMath, name: mi, value: "-3", expect: { showsOf: [{ name: p, shows: "-1 2" }] } }
    - { do: typeMath, name: mi, value: "", expect: { showsOf: [{ name: p, shows: "2 3" }] } }
expectedFailures:
    js:
        ref: "#5200, #3949"
        reason: "an info at the tag, only while the slope isn't a number"
        fails:
            - 'no info at "throughSlopes=\"$mi\""'
            - 'no info at "throughSlopes=\"$mi 1\""'
            - 'after the load: unexpected info doenet-w0040 at "<function name=\"f\" through=\"(1,2)\" throughSlopes=\"$mi\"/>"'
            - 'after the load: unexpected info doenet-w0040 at "<function name=\"g\" through=\"(1,2) (3,4)\" throughSlopes=\"$mi 1\"/>"'
            - 'after step 3 (typeMath): unexpected info doenet-w0040 at "<function name=\"f\" through=\"(1,2)\" throughSlopes=\"$mi\"/>"'
            - 'after step 3 (typeMath): unexpected info doenet-w0040 at "<function name=\"g\" through=\"(1,2) (3,4)\" throughSlopes=\"$mi 1\"/>"'
```

### function.points-not-numbers: an entry that isn't a point of numbers is an error, and the others make the function

**Statement.** An entry of `through`, `minima`, `maxima` or `extrema` written as something that
isn't a point whose coordinates are numbers (`(a,b)`, `A`), or as a point with neither coordinate (`(,)`), or a
point of `through` with one left out (`(2,)`), or one of `throughSlopes` that isn't a number (`5a`), is an error at its attribute
(DIAGNOSTICS-2.8), and the function is made from the other entries. With none left, it is the
function made without the attribute. An entry that reads a value that can change, such as an input, is no error, but an info
at its attribute (DIAGNOSTICS-2.9). While a coordinate in it is a blank, the function is a blank everywhere, since the value isn't
known yet; while one is something that isn't a number, such as a letter, that entry is left out. While a slope is either, it is
as if it weren't given.

```yaml case
name: while a coordinate of a through point reads a blank input the function is a blank, and while it is a letter that point is left out
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="m"/><setup><function name="f" through="(1,$m) (2,3) (4,5)"/></setup>
    <p name="p">$$f(1)|$$f(2)|$$f(4)</p>
expect:
    showsOf: [{ name: p, shows: "＿|＿|＿" }]
    diagnostics: [{ level: info, marks: 'through="(1,$m) (2,3) (4,5)"' }]
steps:
    - { do: typeMath, name: m, value: "7", expect: { showsOf: [{ name: p, shows: "7|3|5" }] } }
    - { do: typeMath, name: m, value: "a", expect: { showsOf: [{ name: p, shows: "2|3|5" }] } }
    - { do: typeMath, name: m, value: "", expect: { showsOf: [{ name: p, shows: "＿|＿|＿" }] } }
expectedFailures:
    js:
        ref: "#5200"
        reason: "a blank leaves the point out, and the info is at the function"
        fails:
            - 'after the load: p shows'
            - 'after the load: no info at "through=\"(1,$m) (2,3) (4,5)\""'
            - 'after the load: unexpected info doenet-w0040 at "<function name=\"f\" through=\"(1,$m) (2,3) (4,5)\"/>"'
            - 'after step 1 (typeMath): no info at "through=\"(1,$m) (2,3) (4,5)\""'
            - 'after step 2 (typeMath): no info at "through=\"(1,$m) (2,3) (4,5)\""'
            - 'after step 2 (typeMath): unexpected info doenet-w0040 at "<function name=\"f\" through=\"(1,$m) (2,3) (4,5)\"/>"'
            - 'after step 3 (typeMath): p shows'
            - 'after step 3 (typeMath): no info at "through=\"(1,$m) (2,3) (4,5)\""'
            - 'after step 3 (typeMath): unexpected info doenet-w0040 at "<function name=\"f\" through=\"(1,$m) (2,3) (4,5)\"/>"'
```

```yaml case
name: while a coordinate of an extremum reads a blank input the function is a blank, and while it is a letter that extremum is left out
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="m"/><setup><function name="f" maxima="(1,$m)"/><function name="g" minima="(1,$m)"/><function name="h" extrema="(1,$m)"/></setup>
    <p name="p">$$f(1) $$f(2)|$$g(1) $$g(2)|$$h(1) $$h(2)</p>
expect:
    showsOf: [{ name: p, shows: "＿ ＿|＿ ＿|＿ ＿" }]
    diagnostics: [{ level: info, marks: 'maxima="(1,$m)"' }, { level: info, marks: 'minima="(1,$m)"' }, { level: info, marks: 'extrema="(1,$m)"' }]
steps:
    - { do: typeMath, name: m, value: "7", expect: { showsOf: [{ name: p, shows: "7 6|7 8|7 6" }] } }
    - { do: typeMath, name: m, value: "a", expect: { showsOf: [{ name: p, shows: "0 0|0 0|0 0" }] } }
    - { do: typeMath, name: m, value: "", expect: { showsOf: [{ name: p, shows: "＿ ＿|＿ ＿|＿ ＿" }] } }
expectedFailures:
    cells:
        ref: "#6023"
        reason: "no info at the attribute"
        fails:
            - 'after the load: no info at "maxima=\"(1,$m)\""'
            - 'after the load: no info at "minima=\"(1,$m)\""'
            - 'after the load: no info at "extrema=\"(1,$m)\""'
            - 'after step 1 (typeMath): no info at "maxima=\"(1,$m)\""'
            - 'after step 1 (typeMath): no info at "minima=\"(1,$m)\""'
            - 'after step 1 (typeMath): no info at "extrema=\"(1,$m)\""'
            - 'after step 2 (typeMath): no info at "maxima=\"(1,$m)\""'
            - 'after step 2 (typeMath): no info at "minima=\"(1,$m)\""'
            - 'after step 2 (typeMath): no info at "extrema=\"(1,$m)\""'
            - 'after step 3 (typeMath): no info at "maxima=\"(1,$m)\""'
            - 'after step 3 (typeMath): no info at "minima=\"(1,$m)\""'
            - 'after step 3 (typeMath): no info at "extrema=\"(1,$m)\""'
    js:
        ref: "#5200"
        reason: "a blank leaves the extremum out, and the info is at the function"
        fails:
            - 'after the load: p shows'
            - 'after the load: no info at "maxima=\"(1,$m)\""'
            - 'after the load: no info at "minima=\"(1,$m)\""'
            - 'after the load: no info at "extrema=\"(1,$m)\""'
            - 'after the load: unexpected info doenet-w0040 at "<function name=\"f\" maxima=\"(1,$m)\"/>"'
            - 'after the load: unexpected info doenet-w0040 at "<function name=\"g\" minima=\"(1,$m)\"/>"'
            - 'after the load: unexpected info doenet-w0040 at "<function name=\"h\" extrema=\"(1,$m)\"/>"'
            - 'after step 1 (typeMath): no info at "maxima=\"(1,$m)\""'
            - 'after step 1 (typeMath): no info at "minima=\"(1,$m)\""'
            - 'after step 1 (typeMath): no info at "extrema=\"(1,$m)\""'
            - 'after step 2 (typeMath): no info at "maxima=\"(1,$m)\""'
            - 'after step 2 (typeMath): no info at "minima=\"(1,$m)\""'
            - 'after step 2 (typeMath): no info at "extrema=\"(1,$m)\""'
            - 'after step 2 (typeMath): unexpected info doenet-w0040 at "<function name=\"f\" maxima=\"(1,$m)\"/>"'
            - 'after step 2 (typeMath): unexpected info doenet-w0040 at "<function name=\"g\" minima=\"(1,$m)\"/>"'
            - 'after step 2 (typeMath): unexpected info doenet-w0040 at "<function name=\"h\" extrema=\"(1,$m)\"/>"'
            - 'after step 3 (typeMath): p shows'
            - 'after step 3 (typeMath): no info at "maxima=\"(1,$m)\""'
            - 'after step 3 (typeMath): no info at "minima=\"(1,$m)\""'
            - 'after step 3 (typeMath): no info at "extrema=\"(1,$m)\""'
            - 'after step 3 (typeMath): unexpected info doenet-w0040 at "<function name=\"f\" maxima=\"(1,$m)\"/>"'
            - 'after step 3 (typeMath): unexpected info doenet-w0040 at "<function name=\"g\" minima=\"(1,$m)\"/>"'
            - 'after step 3 (typeMath): unexpected info doenet-w0040 at "<function name=\"h\" extrema=\"(1,$m)\"/>"'
```

```yaml case
name: while a slope reads an input that is blank or a letter, it is as if it weren't given
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="m"/><setup><function name="f" through="(1,2) (3,4)" throughSlopes="$m 0"/></setup>
    <p name="p">$$f(1)|$$f(2)</p>
expect:
    showsOf: [{ name: p, shows: "2|3.25" }]
    diagnostics: [{ level: info, marks: 'throughSlopes="$m 0"' }]
steps:
    - { do: typeMath, name: m, value: "5", expect: { showsOf: [{ name: p, shows: "2|4.25" }] } }
    - { do: typeMath, name: m, value: "a", expect: { showsOf: [{ name: p, shows: "2|3.25" }] } }
expectedFailures:
    js:
        ref: "#5200"
        reason: "an info at the function, not at the attribute"
        fails:
            - 'after the load: no info at "throughSlopes=\"$m 0\""'
            - 'after the load: unexpected info doenet-w0040 at "<function name=\"f\" through=\"(1,2) (3,4)\" throughSlopes=\"$m 0\"/>"'
            - 'after step 1 (typeMath): no info at "throughSlopes=\"$m 0\""'
            - 'after step 2 (typeMath): no info at "throughSlopes=\"$m 0\""'
            - 'after step 2 (typeMath): unexpected info doenet-w0040 at "<function name=\"f\" through=\"(1,2) (3,4)\" throughSlopes=\"$m 0\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a point and a slope with letters in them, beside others that are numbers
doenetML: |
    <setup><function name="f" through="(1,2) (a,b)" extrema="(5,6) (2,a)" maxima="(c,3)" minima="(d,e)" throughSlopes="5a"/></setup>
    <p name="p">$$f(-3) $$f(1) $$f(5) $$f(7)</p>
expect:
    showsOf: [{ name: p, shows: "-10 2 6 2" }]
    diagnostics:
        - { level: error, marks: 'through="(1,2) (a,b)"' }
        - { level: error, marks: 'extrema="(5,6) (2,a)"' }
        - { level: error, marks: 'maxima="(c,3)"' }
        - { level: error, marks: 'minima="(d,e)"' }
        - { level: error, marks: 'throughSlopes="5a"' }
expectedFailures:
    js:
        ref: "#5200"
        reason: "warnings at the function, not an error at each attribute"
        fails:
            - 'after the load: no error at "through=\"(1,2) (a,b)\""'
            - 'after the load: no error at "extrema=\"(5,6) (2,a)\""'
            - 'after the load: no error at "maxima=\"(c,3)\""'
            - 'after the load: no error at "minima=\"(d,e)\""'
            - 'after the load: no error at "throughSlopes=\"5a\""'
            - 'after the load: unexpected warning doenet-w0040 at "<function name=\"f\" through=\"(1,2) (a,b)\" extrema=\"(5,6) (2,a)\" maxima=\"(c,3)\" minima=\"(d,e)\" throughSlopes=\"5a\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: with nothing left it is the function 0
doenetML: |
    <setup><function name="f" through="A" minima="B" maxima="C" extrema="D" throughSlopes="E"/></setup>
    <p name="p">$$f(1)</p>
expect:
    showsOf: [{ name: p, shows: "0" }]
    diagnostics:
        - { level: error, marks: 'through="A"' }
        - { level: error, marks: 'minima="B"' }
        - { level: error, marks: 'maxima="C"' }
        - { level: error, marks: 'extrema="D"' }
        - { level: error, marks: 'throughSlopes="E"' }
expectedFailures:
    js:
        ref: "#5200"
        reason: "warnings, not an error at each attribute, and none at throughSlopes"
        fails:
            - 'after the load: no error at "through=\"A\""'
            - 'after the load: no error at "minima=\"B\""'
            - 'after the load: no error at "maxima=\"C\""'
            - 'after the load: no error at "extrema=\"D\""'
            - 'after the load: no error at "throughSlopes=\"E\""'
            - 'after the load: unexpected warning doenet-w0040 at "<function name=\"f\" through=\"A\" minima=\"B\" maxima=\"C\" extrema=\"D\" throughSlopes=\"E\"/>"'
            - 'after the load: unexpected warning doenet-w0106 at "minima=\"B\""'
            - 'after the load: unexpected warning doenet-w0106 at "maxima=\"C\""'
            - 'after the load: unexpected warning doenet-w0106 at "extrema=\"D\""'
```

```yaml case
name: a through point with one coordinate left out is an error at through, and the others make the function
principle: DIAGNOSTICS-2.8
doenetML: |
    <setup><function name="f" through="(0,3) (2,) (5,8)"/><function name="g" through="(0,3) (,7) (5,8)"/></setup>
    <p name="p">$$f(0) $$f(2) $$f(5)|$$g(0) $$g(2) $$g(5)</p>
expect:
    showsOf: [{ name: p, shows: "3 5 8|3 5 8" }]
    diagnostics:
        - { level: error, marks: 'through="(0,3) (2,) (5,8)"' }
        - { level: error, marks: 'through="(0,3) (,7) (5,8)"' }
expectedFailures:
    cells:
        ref: "#6018"
        reason: "the coordinate left out is a number, silently"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "through=\"(0,3) (2,) (5,8)\""'
            - 'after the load: no error at "through=\"(0,3) (,7) (5,8)\""'
    js:
        ref: "#6018"
        reason: "a warning at the function, not an error at through"
        fails:
            - 'after the load: no error at "through=\"(0,3) (2,) (5,8)\""'
            - 'after the load: no error at "through=\"(0,3) (,7) (5,8)\""'
            - 'after the load: unexpected warning doenet-w0040 at "<function name=\"f\" through=\"(0,3) (2,) (5,8)\"/>"'
            - 'after the load: unexpected warning doenet-w0040 at "<function name=\"g\" through=\"(0,3) (,7) (5,8)\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a point with neither coordinate is an error at its attribute, and the others make the function
doenetML: |
    <setup><function name="a" maxima="(,)"/><function name="b" minima="(,) (2,3)"/><function name="c" extrema="(,)" through="(1,2) (3,4)"/><function name="d" through="(,) (1,2)"/></setup>
    <p name="p">$$a(1)|$$b(2) $$b(3)|$$c(1) $$c(3)|$$d(5)</p>
expect:
    showsOf: [{ name: p, shows: "0|3 4|2 4|2" }]
    diagnostics:
        - { level: error, marks: 'maxima="(,)"' }
        - { level: error, marks: 'minima="(,) (2,3)"' }
        - { level: error, marks: 'extrema="(,)"' }
        - { level: error, marks: 'through="(,) (1,2)"' }
expectedFailures:
    js:
        ref: "#5200"
        reason: "warnings at the function, not an error at each attribute"
        fails:
            - 'after the load: no error at "maxima=\"(,)\""'
            - 'after the load: no error at "minima=\"(,) (2,3)\""'
            - 'after the load: no error at "extrema=\"(,)\""'
            - 'after the load: no error at "through=\"(,) (1,2)\""'
            - 'after the load: unexpected warning doenet-w0041 at "<function name=\"a\" maxima=\"(,)\"/>"'
            - 'after the load: unexpected warning doenet-w0041 at "<function name=\"b\" minima=\"(,) (2,3)\"/>"'
            - 'after the load: unexpected warning doenet-w0041 at "<function name=\"c\" extrema=\"(,)\" through=\"(1,2) (3,4)\"/>"'
            - 'after the load: unexpected warning doenet-w0040 at "<function name=\"d\" through=\"(,) (1,2)\"/>"'
```

```yaml case
name: a through point whose coordinate an input gives is an info at load, and the function goes through it once it is a number
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="a" prefill="0"/><function name="f" through="($a,1) (2,3)"/><p name="p">$$f(5)</p>
expect:
    diagnostics:
        - { level: info, marks: 'through="($a,1) (2,3)"' }
steps:
    - { do: typeMath, name: a, value: "1", expect: { showsOf: [{ name: p, shows: "9" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load, only one at the function while the coordinate isn't a number"
        fails:
            - 'no info at "through=\"($a,1) (2,3)\""'
```

### function.same-x: two of its points at one `x` make it no function, a blank everywhere

**Statement.** No function passes through two points with one `x`, whether both are in `through`,
or one or both in `minima`, `maxima` or `extrema`, and whether or not their heights differ. While
two of its points share an `x`, a function is a blank at every number, isn't drawn, and has no
extrema, global ones included (VALUES-1.2); so is a function's derivative, and a `<curve>` holding the function isn't
drawn. The diagnostic is there at load and stays (DIAGNOSTICS-2.9), at the attribute that lists
both points, or at the function when they are in two:

| At load | Diagnostic |
|---|---|
| They share an `x`, and the reader can't change that | warning |
| They share an `x`, and the reader could separate them, by any drag | info |
| They don't, and the reader can't bring them together | none |
| They don't, and the reader can set the coordinates exactly (typed, by a slider or a button, or a point held to a grid) | info |
| They don't, and only free drags could bring them together | none |

```yaml case
principle: [DIAGNOSTICS-2.1, VALUES-1.2]
name: points written at one x are a warning, whichever attributes they are in
doenetML: |
    <graph>
      <function name="a" through="(0,2) (3,4) (3,5)"/>
      <function name="b" through="(3,4) (3,4)"/>
      <function name="c" minima="(1,2) (1,3)"/>
      <function name="d" through="(3,4)" maxima="(3,5)"/>
      <function name="e" through="(3,4) (4,5)"/>
    </graph>
    <setup><derivative name="da">$a</derivative></setup>
    <p name="p">$$a(3) $$a(1)|$$b(3)|$$c(1)|$$d(3)|$$e(3)|$$da(1)</p>
    <p name="q">$a.numExtrema</p><p name="r">$a.globalMaximum|$a.globalInfimum</p>
expect:
    showsOf: [{ name: p, shows: "＿ ＿|＿|＿|＿|4|＿" }, { name: q, shows: "0" }, { name: r, shows: "＿|＿" }]
    renders:
        a: { passesThrough: [[0, null], [1, null], [3, null]] }
        e: { passesThrough: [[3, 4], [4, 5]] }
    diagnostics:
        - { level: warning, marks: 'through="(0,2) (3,4) (3,5)"' }
        - { level: warning, marks: 'through="(3,4) (3,4)"' }
        - { level: warning, marks: 'minima="(1,2) (1,3)"' }
        - { level: warning, marks: '<function name="d" through="(3,4)" maxima="(3,5)"/>' }
expectedFailures:
    js:
        ref: "#5193, #5198"
        reason: "NaN, or nothing for a global extremum, not a blank, and the warnings are at the function"
        fails:
            - "after the load: p shows"
            - "after the load: r shows"
            - 'after the load: no warning at "through=\"(0,2) (3,4) (3,5)\""'
            - 'after the load: no warning at "through=\"(3,4) (3,4)\""'
            - 'after the load: no warning at "minima=\"(1,2) (1,3)\""'
            - 'after the load: unexpected warning doenet-w0042 at "<function name=\"a\" through=\"(0,2) (3,4) (3,5)\"/>"'
            - 'after the load: unexpected warning doenet-w0042 at "<function name=\"b\" through=\"(3,4) (3,4)\"/>"'
            - 'after the load: unexpected warning doenet-w0042 at "<function name=\"c\" minima=\"(1,2) (1,3)\"/>"'
            - 'after the load: unexpected warning doenet-w0042 at "$a"'
```

```yaml case
principle: DIAGNOSTICS-2.9
name: points a reader can drag, at one x at load, are an info that stays when they part
doenetML: |
    <graph><point name="P">(3,4)</point><point name="Q">(3,5)</point><function name="f" through="$P $Q"/></graph>
    <p name="p">$$f(3)</p>
expect:
    showsOf: [{ name: p, shows: "＿" }]
    diagnostics: [{ level: info, marks: 'through="$P $Q"' }]
steps:
    - do: drag
      name: Q
      to: [5, 5]
      expect:
          showsOf: [{ name: p, shows: "4" }]
expectedFailures:
    js:
        ref: "#5193, #3949"
        reason: "NaN, not a blank, and the info is at the function and goes"
        fails:
            - "after the load: p shows"
            - 'after the load: no info at "through=\"$P $Q\""'
            - 'after the load: unexpected info doenet-w0042 at "<function name=\"f\" through=\"$P $Q\"/>"'
            - 'after step 1 (drag): no info at "through=\"$P $Q\""'
```

```yaml case
principle: DIAGNOSTICS-2.9
name: apart at load, an x a slider or a button can set to the other's is an info, and one it can't is none
doenetML: |
    <slider name="s" from="1" to="6" step="1" initialValue="5"/>
    <slider name="t" from="4" to="6" step="1" initialValue="5"/>
    <setup><number name="n">4</number><function name="f" through="(3,4) ($s,5)"/><function name="g" through="(3,4) ($t,5)"/><function name="h" through="(3,4) ($n,5)"/></setup>
    <updateValue name="b" target="$n" newValue="3"/>
    <p name="p">$$f(3)|$$g(3)|$$h(3)</p>
expect:
    showsOf: [{ name: p, shows: "4|4|4" }]
    diagnostics:
        - { level: info, marks: 'through="(3,4) ($s,5)"' }
        - { level: info, marks: 'through="(3,4) ($n,5)"' }
steps:
    - do: slide
      name: s
      to: 3
      expect:
          showsOf: [{ name: p, shows: "＿|4|4" }]
    - do: click
      name: b
      expect:
          showsOf: [{ name: p, shows: "＿|4|＿" }]
expectedFailures:
    js:
        ref: "#5193, #3949"
        reason: "NaN, not a blank, and the info is at the function, only while the points share an x"
        fails:
            - 'after the load: no info at "through=\"(3,4) ($s,5)\""'
            - 'after the load: no info at "through=\"(3,4) ($n,5)\""'
            - "after step 1 (slide): p shows"
            - 'after step 1 (slide): no info at "through=\"(3,4) ($s,5)\""'
            - 'after step 1 (slide): no info at "through=\"(3,4) ($n,5)\""'
            - 'after step 1 (slide): unexpected info doenet-w0042 at "<function name=\"f\" through=\"(3,4) ($s,5)\"/>"'
            - "after step 2 (click): p shows"
            - 'after step 2 (click): no info at "through=\"(3,4) ($s,5)\""'
            - 'after step 2 (click): no info at "through=\"(3,4) ($n,5)\""'
            - 'after step 2 (click): unexpected info doenet-w0042 at "<function name=\"f\" through=\"(3,4) ($s,5)\"/>"'
            - 'after step 2 (click): unexpected info doenet-w0042 at "<function name=\"h\" through=\"(3,4) ($n,5)\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.9
name: apart at load, free points are no diagnostic, though a drag may bring them together, and a point held to a grid is an info
doenetML: |
    <graph>
      <point name="P">(3,4)</point><point name="Q">(5,5)</point><function name="f" through="$P $Q"/>
      <point name="R">(6,1)<constrainToGrid/></point><function name="g" through="(3,2) $R"/>
    </graph>
    <p name="p">$$f(3)|$$g(3)</p>
expect:
    showsOf: [{ name: p, shows: "4|2" }]
    diagnostics: [{ level: info, marks: 'through="(3,2) $R"' }]
steps:
    - do: drag
      name: Q
      to: [3, 5]
      expect:
          showsOf: [{ name: p, shows: "＿|2" }]
    - do: drag
      name: R
      to: [3.1, 1.2]
      expect:
          showsOf: [{ name: p, shows: "＿|＿" }]
expectedFailures:
    js:
        ref: "#5193, #3949"
        reason: "NaN, not a blank, and an info at the function while two points share an x"
        fails:
            - 'after the load: no info at "through=\"(3,2) $R\""'
            - "after step 1 (drag): p shows"
            - 'after step 1 (drag): no info at "through=\"(3,2) $R\""'
            - 'after step 1 (drag): unexpected info doenet-w0042 at "<function name=\"f\" through=\"$P $Q\"/>"'
            - "after step 2 (drag): p shows"
            - 'after step 2 (drag): no info at "through=\"(3,2) $R\""'
            - 'after step 2 (drag): unexpected info doenet-w0042 at "<function name=\"f\" through=\"$P $Q\"/>"'
            - 'after step 2 (drag): unexpected info doenet-w0042 at "<function name=\"g\" through=\"(3,2) $R\"/>"'
```

### function.extrema: `minima` and `maxima` are its local extrema, as points

**Statement.** `$f.minima` lists a function's local minima, each a point `(x, y)`, in the order of
their `x`, and `$f.numMinima` counts them; `$f.maxima` and `$f.numMaxima` are its local maxima,
and `$f.extrema` and `$f.numExtrema` both kinds together. `$f.minimumLocations` lists their `x`s and
`$f.minimumValues` their `y`s, and so for the maxima and the extrema. They are computed again when
its formula, its points or its domain changes (VALUES-1.1).

An extremum is a number in the function's domain where its value is greater, or less, than at the
numbers near it, so a stretch where it is constant has none, and neither has a pole. At an end the
domain includes there is one only where the function would have it if it went on past the end:
`cos(x)` on `[-π,2π]` has a maximum at `2π`, and `x^2` on `[1,3]` has no extremum. With no domain
written, a formula's extrema are looked for from `-100` to `100`, each times its `xScale`; those of a
function through points are found wherever they are.

They are shown with the function's display settings (INHERITANCE-1.8), and a point or a list made from
one keeps them. It has the usual style, not the function's: a property's value has none
(PROPERTIES-1.1).

```yaml case
name: the extrema of a formula and of a function through points
doenetML: |
    <setup>
      <function name="f">x^3-3x</function>
      <function name="g" through="(0,0) (1,1) (2,0)"/>
    </setup>
    <p name="p">$f.numMinima $f.minima|$f.numMaxima $f.maxima|$g.numMaxima $g.maxima</p>
expect:
    showsOf:
        - { name: p, shows: "1 ( 1, -2 )|1 ( -1, 2 )|1 ( 1, 1 )" }
    references:
        - { ref: "$f.minima[1]", value: "(1,-2)" }
```

```yaml case
name: extrema in order, their locations and their values
doenetML: |
    <setup><function name="f" minima="(-7,-5) (2,1)" maxima="(-4,4) (8,9)"/></setup>
    <p name="p">$f.numExtrema|$f.extrema|$f.extrema[3]|$f.maxima[1][2]</p>
    <p name="q">$f.minimumLocations|$f.maximumLocations|$f.extremumLocations|$f.minimumValues|$f.maximumValues|$f.extremumValues</p>
    <p name="r">$f.minimumLocations[2]|$f.maximumValues[2]|$f.extremumValues[1]</p>
expect:
    showsOf:
        - { name: p, shows: "4|( -7, -5 ), ( -4, 4 ), ( 2, 1 ), ( 8, 9 )|( 2, 1 )|4" }
        - { name: q, shows: "-7, 2|-4, 8|-7, -4, 2, 8|-5, 1|4, 9|-5, 4, 1, 9" }
        - { name: r, shows: "2|9|-5" }
```

```yaml case
name: a formula's extrema follow it, on an extend and an extend of that too
doenetML: |
    <mathInput name="a" prefill="1"/><mathInput name="b" prefill="0"/>
    <setup><function name="f">$a x^4 + $b x^3 - 2x^2 + 1</function><function name="g" extend="$f"/><function name="h" extend="$g"/></setup>
    <p name="p">$f.maxima|$f.minima</p><p name="q">$h.maxima|$h.minima</p>
expect: { showsOf: [{ name: p, shows: "( 0, 1 )|( -1, 0 ), ( 1, 0 )" }, { name: q, shows: "( 0, 1 )|( -1, 0 ), ( 1, 0 )" }] }
steps:
    - { do: typeMath, name: b, value: "2", expect: { showsOf: [{ name: p, shows: "( 0, 1 )|( -2, -7 ), ( 0.5, 0.813 )" }, { name: q, shows: "( 0, 1 )|( -2, -7 ), ( 0.5, 0.813 )" }] } }
    - { do: typeMath, name: a, value: "-1", expect: { showsOf: [{ name: p, shows: "( 0, 1 )|" }, { name: q, shows: "( 0, 1 )|" }] } }
```

```yaml case
name: a sine's extrema within its domain, as its period and its domain change
doenetML: |
    <mathInput name="t"/><mathInput name="a" prefill="-10"/><mathInput name="b" prefill="10"/>
    <setup><function name="f" domain="($a,$b)">sin(2pi x/$t)</function></setup>
    <p name="p">$f.maxima|$f.minima</p>
expect: { showsOf: [{ name: p, shows: "|" }], diagnostics: [{ level: info, marks: 'domain="($a,$b)"' }] }
steps:
    - { do: typeMath, name: t, value: "10", expect: { showsOf: [{ name: p, shows: "( -7.5, 1 ), ( 2.5, 1 )|( -2.5, -1 ), ( 7.5, -1 )" }] } }
    - { do: typeMath, name: a, value: "-1", expect: { showsOf: [{ name: p, shows: "( 2.5, 1 )|( 7.5, -1 )" }] } }
    - { do: typeMath, name: b, value: "9", expect: { showsOf: [{ name: p, shows: "( 2.5, 1 )|( 7.5, -1 )" }] } }
    - { do: typeMath, name: t, value: "5", expect: { showsOf: [{ name: p, shows: "( 1.25, 1 ), ( 6.25, 1 )|( 3.75, -1 ), ( 8.75, -1 )" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "domain=\"($a,$b)\""'
```

```yaml case
name: formulas with nearly flat, exponential, rational and radical parts, and none at a pole
doenetML: |
    <graph><point name="A">(0,1)</point><point name="B">(3,1)</point></graph>
    <setup>
      <function name="g" displaySmallAsZero="0.01">$A.y exp(-(x-$A.x)^2)+$B.y exp(-(x-$B.x)^2)</function>
      <function name="h">1/(1+exp(-10x))</function>
      <function name="r">(x+8)(x-8)/((x-2)(x+4)(x-5)^2)</function><function name="s">(x+8)(x-8)/((x-2)(x+4)(x-5.1)^2)</function><function name="t">-(x+8)(x-8)/((x-2)(x+4)(x-5.1)^2)</function>
      <function name="u">(x-5)^2/(x-5.1)^2</function><function name="v">-(x-5)^2/(x-5.1)^2</function>
      <function name="l">log(x^2-1)*sqrt((x-5)^2-1)</function><function name="m">2-(x-1.0131)^10</function><function name="n">3+(x+pi)^20</function><function name="o" domain="(1,5)">-8+3/(1+exp(-100sin(3x)))</function>
    </setup>
    <p name="p">$g.maxima|$g.minima|$h.numExtrema</p>
    <p name="q">$r.maxima|$r.minima|$s.maxima|$s.minima|$t.maxima|$t.minima</p>
    <p name="w">$u.maxima|$u.minima|$v.maxima|$v.minima</p>
    <p name="z">$l.maxima|$l.minima|$m.maxima|$m.minima|$n.maxima|$n.minima|$o.maxima|$o.minima</p>
expect:
    showsOf:
        - { name: p, shows: "( 0, 1 ), ( 3, 1 )|( 1.5, 0.211 )|0" }
        - { name: q, shows: "( -11.67, 0.00248 ), ( 3.18, -1.92 ), ( 9.77, 0.0129 )|( -2.29, 0.151 )|( -11.68, 0.00245 ), ( 3.23, -1.72 ), ( 9.73, 0.0135 )|( -2.28, 0.147 )|( -2.28, -0.147 )|( -11.68, -0.00245 ), ( 3.23, 1.72 ), ( 9.73, -0.0135 )" }
        - { name: w, shows: "|( 5, 0 )|( 5, 0 )|" }
        - { name: z, shows: "( 2.61, 3.82 )||( 1.01, 2 )|||( -3.14, 3 )|( 2.62, -5 ), ( 4.71, -5 )|( 1.57, -8 ), ( 3.67, -8 )" }
steps:
    - { do: drag, name: B, to: [3, -1], expect: { showsOf: [{ name: p, shows: "( 0, 1 )|( 3, -1 )|0" }] } }
    - { do: drag, name: A, to: [0, -1], expect: { showsOf: [{ name: p, shows: "( 1.5, -0.211 )|( 0, -1 ), ( 3, -1 )|0" }] } }
```

```yaml case
name: a stretch where it is constant is no extremum
doenetML: |
    <setup><function name="f" through="(-8,7) (-7,2) (-6,2) (-4,3) (-2,5) (8,5) (10,4)"/><function name="g" through="(-8,2) (-2,5) (2,5) (6,1)" throughSlopes="0 0 0 0"/><function name="h">3</function></setup>
    <p name="p">$$f(-6.5) $$f(3) $$g(0)|$f.numMinima $f.numMaxima|$g.numMinima $g.numMaxima|$h.numExtrema</p>
expect: { showsOf: [{ name: p, shows: "2 5 5|0 0|0 0|0" }] }
```

```yaml case
name: at an end the domain includes or leaves out, or stops just short of
doenetML: |
    <setup>
      <function name="a" domain="(-pi,2pi)" displaySmallAsZero="0.001">cos(x)</function><function name="b" domain="[-pi,2pi]" displaySmallAsZero="0.001">cos(x)+1</function><function name="c" domain="(-pi,2pi]" displaySmallAsZero="0.001">cos(x)</function>
      <function name="d" domain="[1,3]">x^2</function><function name="e" domain="[0,3]" minima="(0,1)" maxima="(3,4)"/><function name="f" domain="(0,3)" minima="(0,1)" maxima="(3,4)"/>
      <function name="g" domain="[-pi+10^(-6),2pi-10^(-6)]">cos(x)</function><function name="h" domain="[10^(-6),3-10^(-6)]" minima="(0,1)" maxima="(3,4)"/>
    </setup>
    <p name="p">$a.maxima|$a.minima|$b.maxima|$b.minima|$c.maxima|$c.minima</p>
    <p name="q">$d.numExtrema|$e.maxima|$e.minima|$f.numExtrema|$g.numExtrema|$h.numExtrema</p>
expect:
    showsOf:
        - { name: p, shows: "( 0, 1 )|( 3.14, -1 )|( 0, 2 ), ( 6.28, 2 )|( -3.14, 0 ), ( 3.14, 0 )|( 0, 1 ), ( 6.28, 1 )|( 3.14, -1 )" }
        - { name: q, shows: "0|( 3, 4 )|( 0, 1 )|0|2|0" }
```

```yaml case
principle: function.interpolated-points
name: of a function through points that are dragged, all of them, and those within a domain
doenetML: |
    <mathInput name="a" prefill="-4"/><mathInput name="b" prefill="7"/>
    <graph><point name="A">(0.7, 5.43)</point><point name="M">(-5,6)</point>
    <function name="f" through="$A (3,4)" maxima="(5,6)" minima="$M"/><function name="g" through="$A (3,4)" maxima="(5,6)" minima="(-5,6)" domain="[$a,$b)"/></graph>
    <p name="p">$f.maxima|$f.minima</p><p name="q">$g.maxima|$g.minima</p>
expect: { showsOf: [{ name: p, shows: "( -2.15, 7 ), ( 5, 6 )|( -5, 6 ), ( 3, 4 )" }, { name: q, shows: "( -2.15, 7 ), ( 5, 6 )|( 3, 4 )" }], diagnostics: [{ level: info, marks: 'domain="[$a,$b)"' }] }
steps:
    - { do: typeMath, name: a, value: "-2", expect: { showsOf: [{ name: q, shows: "( 5, 6 )|( 3, 4 )" }] } }
    - { do: typeMath, name: b, value: "4", expect: { showsOf: [{ name: q, shows: "|( 3, 4 )" }] } }
    - { do: drag, name: A, to: [3.6, 5.1], expect: { showsOf: [{ name: p, shows: "( -1, 7 ), ( 3.6, 5.1 ), ( 5, 6 )|( -5, 6 ), ( 3, 4 ), ( 4.3, 5 )" }, { name: q, shows: "( -1, 7 ), ( 3.6, 5.1 )|( 3, 4 )" }] } }
    - { do: drag, name: A, to: [-9, 0], expect: { showsOf: [{ name: p, shows: "( -7, 7 ), ( -1, 7 ), ( 5, 6 )|( -5, 6 ), ( 3, 4 )" }] } }
    - { do: drag, name: M, to: [8, 6], expect: { showsOf: [{ name: p, shows: "( 5, 6 ), ( 7, 7 )|( 6, 5 ), ( 8, 6 )" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "domain=\"[$a,$b)\""'
```

```yaml case
principle: function.interpolated-shape
name: the turn past the end of a domain, from the first two points, doesn't hide the ones within it
doenetML: |
    <graph><point name="A">(0,0)</point><point name="B">(2,-1.8)</point><point name="C">(5,-4)</point>
    <function name="f" through="$A $B $C (7,0) (8,1)" domain="(0,10)"/></graph>
    <setup><function name="g" through="(0,-0.35) (1,-0.866) (1.8,-1.36) (5,-4) (7,0)" domain="(0,10)"/><function name="h" through="(0,0.35) (1,0.866) (1.8,1.36) (5,4) (7,0)" domain="(0,10)"/></setup>
    <p name="p">$f.maxima|$f.minima</p><p name="q">$g.maxima|$g.minima|$h.maxima|$h.minima</p>
expect: { showsOf: [{ name: p, shows: "|( 5, -4 )" }, { name: q, shows: "|( 5, -4 )|( 5, 4 )|" }] }
steps:
    - { do: drag, name: B, to: [2, 1.8], expect: { showsOf: [{ name: p, shows: "( 2, 1.8 )|( 5, -4 )" }] } }
    - { do: drag, name: C, to: [5, 4], expect: { showsOf: [{ name: p, shows: "( 5, 4 )|( 7, 0 )" }] } }
```

```yaml case
name: of a function whose formula evaluates one through points
doenetML: |
    <setup><function name="f" maxima="(3,4)"/><function name="g">$$f(x)-x^4</function><function name="h">$$f(x)+(x-3)^2</function></setup>
    <p name="p">$$g(1) $$g(2)|$g.numMinima|$g.maxima|$$h(5)|$h.numExtrema</p>
expect: { showsOf: [{ name: p, shows: "-1 -13|0|( 1, -1 )|4|0" }] }
```

```yaml case
name: with no domain, a formula's extrema are looked for from -100 to 100, times its xScale
doenetML: |
    <setup><function name="f">cos(pi x/40)</function><function name="g" xScale="0.5">cos(pi x/40)</function></setup>
    <p name="p">$f.maxima|$g.maxima</p>
expect: { showsOf: [{ name: p, shows: "( -80, 1 ), ( 0, 1 ), ( 80, 1 )|( 0, 1 )" }] }
```

```yaml case
principle: function.interpolated
name: of a function through points far from 0, with no domain
doenetML: |
    <setup><function name="f" minima="(-7,7)" maxima="(120,9)"/><function name="g" minima="(500,1)" maxima="(-300,7)"/></setup>
    <p name="p">$f.minima|$f.maxima|$g.minima|$g.maxima</p>
expect: { showsOf: [{ name: p, shows: "( -7, 7 )|( 120, 9 )|( 500, 1 )|( -300, 7 )" }] }
expectedFailures:
    cells:
        ref: "#5227"
        reason: "missed"
        fails:
            - "after the load: p shows"
```

```yaml case
principle: PROPERTIES-1.1
name: they keep the function's display settings, not its style
doenetML: |
    <graph><function name="f" styleNumber="2" domain="[-pi,2pi]" displayDecimals="5" displaySmallAsZero="10^(-6)">cos(x)+1</function><point name="A" extend="$f.maxima[2]"/><point name="B" extend="$f.globalMaximum"/></graph>
    <p name="p">$f.extrema</p><p name="q"><list extend="$f.extrema"/></p><p name="r"><list copy="$f.extrema"/></p>
expect:
    showsOf:
        - { name: p, shows: "( -3.14159, 0 ), ( 0, 2 ), ( 3.14159, 0 ), ( 6.28319, 2 )" }
        - { name: q, shows: "( -3.14159, 0 ), ( 0, 2 ), ( 3.14159, 0 ), ( 6.28319, 2 )" }
        - { name: r, shows: "( -3.14159, 0 ), ( 0, 2 ), ( 3.14159, 0 ), ( 6.28319, 2 )" }
    renders:
        A: { style: { markerColor: "#1f5dff" } }
        B: { style: { markerColor: "#1f5dff" } }
        f: { style: { lineColor: "#D4042D" } }
expectedFailures:
    js:
        ref: "#5202"
        reason: "the point takes the function's style"
        fails:
            - "after the load: renders A: style.markerColor"
            - "after the load: renders B: style.markerColor"
    cells:
        ref: "#4658"
        reason: "a list made from the extrema loses the function's display settings"
        fails:
            - "after the load: q shows"
            - "after the load: r shows"
```

```yaml case
principle: DIAGNOSTICS-2.9
name: an entry picked by an index from an input follows it, with an info at load that stays
doenetML: |
    <mathInput name="n" prefill="2"/>
    <setup><function name="f" minima="(-7,-5) (2,1)" maxima="(-4,4) (8,9)"/></setup>
    <p name="p">$f.minima[$n]|$f.extrema[1][$n]</p>
expect:
    showsOf: [{ name: p, shows: "( 2, 1 )|-5" }]
    diagnostics:
        - { level: info, marks: "$f.minima[$n]" }
        - { level: info, marks: "$f.extrema[1][$n]" }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect:
          showsOf: [{ name: p, shows: "( -7, -5 )|-7" }]
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info while the index names an entry"
        fails:
            - 'after the load: no info at "$f.minima[$n]"'
            - 'after the load: no info at "$f.extrema[1][$n]"'
            - 'after step 1 (typeMath): no info at "$f.minima[$n]"'
            - 'after step 1 (typeMath): no info at "$f.extrema[1][$n]"'
```

```yaml case
name: a function made from a function, and a piece of a piecewise function, seek extrema as far as the inner function's xScale says
doenetML: |
    <setup><function name="f"><function xScale="10">(x-500)^2</function></function><function name="g"><function xScale="10">-(x-500)^2</function></function><piecewiseFunction name="pw"><function domain="(-infinity,0)">x^2+1</function><function domain="[0,infinity)" xScale="10">(x-500)^2</function></piecewiseFunction><piecewiseFunction name="pw2"><function domain="(-infinity,0)">-x^2-1</function><function domain="[0,infinity)" xScale="10">-(x-500)^2</function></piecewiseFunction></setup>
    <p name="p">$f.minima, $g.maxima, $pw.minima, $pw2.maxima</p>
expect: { showsOf: [{ name: p, shows: "(500, 0), (500, 0), (500, 0), (500, 0)" }] }
expectedFailures:
    cells:
        ref: "#5349"
        reason: "no extrema: the inner function's `xScale` is lost"
        fails:
            - 'after the load: p shows'
```

### function.global-extrema: `globalMinimum` and `globalMaximum` are where it is least and greatest on its domain

**Statement.** On a domain with two ends, `$f.globalMaximum` is the point `(x, y)` where the
function's value is greatest, and `$f.globalMinimum` where it is least, an end the domain includes
among the points. Where several places share that value, as the maxima of a `cos(x)` or every place
of a constant do, it is at one of them, whichever a core finds, and a case checks only the value.
When there is none, it is a blank (VALUES-2.3), whatever the reason: the value
nears a bound only at an end the domain leaves out, or as `x` grows, or it has no bound, as `x^2`
has no greatest value. All four are a blank for a function with no value on its domain, and for a
function of two or more variables, for which they aren't worked out.
`$f.globalSupremum` and `$f.globalInfimum` are the bounds themselves: the greatest and least values
where there are such, and otherwise that end and the value neared there.
`$f.globalMaximum[1]` is its `x` and `$f.globalMaximum[2]` its `y`. A function through points,
defined for every number, may go on without a bound: its bound is then `(∞, ∞)` or the like, the
direction and the infinity. So may a formula, on a domain with no end on one side or on both: a
bound it doesn't have is infinite, as `x^3`'s `$f.globalSupremum`, `(∞, ∞)`, and one it only nears
as `x` grows is that direction and the value neared, as the infimum `(∞, 0)` of `1/x` on
`(0,infinity)`. A bound it does have is given as on a domain with two ends. At a pole there is no
greatest or least value: `1/x` has no `$f.globalMaximum` and no `$f.globalMinimum`, and its bounds
are infinite.

`$f.globalMinimumLocation` and `$f.globalMinimumValue` are the `x` and the `y` of
`$f.globalMinimum`, numbers, and a blank when there is none; so are `globalMaximumLocation` and
`globalMaximumValue`, `globalInfimumLocation` and `globalInfimumValue`, and `globalSupremumLocation`
and `globalSupremumValue` of the others.

```yaml case
principle: VALUES-2.3
name: of a formula, with each end included or left out
doenetML: |
    <setup>
      <function name="a" domain="(0,2]">x^4-8x^2+8</function><function name="b" domain="[0,2)">x^4-8x^2+8</function><function name="c" domain="[-pi/2,pi/2]">sin(x)</function><function name="d" domain="(-pi/2,pi/2)">sin(x)</function><function name="e" domain="(-pi/2,3pi/2]">sin(x)</function>
      <mathInput name="t"/><function name="g" domain="(-10,10)">sin(2pi x/$t)</function>
    </setup>
    <p name="p">$a.globalMinimum|$a.globalInfimum|$a.globalSupremum|$b.globalInfimum|$b.globalMaximum|$b.globalSupremum</p>
    <p name="q">$c.globalMinimum|$c.globalMaximum|$d.globalInfimum|$d.globalSupremum|$e.globalMinimum|$e.globalMaximum</p>
    <p name="r">$a.globalMinimum[1] $a.globalMinimum[2]|$c.globalMaximum[1] $c.globalMaximum[2]</p>
    <p name="s">$a.globalMaximum|$b.globalMinimum|$d.globalMinimum|$d.globalMaximum</p>
    <p name="u">$g.globalMinimum|$g.globalMaximum|$g.globalInfimum|$g.globalSupremum</p>
expect:
    showsOf:
        - { name: p, shows: "( 2, -8 )|( 2, -8 )|( 0, 8 )|( 2, -8 )|( 0, 8 )|( 0, 8 )" }
        - { name: q, shows: "( -1.57, -1 )|( 1.57, 1 )|( -1.57, -1 )|( 1.57, 1 )|( 4.71, -1 )|( 1.57, 1 )" }
        - { name: r, shows: "2 -8|1.57 1" }
        - { name: s, shows: "＿|＿|＿|＿" }
        - { name: u, shows: "＿|＿|＿|＿" }
expectedFailures:
    js:
        ref: "#5198"
        reason: "nothing is shown, not a blank"
        fails:
            - "after the load: s shows"
            - "after the load: u shows"
```

```yaml case
name: where several places share the greatest value, it is given, at one of them
doenetML: |
    <setup><function name="f" domain="[0,20]">cos(x)</function><function name="k">3</function></setup>
    <p name="p">$f.globalMaximumValue $f.globalMinimumValue|$k.globalMaximumValue $k.globalMinimumValue</p>
expect: { showsOf: [{ name: p, shows: "1 -1|3 3" }] }
```

```yaml case
principle: VALUES-2.3
name: of a function of two variables, a blank
doenetML: |
    <setup><function name="f" variables="x y">x^2+y^2</function><function name="e" variables="x y" domain="[0,1] [0,1]">x+y</function></setup>
    <p name="p">$f.globalMinimum|$f.globalMaximum|$e.globalMinimum|$e.globalSupremum|$e.globalInfimumValue</p>
expect: { showsOf: [{ name: p, shows: "＿|＿|＿|＿|＿" }] }
expectedFailures:
    js:
        ref: "#5999"
        reason: "nothing is shown, not a blank"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: of a formula whose domain has no end, at one of its extrema
doenetML: |
    <setup><function name="a">3-(x-1)^2</function><function name="b" domain="(-2,infinity)">x^4-8x^2+8</function><function name="c" domain="(-infinity,2)">x^4-8x^2+8</function></setup>
    <p name="p">$a.globalMaximum|$a.globalSupremum|$b.globalMinimum|$b.globalInfimum|$c.globalMinimum|$c.globalInfimum</p>
expect: { showsOf: [{ name: p, shows: "( 1, 3 )|( 1, 3 )|( 2, -8 )|( 2, -8 )|( -2, -8 )|( -2, -8 )" }] }
```

```yaml case
name: of a line through two points, for every number and on domains, and of a parabola
doenetML: |
    <setup><function name="a" through="(-8,7) (8,-1)"/><function name="b" extend="$a" domain="(-10,-9)"/><function name="c" extend="$a" domain="[-7,3]"/><function name="d" extend="$a" domain="(9,10]"/><function name="e" through="(-8,-5) (8,3)"/><function name="f" minima="(3,4)"/></setup>
    <p name="p">$a.globalInfimum|$a.globalSupremum|$e.globalInfimum|$e.globalSupremum</p>
    <p name="r">$f.globalMinimum|$f.globalInfimum|<boolean>$f.globalSupremum[2] = infinity</boolean></p>
    <p name="q">$b.globalInfimum|$b.globalSupremum|$c.globalMinimum|$c.globalInfimum|$c.globalMaximum|$c.globalSupremum|$d.globalMinimum|$d.globalSupremum</p>
expect:
    showsOf:
        - { name: p, shows: "( \\infty, -\\infty )|( -\\infty, \\infty )|( -\\infty, -\\infty )|( \\infty, \\infty )" }
        - { name: r, shows: "( 3, 4 )|( 3, 4 )|true" }
        - { name: q, shows: "( -9, 7.5 )|( -10, 8 )|( 3, 1.5 )|( 3, 1.5 )|( -7, 6.5 )|( -7, 6.5 )|( 10, -2 )|( 9, -1.5 )" }
```

```yaml case
principle: VALUES-1.1
name: of a function through points, as a point and the ends of its domain move
doenetML: |
    <mathInput name="a" prefill="-4"/><mathInput name="b" prefill="7"/>
    <graph><point name="A">(0.7, 5.43)</point><function name="f" through="$A (3,4)" maxima="(5,6)" minima="(-5,6)" domain="[$a,$b)"/><function name="g" through="$A (3,4)" maxima="(5,6)" minima="(-5,6)" domain="($a,$b]"/></graph>
    <p name="p">$f.globalMaximum|$f.globalInfimum</p><p name="q">$g.globalSupremum|$g.globalMinimum</p>
expect: { showsOf: [{ name: p, shows: "( -2.15, 7 )|( 7, 2 )" }, { name: q, shows: "( -2.15, 7 )|( 7, 2 )" }], diagnostics: [{ level: info, marks: 'domain="[$a,$b)"' }, { level: info, marks: 'domain="($a,$b]"' }] }
steps:
    - { do: typeMath, name: a, value: "-2", expect: { showsOf: [{ name: p, shows: "( -2, 6.99 )|( 7, 2 )" }, { name: q, shows: "( -2, 6.99 )|( 7, 2 )" }] } }
    - { do: typeMath, name: b, value: "4", expect: { showsOf: [{ name: p, shows: "( -2, 6.99 )|( 3, 4 )" }, { name: q, shows: "( -2, 6.99 )|( 3, 4 )" }] } }
    - { do: drag, name: A, to: [2, 2], expect: { showsOf: [{ name: p, shows: "( -1.5, 7 )|( 2, 2 )" }, { name: q, shows: "( -1.5, 7 )|( 2, 2 )" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "domain=\"[$a,$b)\""'
            - 'no info at "domain=\"($a,$b]\""'
```

```yaml case
name: a formula with no bound has an infinite one, and nears one as x grows
doenetML: |
    <setup><function name="a">x^3</function><function name="b">x^2</function><function name="c">x^2/(1+x^2)</function><function name="d" domain="(0,infinity)">1/x</function><function name="g" domain="(-2,infinity)">x^4-8x^2+8</function></setup>
    <p name="pa">$a.globalMinimum[2] $a.globalMaximum[2]|$a.globalInfimum|$a.globalSupremum</p><p name="pb">$b.globalMinimum|$b.globalMaximum[2]|$b.globalInfimum|$b.globalSupremum[2]</p>
    <p name="pc">$c.globalMinimum|$c.globalMaximum[2]|$c.globalInfimum|$c.globalSupremum[2]</p><p name="pd">$d.globalMinimum[2] $d.globalMaximum[2]|$d.globalInfimum|$d.globalSupremum</p><p name="pg">$g.globalMinimum|$g.globalSupremum</p>
expect:
    showsOf:
        - { name: pa, shows: '＿ ＿|(-\infty, -\infty)|(\infty, \infty)' }
        - { name: pb, shows: '(0, 0)|＿|(0, 0)|\infty' }
        - { name: pc, shows: "(0, 0)|＿|(0, 0)|1" }
        - { name: pd, shows: '＿ ＿|(\infty, 0)|(0, \infty)' }
        - { name: pg, shows: '(2, -8)|(\infty, \infty)' }
expectedFailures:
    js:
        ref: "#5269"
        reason: "numbers from a search over a range"
        fails:
            - "after the load: pa shows"
            - "after the load: pb shows"
            - "after the load: pd shows"
            - "after the load: pg shows"
```

```yaml case
name: at a pole there is no greatest or least value, and the bound is infinite
doenetML: |
    <setup><function name="a">1/x</function><function name="b">1/x^2</function><function name="c" domain="[-1,2]">1/x</function></setup>
    <p name="p">$a.globalMinimum[2] $a.globalMaximum[2]|$a.globalInfimum[2] $a.globalSupremum[2]</p><p name="q">$b.globalMinimum[2] $b.globalMaximum[2]|$b.globalInfimum[2] $b.globalSupremum[2]</p><p name="r">$c.globalMinimum[2] $c.globalMaximum[2]|$c.globalInfimum[2] $c.globalSupremum[2]</p>
expect:
    showsOf:
        - { name: p, shows: '＿ ＿|-\infty \infty' }
        - { name: q, shows: '＿ ＿|0 \infty' }
        - { name: r, shows: '＿ ＿|-\infty \infty' }
expectedFailures:
    js:
        ref: "#5269"
        reason: "large numbers near the pole"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after the load: r shows"
```

```yaml case
name: the location and the value of each, and a blank for one there isn't
doenetML: |
    <setup><function name="f" domain="[0,4]">3-(x-1)^2</function><function name="g" domain="[0,2)">x^2</function></setup>
    <p name="p">$f.globalMinimumLocation $f.globalMinimumValue|$f.globalMaximumLocation $f.globalMaximumValue|$f.globalInfimumLocation $f.globalInfimumValue|$f.globalSupremumLocation $f.globalSupremumValue</p>
    <p name="q">$g.globalMaximumLocation $g.globalMaximumValue|$g.globalSupremumLocation $g.globalSupremumValue</p>
    <p name="r"><boolean>$g.globalMaximumLocation = $g.globalMaximumValue</boolean> <sum>$g.globalMaximumValue 5</sum></p>
expect:
    showsOf: [{ name: p, shows: "4 -6|1 3|4 -6|1 3" }, { name: q, shows: "＿ ＿|2 4" }, { name: r, shows: "false ＿" }]
    references: [{ ref: $f.globalMinimumLocation, value: 4 }, { ref: $f.globalMinimumValue, value: -6 }]
```

```yaml case
name: a minimum gives way to a maximum, and comes back, as an input changes the function
principle: [VALUES-1.1, VALUES-2.3]
doenetML: <mathInput name="mi" prefill="1"/><function name="f">$mi x^2</function><p name="p">[$f.globalMinimum] [$f.globalMaximum]</p>
expect: { showsOf: [{ name: p, shows: "[( 0, 0 )] [＿]" }] }
steps:
    - { do: typeMath, name: mi, value: "-1", expect: { showsOf: [{ name: p, shows: "[＿] [( 0, 0 )]" }] } }
    - { do: typeMath, name: mi, value: "2", expect: { showsOf: [{ name: p, shows: "[( 0, 0 )] [＿]" }] } }
expectedFailures:
    js:
        ref: "#5198"
        reason: "nothing is shown, not a blank"
        fails:
            - "after the load: p shows"
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
```

```yaml case
name: a location and a value become a blank, or stop being one, as a formula changes
doenetML: |
    <mathInput name="a" prefill="1"/><setup><function name="f">$a x^2</function></setup>
    <p name="p">$f.globalMinimumLocation $f.globalMinimumValue|$f.globalMaximumLocation $f.globalMaximumValue</p>
expect: { showsOf: [{ name: p, shows: "0 0|＿ ＿" }] }
steps:
    - { do: typeMath, name: a, value: "-1", expect: { showsOf: [{ name: p, shows: "＿ ＿|0 0" }] } }
    - { do: typeMath, name: a, value: "2", expect: { showsOf: [{ name: p, shows: "0 0|＿ ＿" }] } }
```

```yaml case
name: the greatest and least values of formulas very flat where they have them
doenetML: |
    <setup><function name="a">2-(x-1.0131)^100</function><function name="b">3+(x+pi)^200</function><function name="c" domain="(1,5)">-8+3/(1+exp(-1000sin(3x)))</function></setup>
    <p name="p">$a.globalMaximum[2]|$b.globalMinimum[2]|$c.globalMaximum[2] $c.globalMinimum[2]</p>
expect: { showsOf: [{ name: p, shows: "2|3|-5 -8" }] }
```

## Open items

- **`inf` written as an end of a domain**: not stated (open: needs a decision); the cases write
  `infinity`, `∞` or `oo`.

- **Dragging a function's curve**: not stated.
- **The kind of an extremum of `extrema` with nothing before it**, beyond what the cases check: not
  stated. Both cores may make it the kind that doesn't fit, with a turn added:
  `extrema="(0,0)" through="(3,5)"` has a maximum at `(0,0)`, and `extrema="(0,0)" minima="(3,-5)"` a
  minimum. With its height left out before a point of `through`
  (`extrema="(2,)" through="(5,3)"`) the JavaScript core doesn't load the document (#5229), and the
  cells core makes it a maximum.
- **An `xScale` or a `yScale` that isn't positive**: not stated. The JavaScript core computes with it
  (`xScale="0"` gives `NaN`), the cells core as with `1`, neither with a diagnostic.
- **Extrema that are hard to find by computing the function at many numbers**: which are given is not
  stated. Both cores give one of the two minima of `(x-0.5)^2(x-0.51)^2`, and neither gives the
  minimum at -7 of `$$f(x)`, `f` having `minima="(-7,7)" maxima="(120,9)"` (of `f` itself the
  cells core misses it too, #5227). Of `x^(2/3)`, with its
  minimum at a corner, the JavaScript core gives none. A global minimum at a corner, or where the
  formula stops having a value, is only near it: of `sqrt(x)` on `[-1,4]` it is about
  `(0.0000005, 0.0007)`.
- **The extrema of a function through points whose domain has an end on one side only**: not stated. Of
  `minima="(500,1)" maxima="(505,9)" domain="(0,infinity)"` the JavaScript core gives neither, the
  cells core both.
- **Which point a global extremum or a bound is when several share the value**, or when the value is
  reached at one and only neared at another, or is infinite in both directions (`x^2`) or on both
  sides of a pole: not stated.
