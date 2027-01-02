# `<evaluate>`

What an `<evaluate>` makes: the function its `function` names, at the values its `input` gives.
This is a tag spec ([README](README.md)): each statement has an id from what it says, and under it
the cases that check it, run on the JavaScript core and the cells core.

An `<evaluate>` is the tag for what `$$f(…)` writes (function.evaluate): `<evaluate function="$f"
input="2 3"/>` and `$$f(2, 3)` are the same value, and the cases check both side by side. What the
function is (its formula, its variables, its domain) is the [`<function>`](function.md) spec's; how
a list, a tuple or a group is given to a function is LISTS-1.7; a blank among the inputs is
VALUES-2.3.

Not stated yet: what a numerical evaluation gives at a pole or at an infinity (`1/x` at 0, `sin(x)`
at `Infinity`), and `symbolic`
written as a reference (the cells core refuses it, `doenet-e0090`; the JavaScript core switches how
its evaluations are computed as the reference changes).

## The value

### evaluate.value: the function at the inputs, the value `$$f(…)` gives

**Statement.** An `<evaluate>` is the function `function` names, or the one whose formula is written there (`function="2x"`), at
the values `input` gives, one per variable, written with spaces between them (`input="2 3"`): the value `$$f(2, 3)` gives
(function.evaluate). A list in `input`, or as the one argument of `$$f(…)`, gives its items, one
input each, and a tuple is one input (LISTS-1.7). An evaluation given more or fewer inputs than the
function has variables is a blank (LISTS-1.7): that is an error at `input`, written there or given
by a reference, and at the reference for `$$f(…)`. It is an error also where what is in an argument
can change, since that changes no count; where a value that can change decides how many inputs there
are, as for a list input, it is an info at load (LISTS-1.7). Outside the function's domain it is a
blank, and at a symbol it is the formula (function.domain). An input, a variable or a formula
written as a reference is computed again when it changes (VALUES-1.1), and a reload shows what was
shown before (SAVING-2.1); an input that is a blank is held as a part of a symbolic evaluation
(VALUES-2.3). An extend of an evaluate, and a reference to it, are the same value (REFERENCES-1.2).

```yaml case
name: a formula written as the function is the function with that formula
principle: ATTRIBUTES-1.1
doenetML: |
    <number name="a">5</number><p name="p"><evaluate function="2x" input="3"/>|<evaluate function="$a x^2" input="2"/>|<evaluate function="x/3" input="y"/></p>
expect: { showsOf: [{ name: p, shows: "6|20|\\frac{y}{3}" }] }
expectedFailures:
    cells:
        ref: "#6018"
        reason: "a formula is refused"
        fails:
            - 'after the load: p shows'
            - 'after the load: unexpected error cells-bad-attribute-value at "function=\"2x\""'
            - 'after the load: unexpected error cells-unsupported at "<evaluate function=\"$a x^2\" input=\"2\"/>"'
            - 'after the load: unexpected error cells-bad-attribute-value at "function=\"x/3\""'
```

```yaml case
name: at a number, at a symbol and at two inputs, as $$f gives, and an extend and a reference are the same value
doenetML: |
    <setup><function name="f">x^2+1</function><function name="g" variables="x y">x^2/y^3</function></setup>
    <p name="p"><evaluate function="$f" input="2"/>|<evaluate function="$f" input="z"/>|<evaluate function="$g" input="2 3"/>|$$g(2,3)|<evaluate name="e" function="$f" input="3"/>|<evaluate extend="$e"/>|$e</p>
expect: { showsOf: [{ name: p, shows: "5|z^{2} + 1|\\frac{4}{27}|\\frac{4}{27}|10|10|10" }] }
```

```yaml case
principle: VALUES-1.1
name: a formula reading a number is evaluated with its value
doenetML: |
    <number name="a">2</number><setup><function name="f">$a x^2</function></setup>
    <p name="p"><evaluate function="$f" input="3"/>|$$f(3)</p>
expect: { showsOf: [{ name: p, shows: "18|18" }] }
```

```yaml case
name: an input and a variable from math inputs follow what is typed, and a reload keeps them
doenetML: |
    <mathInput name="mi" prefill="0"/><mathInput name="v" prefill="x"/>
    <setup><function name="f" variables="$v" simplify="none">sin(x)</function></setup>
    <p name="p"><evaluate function="$f" input="$mi"/>|$$f($mi)</p>
expect: { showsOf: [{ name: p, shows: "\\sin(0)|\\sin(0)" }], diagnostics: [{ level: info, marks: 'variables="$v"' }] }
steps:
    - { do: typeMath, name: mi, value: "\\pi", expect: { showsOf: [{ name: p, shows: "\\sin(\\pi)|\\sin(\\pi)" }] } }
    - { do: typeMath, name: v, value: "y", expect: { showsOf: [{ name: p, shows: "\\sin(x)|\\sin(x)" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "\\sin(x)|\\sin(x)" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "variables=\"$v\""'
```

```yaml case
name: an answer's submitted response as the input is a blank held in the formula until it is submitted
doenetML: |
    <setup><function variables="u" name="f" simplify="false">1+u</function></setup>
    <answer name="ans1"><mathInput name="mi"/><award><math>1</math></award></answer>
    <p name="p"><evaluate function="$f" input="$ans1.submittedResponse"/></p>
expect: { showsOf: [{ name: p, shows: "1 + ＿" }] }
steps:
    - { do: typeMath, name: mi, value: "4", expect: { showsOf: [{ name: p, shows: "1 + ＿" }] } }
    - { do: submit, name: ans1, expect: { showsOf: [{ name: p, shows: "1 + 4" }] } }
```

```yaml case
name: a list of two, two values written apart, and two arguments give both inputs, and follow a drag and what is typed
doenetML: |
    <setup><function name="f" variables="x y">x^2/y^3</function></setup>
    <graph name="gr"><point name="A" x="2" y="5"/><point name="B" x="3" y="6"/></graph>
    <setup><collect name="col" componentType="point" from="$gr"/><list type="math" name="l"><repeat for="$col" valueName="c">$c.x</repeat></list></setup>
    <mathInput name="a" prefill="2"/><mathInput name="b" prefill="3"/>
    <p name="p"><evaluate function="$f" input="$l"/>|$$f($l)|<evaluate function="$f" input="$a $b"/>|$$f($a, $b)|<evaluate function="$f" input="2 3"/>|$$f(2, 3)</p>
expect: { showsOf: [{ name: p, shows: "\\frac{4}{27}|\\frac{4}{27}|\\frac{4}{27}|\\frac{4}{27}|\\frac{4}{27}|\\frac{4}{27}" }] }
steps:
    - { do: drag, name: A, to: [-3, 7], expect: { showsOf: [{ name: p, shows: "\\frac{1}{3}|\\frac{1}{3}|\\frac{4}{27}|\\frac{4}{27}|\\frac{4}{27}|\\frac{4}{27}" }] } }
    - { do: drag, name: B, to: [5, -9], expect: { showsOf: [{ name: p, shows: "\\frac{9}{125}|\\frac{9}{125}|\\frac{4}{27}|\\frac{4}{27}|\\frac{4}{27}|\\frac{4}{27}" }] } }
    - { do: typeMath, name: a, value: "-3", expect: { showsOf: [{ name: p, shows: "\\frac{9}{125}|\\frac{9}{125}|\\frac{1}{3}|\\frac{1}{3}|\\frac{4}{27}|\\frac{4}{27}" }] } }
    - { do: typeMath, name: b, value: "5", expect: { showsOf: [{ name: p, shows: "\\frac{9}{125}|\\frac{9}{125}|\\frac{9}{125}|\\frac{9}{125}|\\frac{4}{27}|\\frac{4}{27}" }] } }
```

```yaml case
name: a tuple is one input, written or entered, so a function of two variables given one is a blank, and one of one variable is the tuple
doenetML: |
    <setup><function name="f" variables="x y">x^2/y^3</function><function name="g">x</function></setup>
    <mathInput name="t" prefill="(2,3)"/><mathInput name="a" prefill="2"/><mathInput name="b" prefill="3"/>
    <p name="q"><evaluate function="$f" input="$t"/>|$$f($t)|<evaluate function="$f" input="($a, $b)"/>|$$f(($a, $b))|<evaluate function="$f" input="(2, 3)"/>|$$f((2, 3))|$$g((2, 1))|<evaluate function="$g" input="(2, 1)"/></p>
expect:
    showsOf: [{ name: q, shows: "＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧|( 2, 1 )|( 2, 1 )" }]
    diagnostics:
        - { level: error, marks: 'input="$t"' }
        - { level: error, marks: "$$f($t)" }
        - { level: error, marks: 'input="($a, $b)"' }
        - { level: error, marks: "$$f(($a, $b))" }
        - { level: error, marks: 'input="(2, 3)"' }
        - { level: error, marks: "$$f((2, 3))" }
steps:
    - do: typeMath
      name: t
      value: "\\langle -3,5\\rangle"
      expect:
          showsOf: [{ name: q, shows: "＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧|( 2, 1 )|( 2, 1 )" }]
          diagnostics:
              - { level: error, marks: 'input="$t"' }
              - { level: error, marks: "$$f($t)" }
              - { level: error, marks: 'input="($a, $b)"' }
              - { level: error, marks: "$$f(($a, $b))" }
              - { level: error, marks: 'input="(2, 3)"' }
              - { level: error, marks: "$$f((2, 3))" }
expectedFailures:
    cells:
        ref: "#5981"
        reason: "a wrong number of arguments is a warning, with no error box"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "input=\"$t\""'
            - 'after the load: no error at "$$f($t)"'
            - 'after the load: no error at "$$f(($a, $b))"'
            - 'after the load: no error at "$$f((2, 3))"'
            - 'after the load: unexpected warning doenet-w0249 at "<evaluate function=\"$f\" input=\"$t\"/>"'
            - 'after the load: unexpected warning doenet-w0249 at "$$f($t)"'
            - 'after the load: unexpected warning doenet-w0249 at "$$f(($a, $b))"'
            - 'after the load: unexpected warning doenet-w0249 at "$$f((2, 3))"'
            - 'after step 1 (typeMath): q shows'
            - 'after step 1 (typeMath): no error at "input=\"$t\""'
            - 'after step 1 (typeMath): no error at "$$f($t)"'
            - 'after step 1 (typeMath): no error at "$$f(($a, $b))"'
            - 'after step 1 (typeMath): no error at "$$f((2, 3))"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0249 at "<evaluate function=\"$f\" input=\"$t\"/>"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0249 at "$$f($t)"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0249 at "$$f(($a, $b))"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0249 at "$$f((2, 3))"'
    js:
        ref: "#5234, #5423, #5981"
        reason: "a warning or an info at the tag, with no error box, and an info at the reference; a wrong number of arguments is a warning, with no error box"
        fails:
            - 'after the load: q shows'
            - 'after the load: no error at "input=\"$t\""'
            - 'after the load: no error at "$$f($t)"'
            - 'after the load: no error at "input=\"($a, $b)\""'
            - 'after the load: no error at "$$f(($a, $b))"'
            - 'after the load: no error at "input=\"(2, 3)\""'
            - 'after the load: no error at "$$f((2, 3))"'
            - 'after the load: unexpected info doenet-w0249 at "<evaluate function=\"$f\" input=\"$t\"/>"'
            - 'after the load: unexpected info doenet-w0249 at "$$f($t)"'
            - 'after the load: unexpected info doenet-w0249 at "<evaluate function=\"$f\" input=\"($a, $b)\"/>"'
            - 'after the load: unexpected info doenet-w0249 at "$$f(($a, $b))"'
            - 'after the load: unexpected warning doenet-w0249 at "<evaluate function=\"$f\" input=\"(2, 3)\"/>"'
            - 'after the load: unexpected warning doenet-w0249 at "$$f((2, 3))"'
            - 'after step 1 (typeMath): q shows'
            - 'after step 1 (typeMath): no error at "input=\"$t\""'
            - 'after step 1 (typeMath): no error at "$$f($t)"'
            - 'after step 1 (typeMath): no error at "input=\"($a, $b)\""'
            - 'after step 1 (typeMath): no error at "$$f(($a, $b))"'
            - 'after step 1 (typeMath): no error at "input=\"(2, 3)\""'
            - 'after step 1 (typeMath): no error at "$$f((2, 3))"'
            - 'after step 1 (typeMath): unexpected info doenet-w0249 at "<evaluate function=\"$f\" input=\"$t\"/>"'
            - 'after step 1 (typeMath): unexpected info doenet-w0249 at "$$f($t)"'
            - 'after step 1 (typeMath): unexpected info doenet-w0249 at "<evaluate function=\"$f\" input=\"($a, $b)\"/>"'
            - 'after step 1 (typeMath): unexpected info doenet-w0249 at "$$f(($a, $b))"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0249 at "<evaluate function=\"$f\" input=\"(2, 3)\"/>"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0249 at "$$f((2, 3))"'
```

```yaml case
name: with the counts written, of two, three and four variables, the value follows the formula, and a letter that isn't a variable stays
doenetML: |
    <mathInput name="fo" prefill="sin(x+y)"/>
    <setup><function name="f2" variables="x y" symbolic simplify>$fo</function><function name="f3" variables="x y z" symbolic simplify>$fo</function><function name="f4" variables="x y z w" symbolic simplify>$fo</function></setup>
    <p name="p"><evaluate name="r" function="$f2" input="0 0"/>|<m>$$f2(0, 0)</m>|<evaluate extend="$r"/>|<evaluate function="$f2" input="pi pi/2"/>|<evaluate function="$f3" input="pi pi/2 3"/>|<m>$$f3(pi, pi/2, 3)</m>|<evaluate function="$f4" input="pi pi/2 3 3"/>|<m>$$f4(pi, pi/2, 3, 3)</m></p>
expect: { showsOf: [{ name: p, shows: "0|0|0|-1|-1|-1|-1|-1" }] }
steps:
    - { do: typeMath, name: fo, value: "z\\sin(x+y)", expect: { showsOf: [{ name: p, shows: "0|0|0|-z|-3|-3|-3|-3" }] } }
    - do: typeMath
      name: fo
      value: "z\\sin(x+y/w)"
      expect:
          showsOf: [{ name: p, shows: "0|0|0|-z \\sin(\\frac{\\pi}{2 w})|-3 \\sin(\\frac{\\pi}{2 w})|-3 \\sin(\\frac{\\pi}{2 w})|-\\frac{3}{2}|-\\frac{3}{2}" }]
```

```yaml case
name: fewer or more inputs written than the variables written are a blank, with an error at input or at the reference
doenetML: |
    <setup><function name="f" variables="x y z">z sin(x+y)</function></setup>
    <p name="p"><evaluate function="$f" input="pi pi/2"/>|<m>$$f(pi, pi/2)</m>|<evaluate function="$f" input="pi pi/2 3 3"/>|<m>$$f(pi, pi/2, 3, 3)</m>|<evaluate function="$f" input="pi pi/2 3"/></p>
expect:
    showsOf: [{ name: p, shows: "＿⟦⟧|＿⟦⟧|＿⟦⟧|＿⟦⟧|-3" }]
    diagnostics:
        - { level: error, marks: 'input="pi pi/2"' }
        - { level: error, marks: "$$f(pi, pi/2)" }
        - { level: error, marks: 'input="pi pi/2 3 3"' }
        - { level: error, marks: "$$f(pi, pi/2, 3, 3)" }
expectedFailures:
    cells:
        ref: "#5981"
        reason: "a wrong number of arguments is a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "$$f(pi, pi/2)"'
            - 'after the load: no error at "$$f(pi, pi/2, 3, 3)"'
            - 'after the load: unexpected warning doenet-w0249 at "$$f(pi, pi/2)"'
            - 'after the load: unexpected warning doenet-w0249 at "$$f(pi, pi/2, 3, 3)"'
    js:
        ref: "#5234, #5981"
        reason: "a warning at the tag, with no error box; a wrong number of arguments is a warning, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "input=\"pi pi/2\""'
            - 'after the load: no error at "$$f(pi, pi/2)"'
            - 'after the load: no error at "input=\"pi pi/2 3 3\""'
            - 'after the load: no error at "$$f(pi, pi/2, 3, 3)"'
            - 'after the load: unexpected warning doenet-w0249 at "<evaluate function=\"$f\" input=\"pi pi/2\"/>"'
            - 'after the load: unexpected warning doenet-w0249 at "$$f(pi, pi/2)"'
            - 'after the load: unexpected warning doenet-w0249 at "<evaluate function=\"$f\" input=\"pi pi/2 3 3\"/>"'
            - 'after the load: unexpected warning doenet-w0249 at "$$f(pi, pi/2, 3, 3)"'
```

```yaml case
name: outside the domain a blank, at each kind of end, and at a symbol the formula
doenetML: |
    <setup><function name="f1" domain="(-pi,pi)" displaySmallAsZero>sin(x)</function><function name="f2" domain="(-pi,pi]" displaySmallAsZero>sin(x)</function><function name="f3" domain="[-pi,pi]" displaySmallAsZero>sin(x)</function><function name="f4" domain="[-pi,pi)" displaySmallAsZero>sin(x)</function></setup>
    <p name="p"><evaluate function="$f1" input="-pi"/> <evaluate function="$f1" input="pi"/> <evaluate function="$f1" input="0"/> <evaluate function="$f1" input="10y"/>|<evaluate function="$f2" input="-pi"/> <evaluate function="$f2" input="pi"/> <evaluate function="$f2" input="0"/> <evaluate function="$f2" input="10y"/>|<evaluate function="$f3" input="-pi"/> <evaluate function="$f3" input="pi"/> <evaluate function="$f3" input="0"/> <evaluate function="$f3" input="10y"/>|<evaluate function="$f4" input="-pi"/> <evaluate function="$f4" input="pi"/> <evaluate function="$f4" input="0"/> <evaluate function="$f4" input="10y"/></p>
expect: { showsOf: [{ name: p, shows: "＿ ＿ 0 \\sin(10 y)|＿ 0 0 \\sin(10 y)|0 0 0 \\sin(10 y)|0 ＿ 0 \\sin(10 y)" }] }
```

```yaml case
# Pinning: no principle decides what a formula gives at a pole or at infinity. Both cores agree.
name: at a pole the value is ∞ or -∞, by the sign of the factors as written, and at ∞ 1/x is 0, x^3 is ∞ and a sine is NaN
doenetML: |
    <setup><function name="a" symbolic="false">1/x</function><function name="b" symbolic="false">1/(-x)</function><function name="c" symbolic="false">1/(x(x-1))</function><function name="d" symbolic="false">x^3</function><function name="s" symbolic="false">sin(x)</function><function name="e">1/x</function></setup>
    <p name="p">$$a(0) $$b(0) $$c(0) $$c(1) $$e(0)|<evaluate function="$a" input="0" forceSymbolic simplify/> <evaluate function="$b" input="0" forceSymbolic simplify/></p>
    <p name="q">$$a(Infinity) $$a(-Infinity) $$d(Infinity) $$d(-Infinity) $$s(Infinity)|<evaluate function="$s" input="Infinity" forceSymbolic simplify/></p>
expect: { showsOf: [{ name: p, shows: '\infty -\infty -\infty \infty \infty|\infty -\infty' }, { name: q, shows: '0 0 \infty -\infty NaN|\sin(\infty)' }] }
```

```yaml case
name: a pair is a point's content or coords, a circle's or a rectangle's center, a vector's displacement and a text's anchor
doenetML: |
    <number name="k">1</number><setup><function name="f">(x+1,2x)</function><function name="g" symbolic="false">(x+1,2x)</function><function name="h">(x+$k,2x)</function></setup>
    <graph name="gr">
      <circle name="c" center="$$f(3)"/>
      <point name="P">$$f(3)</point>
      <point name="Q" coords="$$f(3)"/>
      <vector name="v" displacement="$$f(3)"/>
      <rectangle name="r" center="$$f(3)"/>
      <text name="a" anchor="$$f(3)">a</text>
      <circle name="cg" center="$$g(3)"/>
      <circle name="ch" center="$$h(3)"/>
    </graph>
expect:
    renders:
        c: { center: [4, 6] }
        P: { coords: [4, 6] }
        Q: { coords: [4, 6] }
        v: { tail: [0, 0], head: [4, 6] }
        a: { anchor: [4, 6] }
        cg: { center: [4, 6] }
        ch: { center: [4, 6] }
    references:
        - { ref: $r.center, value: "(4,6)" }
expectedFailures:
    cells:
        ref: "#5958"
        reason: "the evaluation isn't read as a pair: the circles and the rectangle have no center, and the other four are errors"
        fails:
            - "after the load: renders c: center"
            - "after the load: renders P: it is not drawn"
            - "after the load: renders Q: it is not drawn"
            - "after the load: renders v: it is not drawn"
            - "after the load: renders a: it is not drawn"
            - "after the load: renders cg: center"
            - "after the load: renders ch: center"
            - "after the load: $r.center is"
            - 'unexpected warning doenet-w0033 at "<circle'
            - 'unexpected error cells-bad-math at "<point name=\"P\">'
            - 'unexpected error cells-bad-math at "<point name=\"Q\"'
            - 'unexpected error cells-bad-math at "<vector'
            - 'unexpected error cells-bad-math at "<rectangle'
            - 'unexpected error cells-bad-math at "<text'
```

```yaml case
principle: VALUES-1.1
name: a pair that is a center, coordinates, a displacement or an anchor follows what its input reads
doenetML: |
    <setup><function name="f">(x+1,2x)</function></setup>
    <graph name="gr">
      <point name="A">(3,0)</point>
      <circle name="c" center="$$f($A.x)"/>
      <point name="Q" coords="$$f($A.x)"/>
      <vector name="v" displacement="$$f($A.x)"/>
      <text name="a" anchor="$$f($A.x)">a</text>
    </graph>
expect:
    renders:
        c: { center: [4, 6] }
        Q: { coords: [4, 6] }
        v: { tail: [0, 0], head: [4, 6] }
        a: { anchor: [4, 6] }
steps:
    - do: drag
      name: A
      to: [1, 0]
      expect:
          renders:
              c: { center: [2, 2] }
              Q: { coords: [2, 2] }
              v: { tail: [0, 0], head: [2, 2] }
              a: { anchor: [2, 2] }
expectedFailures:
    cells:
        ref: "#5958"
        reason: "the evaluation isn't read as a pair: the circle has no center, and the others are errors"
        fails:
            - "after the load: renders c: center"
            - "after the load: renders Q: it is not drawn"
            - "after the load: renders v: it is not drawn"
            - "after the load: renders a: it is not drawn"
            - "after step 1 (drag): renders c: center"
            - "after step 1 (drag): renders Q: it is not drawn"
            - "after step 1 (drag): renders v: it is not drawn"
            - "after step 1 (drag): renders a: it is not drawn"
            - 'unexpected warning doenet-w0033 at "<circle'
            - 'unexpected error cells-bad-math at "<point'
            - 'unexpected error cells-bad-math at "<vector'
            - 'unexpected error cells-bad-math at "<text'
```

## Symbolic or numerical

### evaluate.symbolic: as the function's `symbolic` says, or `forceSymbolic` and `forceNumeric`

**Statement.** A function is symbolic unless it writes `symbolic="false"`. An evaluation of a
symbolic function puts the inputs in its formula and simplifies the result as the function's
`simplify` and `expand` say: `simplify="none"` keeps `sin(0)`, and `expand` expands. An evaluation
of a numerical function (`symbolic="false"`) is a number, and `NaN` where a symbol is left in it, a
variable that isn't the function's included, or where the formula is `0/0` there (VALUES-2.3); a
function whose formula is a tuple gives a tuple of them. On an `<evaluate>`, `forceSymbolic`
evaluates it symbolically whatever the function's `symbolic` says, and `forceNumeric` numerically.
`$$f(…)` and an extend of an evaluate are evaluated as the evaluate they stand for.

```yaml case
name: a symbolic and a numerical function, forced either way, as the input, the variable and the formula change
doenetML: |
    <mathInput name="v" prefill="x"/><mathInput name="fo" prefill="sin(x)"/><mathInput name="i" prefill="0"/>
    <setup><function name="fs" variables="$v" simplify="none">$fo</function><function name="fn" variables="$v" symbolic="false" simplify="none">$fo</function></setup>
    <p name="s"><evaluate name="a" function="$fs" input="$i"/>|<m>$$fs($i)</m>|<evaluate extend="$a"/>|<evaluate forceSymbolic function="$fs" input="$i"/>|<evaluate forceSymbolic function="$fn" input="$i"/></p>
    <p name="n"><evaluate name="b" function="$fn" input="$i"/>|<m>$$fn($i)</m>|<evaluate extend="$b"/>|<evaluate forceNumeric function="$fn" input="$i"/>|<evaluate forceNumeric function="$fs" input="$i"/></p>
expect: { showsOf: [{ name: s, shows: "\\sin(0)|\\sin(0)|\\sin(0)|\\sin(0)|\\sin(0)" }, { name: n, shows: "0|0|0|0|0" }], diagnostics: [{ level: info, marks: 'variables="$v"' }, { level: info, marks: 'variables="$v"' }] }
steps:
    - { do: typeMath, name: i, value: "\\pi", expect: { showsOf: [{ name: s, shows: "\\sin(\\pi)|\\sin(\\pi)|\\sin(\\pi)|\\sin(\\pi)|\\sin(\\pi)" }, { name: n, shows: "0|0|0|0|0" }] } }
    - { do: typeMath, name: v, value: "y", expect: { showsOf: [{ name: s, shows: "\\sin(x)|\\sin(x)|\\sin(x)|\\sin(x)|\\sin(x)" }, { name: n, shows: "NaN|NaN|NaN|NaN|NaN" }] } }
    - { do: typeMath, name: fo, value: "\\sin(y)", expect: { showsOf: [{ name: s, shows: "\\sin(\\pi)|\\sin(\\pi)|\\sin(\\pi)|\\sin(\\pi)|\\sin(\\pi)" }, { name: n, shows: "0|0|0|0|0" }] } }
    - { do: reload, expect: { showsOf: [{ name: s, shows: "\\sin(\\pi)|\\sin(\\pi)|\\sin(\\pi)|\\sin(\\pi)|\\sin(\\pi)" }, { name: n, shows: "0|0|0|0|0" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "variables=\"$v\""'
```

```yaml case
name: the same with two variables
doenetML: |
    <mathInput name="v1" prefill="x"/><mathInput name="v2" prefill="y"/><mathInput name="fo" prefill="sin(x+y)"/><mathInput name="i1" prefill="0"/><mathInput name="i2" prefill="0"/>
    <setup><function name="fs" variables="$v1 $v2" simplify="false">$fo</function><function name="fn" variables="$v1 $v2" symbolic="false" simplify="false">$fo</function></setup>
    <p name="s"><evaluate name="a" function="$fs" input="$i1 $i2"/>|<m>$$fs($i1, $i2)</m>|<evaluate extend="$a"/>|<evaluate forceSymbolic function="$fn" input="$i1 $i2"/></p>
    <p name="n"><evaluate name="b" function="$fn" input="$i1 $i2"/>|<m>$$fn($i1, $i2)</m>|<evaluate extend="$b"/>|<evaluate forceNumeric function="$fs" input="$i1 $i2"/></p>
expect: { showsOf: [{ name: s, shows: "\\sin(0 + 0)|\\sin(0 + 0)|\\sin(0 + 0)|\\sin(0 + 0)" }, { name: n, shows: "0|0|0|0" }], diagnostics: [{ level: info, marks: 'variables="$v1 $v2"' }, { level: info, marks: 'variables="$v1 $v2"' }] }
steps:
    - { do: typeMath, name: i1, value: "\\pi", expect: { showsOf: [{ name: s, shows: "\\sin(\\pi + 0)|\\sin(\\pi + 0)|\\sin(\\pi + 0)|\\sin(\\pi + 0)" }, { name: n, shows: "0|0|0|0" }] } }
    - { do: typeMath, name: i2, value: "2\\pi", expect: { showsOf: [{ name: s, shows: "\\sin(\\pi + 2 \\pi)|\\sin(\\pi + 2 \\pi)|\\sin(\\pi + 2 \\pi)|\\sin(\\pi + 2 \\pi)" }, { name: n, shows: "0|0|0|0" }] } }
    - { do: typeMath, name: v1, value: "u", expect: { showsOf: [{ name: s, shows: "\\sin(x + 2 \\pi)|\\sin(x + 2 \\pi)|\\sin(x + 2 \\pi)|\\sin(x + 2 \\pi)" }, { name: n, shows: "NaN|NaN|NaN|NaN" }] } }
    - { do: typeMath, name: v2, value: "v", expect: { showsOf: [{ name: s, shows: "\\sin(x + y)|\\sin(x + y)|\\sin(x + y)|\\sin(x + y)" }, { name: n, shows: "NaN|NaN|NaN|NaN" }] } }
    - { do: typeMath, name: fo, value: "\\sin(u+v)", expect: { showsOf: [{ name: s, shows: "\\sin(\\pi + 2 \\pi)|\\sin(\\pi + 2 \\pi)|\\sin(\\pi + 2 \\pi)|\\sin(\\pi + 2 \\pi)" }, { name: n, shows: "0|0|0|0" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "variables=\"$v1 $v2\""'
```

```yaml case
name: a function whose formula is a tuple gives a tuple, symbolic or numerical
doenetML: |
    <mathInput name="v1" prefill="x"/><mathInput name="v2" prefill="y"/><mathInput name="fo" prefill="(sin(x+y), cos(x-y))"/><mathInput name="i1" prefill="0"/><mathInput name="i2" prefill="0"/>
    <setup><function name="fs" variables="$v1 $v2" simplify="numbersPreserveOrder" displaySmallAsZero>$fo</function><function name="fn" variables="$v1 $v2" symbolic="false" simplify="numbersPreserveOrder" displaySmallAsZero>$fo</function></setup>
    <p name="s"><evaluate name="a" function="$fs" input="$i1 $i2"/>|<m>$$fs($i1, $i2)</m>|<evaluate extend="$a"/>|<evaluate function="$fn" input="$i1 $i2" forceSymbolic/></p>
    <p name="n"><evaluate name="b" function="$fn" input="$i1 $i2"/>|<m>$$fn($i1, $i2)</m>|<evaluate extend="$b"/>|<evaluate function="$fs" input="$i1 $i2" forceNumeric/></p>
expect: { showsOf: [{ name: s, shows: "( \\sin(0), \\cos(0) )|( \\sin(0), \\cos(0) )|( \\sin(0), \\cos(0) )|( \\sin(0), \\cos(0) )" }, { name: n, shows: "( 0, 1 )|( 0, 1 )|( 0, 1 )|( 0, 1 )" }], diagnostics: [{ level: info, marks: 'variables="$v1 $v2"' }, { level: info, marks: 'variables="$v1 $v2"' }] }
steps:
    - { do: typeMath, name: i1, value: "\\pi", expect: { showsOf: [{ name: s, shows: "( \\sin(\\pi), \\cos(\\pi) )|( \\sin(\\pi), \\cos(\\pi) )|( \\sin(\\pi), \\cos(\\pi) )|( \\sin(\\pi), \\cos(\\pi) )" }, { name: n, shows: "( 0, -1 )|( 0, -1 )|( 0, -1 )|( 0, -1 )" }] } }
    - { do: typeMath, name: i2, value: "2\\pi", expect: { showsOf: [{ name: s, shows: "( \\sin(\\pi + 2 \\pi), \\cos(\\pi - 2 \\pi) )|( \\sin(\\pi + 2 \\pi), \\cos(\\pi - 2 \\pi) )|( \\sin(\\pi + 2 \\pi), \\cos(\\pi - 2 \\pi) )|( \\sin(\\pi + 2 \\pi), \\cos(\\pi - 2 \\pi) )" }, { name: n, shows: "( 0, -1 )|( 0, -1 )|( 0, -1 )|( 0, -1 )" }] } }
    - { do: typeMath, name: v1, value: "u", expect: { showsOf: [{ name: s, shows: "( \\sin(x + 2 \\pi), \\cos(x - 2 \\pi) )|( \\sin(x + 2 \\pi), \\cos(x - 2 \\pi) )|( \\sin(x + 2 \\pi), \\cos(x - 2 \\pi) )|( \\sin(x + 2 \\pi), \\cos(x - 2 \\pi) )" }, { name: n, shows: "( NaN, NaN )|( NaN, NaN )|( NaN, NaN )|( NaN, NaN )" }] } }
    - { do: typeMath, name: v2, value: "v", expect: { showsOf: [{ name: s, shows: "( \\sin(x + y), \\cos(x - y) )|( \\sin(x + y), \\cos(x - y) )|( \\sin(x + y), \\cos(x - y) )|( \\sin(x + y), \\cos(x - y) )" }, { name: n, shows: "( NaN, NaN )|( NaN, NaN )|( NaN, NaN )|( NaN, NaN )" }] } }
    - { do: typeMath, name: fo, value: "(\\sin(u+v), \\cos(u-v))", expect: { showsOf: [{ name: s, shows: "( \\sin(\\pi + 2 \\pi), \\cos(\\pi - 2 \\pi) )|( \\sin(\\pi + 2 \\pi), \\cos(\\pi - 2 \\pi) )|( \\sin(\\pi + 2 \\pi), \\cos(\\pi - 2 \\pi) )|( \\sin(\\pi + 2 \\pi), \\cos(\\pi - 2 \\pi) )" }, { name: n, shows: "( 0, -1 )|( 0, -1 )|( 0, -1 )|( 0, -1 )" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "variables=\"$v1 $v2\""'
```

```yaml case
name: a tuple formula holding a math input's value follows it, numerical or symbolic, and so does a point made from an evaluation
doenetML: |
    <mathInput name="mi" prefill="2"/>
    <setup><function name="fn" symbolic="false">(8x sin($mi x), 5x + $mi)</function><function name="fs">(8x sin($mi x), 5x + $mi)</function></setup>
    <p name="p"><evaluate function="$fn" input="0.5"/>|<evaluate function="$fn" input="1.5"/>|<evaluate function="$fs" input="0.5"/>|<evaluate function="$fs" input="2"/></p>
    <p name="q"><point name="P">$$fn(3)</point></p>
expect: { showsOf: [{ name: p, shows: "( 3.37, 4.5 )|( 1.69, 9.5 )|( 3.37, 4.5 )|( 16 \\sin(4), 12 )" }, { name: q, shows: "( -6.71, 17 )" }], diagnostics: [{ level: info, marks: '<point name="P">$$fn(3)</point>' }] }
steps:
    - { do: typeMath, name: mi, value: "3", expect: { showsOf: [{ name: p, shows: "( 3.99, 5.5 )|( -11.73, 10.5 )|( 3.99, 5.5 )|( 16 \\sin(6), 13 )" }, { name: q, shows: "( 9.89, 18 )" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "<point name=\"P\">$$fn(3)</point>"'
```

```yaml case
name: a symbolic function that expands, as its formula, its input and its variable change
doenetML: |
    <mathInput name="v" prefill="x"/><mathInput name="u" prefill="3v"/><mathInput name="ff" prefill="ax"/>
    <setup><function name="f" variables="$v" symbolic simplify expand>$ff</function></setup>
    <p name="p"><m>f($u) = $$f($u)</m></p>
expect: { showsOf: [{ name: p, shows: "f(3 v) = 3 a v" }], diagnostics: [{ level: info, marks: 'variables="$v"' }] }
steps:
    - { do: typeMath, name: ff, value: "bx^2", expect: { showsOf: [{ name: p, shows: "f(3 v) = 9 b v^{2}" }] } }
    - { do: typeMath, name: u, value: "cq^2", expect: { showsOf: [{ name: p, shows: "f(c q^{2}) = b c^{2} q^{4}" }] } }
    - { do: typeMath, name: v, value: "y", expect: { showsOf: [{ name: p, shows: "f(c q^{2}) = b x^{2}" }] } }
    - { do: typeMath, name: ff, value: "ay+by^2", expect: { showsOf: [{ name: p, shows: "f(c q^{2}) = b c^{2} q^{4} + a c q^{2}" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "variables=\"$v\""'
```

```yaml case
name: a formula taken from another function with its variables in another order, symbolic and numerical
doenetML: |
    <setup><function name="f" variables="s t" symbolic simplify expand>st^2</function><function name="g" variables="t s" simplify expand>$f.formula</function><function name="fn" variables="s t" symbolic="false">st^2</function><function name="gn" variables="t s" symbolic="false">$fn.formula</function></setup>
    <p name="p">$$f(u, v+w)|$$f(a+b, c)|$$g(u, v+w)|$$g(a+b, c)|$$fn(2, -3)|$$gn(2, -3)</p>
expect: { showsOf: [{ name: p, shows: "u v^{2} + 2 u v w + u w^{2}|a c^{2} + b c^{2}|u^{2} v + u^{2} w|a^{2} c + 2 a b c + b^{2} c|18|-12" }] }
```

```yaml case
principle: VALUES-2.3
name: a numerical function where its formula is 0/0 is NaN, as a symbolic one is
doenetML: |
    <setup>
      <function name="z" symbolic="false">x/x</function><function name="q" symbolic="false">x^2/x</function>
      <function name="k" symbolic="false">0/x</function><function name="s">x/x</function>
    </setup>
    <p name="p">$$z(0) $$q(0) $$k(0) $$s(0)</p><p name="r">$$z(2) $$q(2) $$k(2)</p>
expect:
    showsOf: [{ name: p, shows: "NaN NaN NaN NaN" }, { name: r, shows: "1 2 0" }]
expectedFailures:
    cells:
        ref: "#5288"
        reason: "1, 0 and 0"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a function's symbolic from a boolean input follows it, and an evaluate forced either way doesn't
principle: [ATTRIBUTES-1.2, evaluate.symbolic]
doenetML: |
    <booleanInput name="b" prefill="true"/><setup><function name="f" symbolic="$b">x^2</function></setup><p name="p">$$f(y) <evaluate function="$f" input="y" forceSymbolic/> <evaluate function="$f" input="y" forceNumeric/></p>
expect: { showsOf: [{ name: p, shows: "y^{2} y^{2} NaN" }] }
steps:
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "NaN y^{2} NaN" }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "y^{2} y^{2} NaN" }] } }
expectedFailures:
    cells:
        ref: "#5836"
        reason: "a reference there is an error"
        fails:
            - "after the load: p shows"
            - 'unexpected error doenet-e0090 at "symbolic=\"$b\""'
            - "after step 1 (setBoolean): p shows"
            - "after step 2 (setBoolean): p shows"
```

## Display

### evaluate.display: shown with the function's display settings, unless it writes its own

**Statement.** An evaluation is shown with its function's display settings (`displayDigits`,
`displayDecimals`, `displaySmallAsZero`), those the function takes from what it extends included
(REFERENCES-1.5), and so is `$$f(…)` written alone in an `<m>` or a paragraph. A setting written on
the `<evaluate>` wins over the function's, and one written on an extend of an evaluate wins over
its source's (REFERENCES-1.5); writing `displayDigits` or `displayDecimals` replaces both of what it
would take (REFERENCES-2.5).

```yaml case
name: each function's settings, and settings written on the evaluate, on its extend and in an m, at 1 and at pi
doenetML: |
    <setup><function name="f1" displayDigits="5" symbolic="false">100sin(x)</function><function name="f2" displayDecimals="4" symbolic="false">100sin(x)</function><function name="f3" displaySmallAsZero="1E-13" symbolic="false">100sin(x)</function><function name="f4" symbolic="false">100sin(x)</function></setup>
    <mathInput name="i" prefill="1"/>
    <p name="p1"><evaluate name="e1" function="$f1" input="$i"/> <evaluate extend="$e1"/> <evaluate name="g1" function="$f1" input="$i" displayDigits="6"/> <evaluate extend="$g1"/> <evaluate name="d1" function="$f1" input="$i" displayDecimals="6"/> <evaluate extend="$d1"/> <evaluate name="z1" function="$f1" input="$i" displaySmallAsZero="1E-13"/> <evaluate extend="$z1"/> <m name="m1">$$f1($i)</m> <m extend="$m1"/> $$f1($i)</p>
    <p name="p2"><evaluate name="e2" function="$f2" input="$i"/> <evaluate extend="$e2"/> <evaluate name="g2" function="$f2" input="$i" displayDigits="6"/> <evaluate extend="$g2"/> <evaluate name="d2" function="$f2" input="$i" displayDecimals="6"/> <evaluate extend="$d2"/> <evaluate name="z2" function="$f2" input="$i" displaySmallAsZero="1E-13"/> <evaluate extend="$z2"/> <m name="m2">$$f2($i)</m> <m extend="$m2"/> $$f2($i)</p>
    <p name="p3"><evaluate name="e3" function="$f3" input="$i"/> <evaluate extend="$e3"/> <evaluate name="g3" function="$f3" input="$i" displayDigits="6"/> <evaluate extend="$g3"/> <evaluate name="d3" function="$f3" input="$i" displayDecimals="6"/> <evaluate extend="$d3"/> <evaluate name="z3" function="$f3" input="$i" displaySmallAsZero="1E-13"/> <evaluate extend="$z3"/> <m name="m3">$$f3($i)</m> <m extend="$m3"/> $$f3($i)</p>
    <p name="p4"><evaluate name="e4" function="$f4" input="$i"/> <evaluate extend="$e4"/> <evaluate name="g4" function="$f4" input="$i" displayDigits="6"/> <evaluate extend="$g4"/> <evaluate name="d4" function="$f4" input="$i" displayDecimals="6"/> <evaluate extend="$d4"/> <evaluate name="z4" function="$f4" input="$i" displaySmallAsZero="1E-13"/> <evaluate extend="$z4"/> <m name="m4">$$f4($i)</m> <m extend="$m4"/> $$f4($i)</p>
expect:
    showsOf:
        - { name: p1, shows: "84.147 84.147 84.1471 84.1471 84.147098 84.147098 84.147 84.147 84.147 84.147 84.147" }
        - { name: p2, shows: "84.1471 84.1471 84.1471 84.1471 84.147098 84.147098 84.1471 84.1471 84.1471 84.1471 84.1471" }
        - { name: p3, shows: "84.15 84.15 84.1471 84.1471 84.147098 84.147098 84.15 84.15 84.15 84.15 84.15" }
        - { name: p4, shows: "84.15 84.15 84.1471 84.1471 84.147098 84.147098 84.15 84.15 84.15 84.15 84.15" }
steps:
    - do: typeMath
      name: i
      value: "\\pi"
      expect:
          showsOf:
              - { name: p1, shows: "1.2246 10^{-14} 1.2246 10^{-14} 1.22465 10^{-14} 1.22465 10^{-14} 0 0 0 0 1.2246 10^{-14} 1.2246 10^{-14} 1.2246 10^{-14}" }
              - { name: p2, shows: "0 0 1.22465 10^{-14} 1.22465 10^{-14} 0 0 0 0 0 0 0" }
              - { name: p3, shows: "0 0 0 0 0 0 0 0 0 0 0" }
              - { name: p4, shows: "1.22 10^{-14} 1.22 10^{-14} 1.22465 10^{-14} 1.22465 10^{-14} 0 0 0 0 1.22 10^{-14} 1.22 10^{-14} 1.22 10^{-14}" }
```

```yaml case
name: settings written on an extend of an evaluate, and on an extend of that, win over its source's
doenetML: |
    <setup><function name="f1" displayDigits="5" symbolic="false">100sin(x)</function><function name="f2" displayDecimals="4" symbolic="false">100sin(x)</function><function name="f3" displaySmallAsZero="1E-13" symbolic="false">100sin(x)</function><function name="f4" symbolic="false">100sin(x)</function></setup>
    <mathInput name="i" prefill="1"/>
    <p name="p1"><evaluate name="e1" function="$f1" input="$i"/> <evaluate name="g1" extend="$e1" displayDigits="6"/> <evaluate name="d1" extend="$e1" displayDecimals="6"/> <evaluate extend="$e1" displaySmallAsZero="1E-13"/> <evaluate extend="$d1" displayDigits="6"/> <evaluate extend="$g1" displayDecimals="6"/> <evaluate extend="$g1" displayDigits="8"/> <evaluate extend="$d1" displayDecimals="7"/> <evaluate name="z1" function="$f1" input="$i" displaySmallAsZero="1E-13"/> <evaluate extend="$z1" displaySmallAsZero="0"/> <evaluate name="b1" function="$f1" input="$i" displayDigits="6"/> <evaluate extend="$b1" displayDigits="8"/> <evaluate extend="$b1" displayDecimals="6"/> <evaluate name="c1" function="$f1" input="$i" displayDecimals="6"/> <evaluate extend="$c1" displayDecimals="7"/> <evaluate extend="$c1" displayDigits="6"/></p>
    <p name="p2"><evaluate name="e2" function="$f2" input="$i"/> <evaluate name="g2" extend="$e2" displayDigits="6"/> <evaluate name="d2" extend="$e2" displayDecimals="6"/> <evaluate extend="$e2" displaySmallAsZero="1E-13"/> <evaluate extend="$d2" displayDigits="6"/> <evaluate extend="$g2" displayDecimals="6"/> <evaluate extend="$g2" displayDigits="8"/> <evaluate extend="$d2" displayDecimals="7"/> <evaluate name="z2" function="$f2" input="$i" displaySmallAsZero="1E-13"/> <evaluate extend="$z2" displaySmallAsZero="0"/> <evaluate name="b2" function="$f2" input="$i" displayDigits="6"/> <evaluate extend="$b2" displayDigits="8"/> <evaluate extend="$b2" displayDecimals="6"/> <evaluate name="c2" function="$f2" input="$i" displayDecimals="6"/> <evaluate extend="$c2" displayDecimals="7"/> <evaluate extend="$c2" displayDigits="6"/></p>
    <p name="p3"><evaluate name="e3" function="$f3" input="$i"/> <evaluate name="g3" extend="$e3" displayDigits="6"/> <evaluate name="d3" extend="$e3" displayDecimals="6"/> <evaluate extend="$e3" displaySmallAsZero="1E-13"/> <evaluate extend="$d3" displayDigits="6"/> <evaluate extend="$g3" displayDecimals="6"/> <evaluate extend="$g3" displayDigits="8"/> <evaluate extend="$d3" displayDecimals="7"/> <evaluate name="z3" function="$f3" input="$i" displaySmallAsZero="1E-13"/> <evaluate extend="$z3" displaySmallAsZero="0"/> <evaluate name="b3" function="$f3" input="$i" displayDigits="6"/> <evaluate extend="$b3" displayDigits="8"/> <evaluate extend="$b3" displayDecimals="6"/> <evaluate name="c3" function="$f3" input="$i" displayDecimals="6"/> <evaluate extend="$c3" displayDecimals="7"/> <evaluate extend="$c3" displayDigits="6"/></p>
    <p name="p4"><evaluate name="e4" function="$f4" input="$i"/> <evaluate name="g4" extend="$e4" displayDigits="6"/> <evaluate name="d4" extend="$e4" displayDecimals="6"/> <evaluate extend="$e4" displaySmallAsZero="1E-13"/> <evaluate extend="$d4" displayDigits="6"/> <evaluate extend="$g4" displayDecimals="6"/> <evaluate extend="$g4" displayDigits="8"/> <evaluate extend="$d4" displayDecimals="7"/> <evaluate name="z4" function="$f4" input="$i" displaySmallAsZero="1E-13"/> <evaluate extend="$z4" displaySmallAsZero="0"/> <evaluate name="b4" function="$f4" input="$i" displayDigits="6"/> <evaluate extend="$b4" displayDigits="8"/> <evaluate extend="$b4" displayDecimals="6"/> <evaluate name="c4" function="$f4" input="$i" displayDecimals="6"/> <evaluate extend="$c4" displayDecimals="7"/> <evaluate extend="$c4" displayDigits="6"/></p>
expect:
    showsOf:
        - { name: p1, shows: "84.147 84.1471 84.147098 84.147 84.1471 84.147098 84.147098 84.1470985 84.147 84.147 84.1471 84.147098 84.147098 84.147098 84.1470985 84.1471" }
        - { name: p2, shows: "84.1471 84.1471 84.147098 84.1471 84.1471 84.147098 84.147098 84.1470985 84.1471 84.1471 84.1471 84.147098 84.147098 84.147098 84.1470985 84.1471" }
        - { name: p3, shows: "84.15 84.1471 84.147098 84.15 84.1471 84.147098 84.147098 84.1470985 84.15 84.15 84.1471 84.147098 84.147098 84.147098 84.1470985 84.1471" }
        - { name: p4, shows: "84.15 84.1471 84.147098 84.15 84.1471 84.147098 84.147098 84.1470985 84.15 84.15 84.1471 84.147098 84.147098 84.147098 84.1470985 84.1471" }
steps:
    - do: typeMath
      name: i
      value: "\\pi"
      expect:
          showsOf:
              - { name: p1, shows: "1.2246 10^{-14} 1.22465 10^{-14} 0 0 1.22465 10^{-14} 0 1.2246468 10^{-14} 0 0 1.2246 10^{-14} 1.22465 10^{-14} 1.2246468 10^{-14} 0 0 0 1.22465 10^{-14}" }
              - { name: p2, shows: "0 1.22465 10^{-14} 0 0 1.22465 10^{-14} 0 1.2246468 10^{-14} 0 0 0 1.22465 10^{-14} 1.2246468 10^{-14} 0 0 0 1.22465 10^{-14}" }
              - { name: p3, shows: "0 0 0 0 0 0 0 0 0 1.22 10^{-14} 0 0 0 0 0 0" }
              - { name: p4, shows: "1.22 10^{-14} 1.22465 10^{-14} 0 0 1.22465 10^{-14} 0 1.2246468 10^{-14} 0 0 1.22 10^{-14} 1.22465 10^{-14} 1.2246468 10^{-14} 0 0 0 1.22465 10^{-14}" }
```

```yaml case
name: a function's settings taken along a chain of extends
doenetML: |
    <setup><function extend="$f2" displayDigits="5" name="f1"/><function extend="$f4" displayDecimals="4" name="f2"/><function displaySmallAsZero="1E-13" name="f3" symbolic="false">100sin(x)</function><function extend="$f3" displaySmallAsZero="0" name="f4"/></setup>
    <mathInput name="i" prefill="1"/>
    <p name="p1"><evaluate name="e1" function="$f1" input="$i"/> <evaluate extend="$e1"/> <evaluate name="g1" function="$f1" input="$i" displayDigits="6"/> <evaluate extend="$g1"/> <evaluate name="d1" function="$f1" input="$i" displayDecimals="6"/> <evaluate extend="$d1"/> <evaluate name="z1" function="$f1" input="$i" displaySmallAsZero="1E-13"/> <evaluate extend="$z1"/> <m name="m1">$$f1($i)</m> <m extend="$m1"/></p>
    <p name="p2"><evaluate name="e2" function="$f2" input="$i"/> <evaluate extend="$e2"/> <evaluate name="g2" function="$f2" input="$i" displayDigits="6"/> <evaluate extend="$g2"/> <evaluate name="d2" function="$f2" input="$i" displayDecimals="6"/> <evaluate extend="$d2"/> <evaluate name="z2" function="$f2" input="$i" displaySmallAsZero="1E-13"/> <evaluate extend="$z2"/> <m name="m2">$$f2($i)</m> <m extend="$m2"/></p>
    <p name="p3"><evaluate name="e3" function="$f3" input="$i"/> <evaluate extend="$e3"/> <evaluate name="g3" function="$f3" input="$i" displayDigits="6"/> <evaluate extend="$g3"/> <evaluate name="d3" function="$f3" input="$i" displayDecimals="6"/> <evaluate extend="$d3"/> <evaluate name="z3" function="$f3" input="$i" displaySmallAsZero="1E-13"/> <evaluate extend="$z3"/> <m name="m3">$$f3($i)</m> <m extend="$m3"/></p>
    <p name="p4"><evaluate name="e4" function="$f4" input="$i"/> <evaluate extend="$e4"/> <evaluate name="g4" function="$f4" input="$i" displayDigits="6"/> <evaluate extend="$g4"/> <evaluate name="d4" function="$f4" input="$i" displayDecimals="6"/> <evaluate extend="$d4"/> <evaluate name="z4" function="$f4" input="$i" displaySmallAsZero="1E-13"/> <evaluate extend="$z4"/> <m name="m4">$$f4($i)</m> <m extend="$m4"/></p>
expect:
    showsOf:
        - { name: p1, shows: "84.147 84.147 84.1471 84.1471 84.147098 84.147098 84.147 84.147 84.147 84.147" }
        - { name: p2, shows: "84.1471 84.1471 84.1471 84.1471 84.147098 84.147098 84.1471 84.1471 84.1471 84.1471" }
        - { name: p3, shows: "84.15 84.15 84.1471 84.1471 84.147098 84.147098 84.15 84.15 84.15 84.15" }
        - { name: p4, shows: "84.15 84.15 84.1471 84.1471 84.147098 84.147098 84.15 84.15 84.15 84.15" }
steps:
    - do: typeMath
      name: i
      value: "\\pi"
      expect:
          showsOf:
              - { name: p1, shows: "1.2246 10^{-14} 1.2246 10^{-14} 1.22465 10^{-14} 1.22465 10^{-14} 0 0 0 0 1.2246 10^{-14} 1.2246 10^{-14}" }
              - { name: p2, shows: "0 0 1.22465 10^{-14} 1.22465 10^{-14} 0 0 0 0 0 0" }
              - { name: p3, shows: "0 0 0 0 0 0 0 0 0 0" }
              - { name: p4, shows: "1.22 10^{-14} 1.22 10^{-14} 1.22465 10^{-14} 1.22465 10^{-14} 0 0 0 0 1.22 10^{-14} 1.22 10^{-14}" }
```
