# `<piecewiseFunction>`

What a `<piecewiseFunction>` makes: a function put together from others, each used on its own part
of the line. This is a tag spec ([README](README.md)): each statement has an id from what it says,
and under it the cases that check it, run on the JavaScript core and the cells core.

A piecewiseFunction is a function, so what the [`<function>`](function.md) spec states of a function
that has no formula of its own holds of it: an evaluation `$$f(2)` (function.evaluate), a curve in a
graph in its style with its label (function.graph), its display settings (function.text), its
extrema as properties (function.extrema, function.global-extrema), and a point constrained to it
(function.constrain-to). The cases check what is particular to one made of pieces.

## The pieces

### piecewiseFunction.pieces: its children are functions, and the first whose domain holds a number gives the value

**Statement.** The children of a piecewiseFunction are its pieces, functions of any kind: a
`<function>`, a reference to one, an extend with a domain of its own, a function interpolated
through points. Its value at a number is that of the first piece, in the order written, whose
`domain` holds the number, so where two domains overlap the piece written first decides, and a piece
written after one that holds every number is never used. A piece with no domain holds every number
(but for one that is itself a piecewiseFunction, piecewiseFunction.nested): written last, it is what
the function is everywhere else. An empty interval holds none, and neither does one with an end that
isn't a number (`domain="(s,t)"`). At a number none of its pieces holds its value is a blank, as
outside any function's domain (function.domain). A domain read from values follows them
(VALUES-1.1). Pieces a `<repeat>` or a `<conditionalContent>` gives are pieces in its place
(PLACEMENT-1.1, PLACEMENT-1.2).

```yaml case
name: a step function, by which piece holds 0, with a piece everywhere else, and pieces after it unused
doenetML: |
    <setup>
      <piecewiseFunction name="f"><function domain="(0,Infinity)">1</function><function>0</function></piecewiseFunction>
      <piecewiseFunction name="g"><function domain="(-Infinity,0)">0</function><function>1</function><function domain="(-1,1)">x^2</function></piecewiseFunction>
      <piecewiseFunction name="h"><function domain="[0,0]">1/2</function><function domain="(0,Infinity)">1</function><function>0</function><function domain="(1,3)">x^3</function></piecewiseFunction>
      <piecewiseFunction name="k"><function domain="(0,Infinity)">1</function><function domain="(-Infinity,0)">0</function><function>1/2</function></piecewiseFunction>
    </setup>
    <p name="p">$$f(-0.5) $$f(0) $$f(0.5)|$$g(-0.5) $$g(0) $$g(0.5)|$$h(-0.5) $$h(0) $$h(2)|$$k(-1) $$k(0) $$k(1)</p>
expect: { showsOf: [{ name: p, shows: "0 0 1|0 1 1|0 0.5 1|0 0.5 1" }] }
```

```yaml case
name: where domains overlap the first written decides
doenetML: |
    <setup><piecewiseFunction name="f"><function domain="(-5,-2)">-2</function><function domain="[-5,5]">1</function><function domain="(3,6)">3</function><function>0</function></piecewiseFunction></setup>
    <p name="p">$$f(-5) $$f(-3) $$f(-2) $$f(4) $$f(5) $$f(5.5) $$f(6)</p>
expect: { showsOf: [{ name: p, shows: "1 -2 1 1 1 3 0" }] }
```

```yaml case
principle: VALUES-1.1
name: pieces written as a reference, an extend with its own domain and a function through points, and a domain that is typed
doenetML: |
    <mathInput name="b" prefill="4"/>
    <setup>
      <function name="u" domain="[0,2]">x^2</function>
      <piecewiseFunction name="f"><function domain="(-infinity,0)">-x</function>$u<function extend="$u" domain="(2,$b)"/><function through="(0,1) (1,3)"/></piecewiseFunction>
    </setup>
    <p name="p">$$f(-2) $$f(1) $$f(3) $$f(5)</p>
expect: { showsOf: [{ name: p, shows: "2 1 9 11" }], diagnostics: [{ level: info, marks: 'domain="(2,$b)"' }] }
steps:
    - { do: typeMath, name: b, value: "6", expect: { showsOf: [{ name: p, shows: "2 1 9 25" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "2 1 9 25" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "domain=\"(2,$b)\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "domain=\"(2,$b)\""'
```

```yaml case
name: a piece on an empty interval, or with a letter for an end, holds no number
doenetML: |
    <setup><piecewiseFunction name="f"><function domain="[a,a]">1</function><function domain="(s,t)">x</function><function domain="[1,q)">x^2/10</function><function domain="(20,-10)">x^5</function><function domain="[8,10]">x^4/1000</function></piecewiseFunction></setup>
    <p name="p">$$f(8) $$f(9) $$f(10)|$f.globalMinimum|$f.globalMaximum</p>
expect: { showsOf: [{ name: p, shows: "4.1 6.56 10|( 8, 4.1 )|( 10, 10 )" }] }
```

```yaml case
principle: [PLACEMENT-1.1, PLACEMENT-1.2]
name: pieces from a repeat and from a case
doenetML: |
    <booleanInput name="b"/>
    <setup>
      <piecewiseFunction name="f"><repeat for="1 2 3" valueName="v"><function domain="[$v,$v+1)">10$v</function></repeat></piecewiseFunction>
      <piecewiseFunction name="g"><conditionalContent><case condition="$b"><function domain="(0,1)">5</function></case></conditionalContent><function>2</function></piecewiseFunction>
    </setup>
    <p name="p">$$f(1) $$f(2.5) $$f(3)|$$g(0.5) $$g(3)</p>
expect: { showsOf: [{ name: p, shows: "10 20 30|2 2" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "10 20 30|5 2" }] } }
expectedFailures:
    cells:
        ref: "#5210"
        reason: "refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported at "<piecewiseFunction name=\"f\"><repeat for=\"1 2 3\" valueName=\"v\"><function domain=\"[$v,$v+1)\">10$v</function></repeat></piecewiseFunction>"'
            - 'after the load: unexpected error cells-unsupported at "<piecewiseFunction name=\"g\"><conditionalContent><case condition=\"$b\"><function domain=\"(0,1)\">5</function></case></conditionalContent><function>2</function></piecewiseFunction>"'
            - "after step 1 (setBoolean): p shows"
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<piecewiseFunction name=\"f\"><repeat for=\"1 2 3\" valueName=\"v\"><function domain=\"[$v,$v+1)\">10$v</function></repeat></piecewiseFunction>"'
            - 'after step 1 (setBoolean): unexpected error cells-unsupported at "<piecewiseFunction name=\"g\"><conditionalContent><case condition=\"$b\"><function domain=\"(0,1)\">5</function></case></conditionalContent><function>2</function></piecewiseFunction>"'
```

```yaml case
principle: function.domain
name: at a number no piece holds it is a blank
doenetML: |
    <setup><piecewiseFunction name="f"><function domain="[0,1)">x+1</function><function domain="(1,2]">5</function></piecewiseFunction><piecewiseFunction name="g"><function domain="(s,t)">x</function></piecewiseFunction><piecewiseFunction name="h" domain="[0,1]"><function>x</function></piecewiseFunction></setup>
    <p name="p">$$f(0) $$f(1) $$f(2) $$f(3)|$$g(1)|$$h(1) $$h(2)|<evaluate function="$f" input="3"/> <number>$$f(3)</number></p>
expect: { showsOf: [{ name: p, shows: "1 ＿ 5 ＿|＿|1 ＿|＿ ＿" }] }
expectedFailures:
    js:
        ref: "#5268"
        reason: "NaN, not a blank"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#5268"
        reason: "NaN, not a blank"
        fails:
            - "after the load: p shows"
```

### piecewiseFunction.domain: its own `domain` limits every piece

**Statement.** `domain` written on a piecewiseFunction limits the whole of it, as it does any
function (function.domain): no piece is used outside it, and its curve is drawn within it. An extend
that writes `domain` has its own (REFERENCES-1.5).

```yaml case
principle: REFERENCES-1.5
name: drawn over its domain, its pieces past the end cut there, and an extend with its own
doenetML: |
    <graph>
      <piecewiseFunction name="f" domain="(-5,5]"><label>two pieces</label><function domain="(-infinity,0)">-3</function><function domain="[1,infinity)">x</function></piecewiseFunction>
      <piecewiseFunction name="g" extend="$f" domain="(-2,3)"/>
    </graph>
    <p name="p">$$f(-4) $$f(1) $$f(5)|$$g(-1) $$g(2)</p>
expect:
    showsOf: [{ name: p, shows: "-3 1 5|-3 2" }]
    renders:
        f: { label: two pieces, extent: [-5, 5], passesThrough: [[-4, -3], [0.5, null], [4, 4], [6, null]] }
        g: { extent: [-2, 3], passesThrough: [[-1, -3], [2, 2], [4, null]] }
expectedFailures:
    cells:
        ref: "#5209"
        reason: "an extend with its own domain has no pieces"
        fails:
            - "after the load: p shows"
            - "after the load: renders g: extent"
            - "after the load: renders g: passesThrough"
```

### piecewiseFunction.variables: its variable is the one written, else its first piece's

**Statement.** `variable` (or `variables`) names the function's variable; with none written it is
the first piece's. Each piece keeps its own: it is given the same input, whatever its variable is
called, and is shown in the function's variable (piecewiseFunction.shown).

```yaml case
principle: function.variables
name: pieces in several variables, with the function's written or not
doenetML: |
    <setup>
      <piecewiseFunction name="f" variables="t"><function domain="(0,Infinity)">x</function><function domain="(-Infinity,0]" variables="y">2-y</function></piecewiseFunction>
      <piecewiseFunction name="g"><function domain="(0,Infinity)" variables="q">q</function><function domain="(-Infinity,0)" variables="y">2-y</function></piecewiseFunction>
    </setup>
    <p name="p">$$f(-2) $$f(0) $$f(1)|$$g(-2) $$g(1)</p>
    <p name="q">$f.variable $g.variable</p><p name="r"><m>$f</m>|<m>$g</m></p>
expect:
    showsOf:
        - { name: p, shows: "4 2 1|4 1" }
        - { name: q, shows: "t q" }
        - { name: r, shows: "\\begin{cases} t & \\text{if } t > 0\\\\ 2 - t & \\text{if } t \\le 0 \\end{cases}|\\begin{cases} q & \\text{if } q > 0\\\\ 2 - q & \\text{if } q < 0 \\end{cases}" }
```

### piecewiseFunction.numeric: its values are numbers, computed numerically

**Statement.** A piecewiseFunction is numerical (evaluate.symbolic) unless it writes `symbolic`: its
value is a number, in a paragraph, in a `<number>`, by an `<evaluate>` and in another function's
formula, and `NaN` at a symbol, as no piece is known to hold it. `$f.symbolic` is `false`. With
`symbolic="true"` it is evaluated at a number all the same.

```yaml case
principle: evaluate.symbolic
name: evaluated each way, in another function's formula and at a symbol, with domains written or read from a sort
doenetML: |
    <setup>
      <piecewiseFunction name="f"><function domain="[0,34.9]">0</function><function domain="[0,36.7]">1</function><function domain="[0,100]">5</function></piecewiseFunction>
      <sort name="s"><number>36.7</number><number>34.9</number><number>100</number></sort>
      <piecewiseFunction name="g"><function domain="[0,$s[1]]">0</function><function domain="[0,$s[2]]">1</function><function domain="[0,$s[3]]">5</function></piecewiseFunction>
      <function name="h">5-$$f(100-x)</function>
    </setup>
    <p name="p">$$f(50)|<evaluate function="$f" input="50"/>|<number>$$f(50)</number>|$$h(50)|$$g(35)|<evaluate function="$g" input="50"/>|<number>$$g(10)</number>|$$f(z)</p>
expect:
    showsOf: [{ name: p, shows: "5|5|5|0|1|5|0|NaN" }]
    references: [{ ref: $f.symbolic, value: false }]
```

```yaml case
name: with symbolic written true it is evaluated too
doenetML: |
    <setup><piecewiseFunction name="f" symbolic="true"><function domain="(-infinity,0)">-x</function><function>x^2</function></piecewiseFunction></setup>
    <p name="p">$$f(3) $$f(-2) <evaluate function="$f" input="3"/> <number>$$f(3)</number></p>
expect:
    showsOf: [{ name: p, shows: "9 2 9 9" }]
    references: [{ ref: $f.symbolic, value: true }]
expectedFailures:
    js:
        ref: "#5271"
        reason: "a blank at every number"
        fails:
            - "after the load: p shows"
```

### piecewiseFunction.nested: a piecewiseFunction may be a piece, or a function's content

**Statement.** A piecewiseFunction, or a reference to one or an extend of one, may be a piece of
another. It holds the numbers of its own `domain`; with none written, those from the least its pieces
hold to the greatest: a gap between its pieces is held too, so no piece after it is used there. A `<function>` whose content is a
piecewiseFunction is that function (function.from-function): its values, its curve, its extrema, and
what it shows.

```yaml case
name: a piecewise function as a piece, on a domain and everywhere else
doenetML: |
    <setup>
      <piecewiseFunction name="f"><function domain="(-Infinity,0)">0</function><function>x^2</function></piecewiseFunction>
      <piecewiseFunction name="g"><piecewiseFunction extend="$f" domain="(-3,2]"/><function>1/x</function></piecewiseFunction>
      <piecewiseFunction name="h"><function domain="[1,2)">8-x</function>$f</piecewiseFunction>
    </setup>
    <p name="p">$$g(-4) $$g(-2) $$g(1) $$g(2) $$g(4)|$$h(-1) $$h(0.5) $$h(1.5) $$h(3)</p>
    <p name="q">$g.maxima|$g.minima|$h.maxima|$h.minima</p>
expect:
    showsOf:
        - { name: p, shows: "-0.25 0 1 4 0.25|0 0.25 6.5 9" }
        - { name: q, shows: "( 2, 4 )|( -3, -0.333 )|( 1, 7 )|( 2, 4 )" }
expectedFailures:
    cells:
        ref: "#5209"
        reason: "a piece that is an extend has no value, and the extrema are lost"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
```

```yaml case
name: one with no domain of its own holds the numbers from its first piece to its last, a gap included
doenetML: |
    <setup>
      <piecewiseFunction name="n"><function domain="(2,3)">2</function><function domain="[0,1]">1</function></piecewiseFunction>
      <piecewiseFunction name="f">$n<function>9</function></piecewiseFunction>
      <piecewiseFunction name="g"><piecewiseFunction domain="(-1,2)"><function domain="(0,1)">1</function></piecewiseFunction><function>9</function></piecewiseFunction>
    </setup>
    <p name="p">$$f(-1) $$f(0) $$f(1) $$f(2.5) $$f(3)|$$g(-1) $$g(0.5) $$g(2)</p>
    <p name="q"><boolean>$$f(1.5) = 9</boolean> <boolean>$$g(1.5) = 9</boolean></p>
expect: { showsOf: [{ name: p, shows: "9 1 1 2 9|9 1 9" }, { name: q, shows: "false false" }] }
```

```yaml case
name: a function made from a piecewise function
doenetML: |
    <graph><function name="f"><piecewiseFunction domain="(-5,8]"><function domain="(-1,1]">x^2</function><function domain="(-4,4]">1-x^2/4</function><function>cos(pi x)</function></piecewiseFunction></function></graph>
    <p name="p">$$f(0.5) $$f(2) $$f(6)|$f.maxima|$f.minima|$f.globalMinimum|$f.globalSupremum[2]</p>
    <p name="q"><m>$f</m></p>
expect:
    showsOf:
        - { name: p, shows: "0.25 0 1|( -4, 1 ), ( 1, 1 ), ( 6, 1 ), ( 8, 1 )|( 0, 0 ), ( 4, -3 ), ( 5, -1 ), ( 7, -1 )|( 4, -3 )|1" }
        - { name: q, shows: "\\begin{cases} x^{2} & \\text{if } -1 < x \\le 1\\\\ 1 - \\frac{x^{2}}{4} & \\text{if } -4 < x \\le -1 \\text{ or }1 < x \\le 4\\\\ \\cos(\\pi x) & \\text{otherwise} \\end{cases}" }
    renders:
        f: { extent: [-5, 8], passesThrough: [[2, 0], [9, null]] }
expectedFailures:
    cells:
        ref: "#5209"
        reason: "shown as a blank"
        fails:
            - "after the load: q shows"
```

```yaml case
name: a function made from one whose pieces have letters for ends is drawn across the graph, with no height
doenetML: |
    <setup><piecewiseFunction name="f"><function domain="(s,t)">x^2</function></piecewiseFunction></setup>
    <graph><function name="g">$f</function></graph>
expect:
    shows: "[graph: curve]"
    renders: { g: { extent: [null, null], passesThrough: [[1, null]] } }
```

## What it shows

### piecewiseFunction.shown: outside a graph it is its cases, each with where it is used

**Statement.** Outside a graph a piecewiseFunction is drawn as a brace of cases, a line for each
piece that holds a number no piece before it holds: its formula in the function's variable, then
`if` and those numbers: an inequality, `x = 2` for a single number, several joined by `or`, the words in the document's language (document.language). Pieces
with one formula share a line, where the first of them is, their numbers joined where they meet
(with a letter in a domain, see the open items). The last line is `otherwise` when it is a piece
that holds every number, and the pieces with its formula share that line. A piece whose domain has a
letter for an end has a line too (`if s < x < t`), though it holds no number
(piecewiseFunction.pieces), unless a piece before it holds every number. When no piece before the
one that holds every number has a line, its formula is shown alone. The piecewiseFunction's own
`domain` changes none of this. Its display settings are those its formulas and numbers are shown
with (function.text), whatever its pieces write. A piece with no formula is
function.piecewise-piece's.

```yaml case
name: each kind of end, one number, and otherwise
doenetML: |
    <setup>
      <piecewiseFunction name="f"><function domain="(0,Infinity)">1</function><function>0</function></piecewiseFunction>
      <piecewiseFunction name="g"><function domain="(-Infinity,0]">0</function><function domain="(1,2]">x</function><function domain="[3,4)">1</function></piecewiseFunction>
      <piecewiseFunction name="h"><function domain="[0,0]">1/2</function><function domain="(0,Infinity)">1</function><function>0</function><function domain="(1,3)">x^3</function></piecewiseFunction>
    </setup>
    <p name="p">$f|<m>$g</m>|<m>$h</m></p>
expect:
    showsOf:
        - { name: p, shows: "\\begin{cases} 1 & \\text{if } x > 0\\\\ 0 & \\text{otherwise} \\end{cases}|\\begin{cases} 0 & \\text{if } x \\le 0\\\\ x & \\text{if } 1 < x \\le 2\\\\ 1 & \\text{if } 3 \\le x < 4 \\end{cases}|\\begin{cases} \\frac{1}{2} & \\text{if } x = 0\\\\ 1 & \\text{if } x > 0\\\\ 0 & \\text{otherwise} \\end{cases}" }
```

```yaml case
name: the words among the cases are in the document's language
principle: document.language
locale: es
doenetML: |
    <setup>
      <piecewiseFunction name="f"><function domain="(3,4)">x</function><function domain="(4,5)">x</function></piecewiseFunction>
      <piecewiseFunction name="g"><function domain="(0,Infinity)">x^2</function><function>-x^2</function></piecewiseFunction>
    </setup>
    <p name="p">$f|$g</p>
expect:
    showsOf:
        - { name: p, shows: "\\begin{cases} x & \\text{si } 3 < x < 4 \\text{ o }4 < x < 5 \\end{cases}|\\begin{cases} x^{2} & \\text{si } x > 0\\\\ -x^{2} & \\text{en otro caso} \\end{cases}" }
expectedFailures:
    cells:
        ref: "#5573"
        reason: "the words are in English"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a piece is shown where no piece before it holds, a computed end that makes one number included
doenetML: |
    <setup>
      <piecewiseFunction name="f"><function domain="[1, sin(pi/2)]">x</function><function domain="[sqrt(4), 2]">x^2/10</function><function domain="(sin(5pi/2),3)">x^3/100</function></piecewiseFunction>
      <piecewiseFunction name="g" domain="(-5,5)"><function domain="(-1,0.1)">3</function><function domain="(3,4)">1/x-1</function><function domain="(4,5)">1/x-1</function><function domain="(-6,Infinity)">x^2</function></piecewiseFunction>
    </setup>
    <p name="p"><m>$f</m></p><p name="q"><m>$g</m></p>
expect:
    showsOf:
        - { name: p, shows: "\\begin{cases} x & \\text{if } x = 1\\\\ \\frac{x^{2}}{10} & \\text{if } x = 2\\\\ \\frac{x^{3}}{100} & \\text{if } 1 < x < 2 \\text{ or }2 < x < 3 \\end{cases}" }
        - { name: q, shows: "\\begin{cases} 3 & \\text{if } -1 < x < 0.1\\\\ \\frac{1}{x} - 1 & \\text{if } 3 < x < 4 \\text{ or }4 < x < 5\\\\ x^{2} & \\text{if } -6 < x \\le -1 \\text{ or }0.1 \\le x \\le 3 \\text{ or }x = 4 \\text{ or }x \\ge 5 \\end{cases}" }
```

```yaml case
name: pieces with one formula share a line, their numbers joined where they meet
doenetML: |
    <setup><piecewiseFunction name="f"><function domain="(1,3)">x</function><function domain="(2,4)">x</function><function domain="[4,5)">x^2</function><function domain="[5,6)">x^2</function><function domain="(8,9)">x</function></piecewiseFunction></setup>
    <p name="p"><m>$f</m></p>
expect:
    showsOf:
        - { name: p, shows: "\\begin{cases} x & \\text{if } 1 < x < 4 \\text{ or }8 < x < 9\\\\ x^{2} & \\text{if } 4 \\le x < 6 \\end{cases}" }
```

```yaml case
principle: INHERITANCE-1.8
name: a formula shared with the piece everywhere else, one that holds every number, and its display settings, not its piece's
doenetML: |
    <setup>
      <piecewiseFunction name="f"><function domain="(0,1)">x</function><function domain="(2,3)">5</function><function>x</function></piecewiseFunction>
      <piecewiseFunction name="g"><function>3x</function><function domain="(0,1)">x</function></piecewiseFunction>
      <piecewiseFunction name="h" displayDigits="2"><function domain="(0,1.23456)" displayDigits="5">1.23456x</function><function>7.65432</function></piecewiseFunction>
    </setup>
    <p name="p"><m>$f</m>|<m>$g</m>|<m>$h</m></p>
expect:
    showsOf:
        - { name: p, shows: "\\begin{cases} 5 & \\text{if } 2 < x < 3\\\\ x & \\text{otherwise} \\end{cases}|3 x|\\begin{cases} 1.2 x & \\text{if } 0 < x < 1.2\\\\ 7.7 & \\text{otherwise} \\end{cases}" }
```

```yaml case
name: a piece on the whole line is the last line, an empty piece before it isn't shown, and one outside the function's own domain is
doenetML: |
    <setup>
      <piecewiseFunction name="f"><function domain="(0,1)">1</function><function domain="(-infinity,infinity)">3</function><function>8</function></piecewiseFunction>
      <piecewiseFunction name="g"><function domain="(0,3)">1</function><function domain="(-infinity,infinity)">1</function></piecewiseFunction>
      <piecewiseFunction name="h"><function domain="(2,1)">1</function><function>3</function></piecewiseFunction>
      <piecewiseFunction name="k" domain="[0,2]"><function domain="(5,6)">7</function><function>x</function></piecewiseFunction>
    </setup>
    <p name="p"><m>$f</m>|<m>$g</m>|<m>$h</m>|<m>$k</m></p>
expect:
    showsOf:
        - { name: p, shows: "\\begin{cases} 1 & \\text{if } 0 < x < 1\\\\ 3 & \\text{otherwise} \\end{cases}|\\begin{cases} 1 & \\text{otherwise} \\end{cases}|3|\\begin{cases} 7 & \\text{if } 5 < x < 6\\\\ x & \\text{otherwise} \\end{cases}" }
```

```yaml case
principle: INHERITANCE-1.8
name: avoidScientificNotation on it writes out the numbers of its pieces
doenetML: |
    <setup>
      <piecewiseFunction name="f"><function domain="(-Infinity,0)">0.000000000007</function><function>2000000000000000000000</function></piecewiseFunction>
      <piecewiseFunction name="g" avoidScientificNotation><function domain="(-Infinity,0)">0.000000000007</function><function>2000000000000000000000</function></piecewiseFunction>
    </setup>
    <p name="p"><m>$f</m>|<m>$g</m></p>
expect:
    showsOf:
        - { name: p, shows: "\\begin{cases} 7 10^{-12} & \\text{if } x < 0\\\\ 2 10^{21} & \\text{otherwise} \\end{cases}|\\begin{cases} 0.000000000007 & \\text{if } x < 0\\\\ 2000000000000000000000 & \\text{otherwise} \\end{cases}" }
```

```yaml case
name: a piece whose domain has letters is among the cases
doenetML: |
    <p name="p"><piecewiseFunction name="f"><function domain="(s,t)">x</function><function domain="(0,1)">x^2</function><function>5</function></piecewiseFunction></p>
    <p name="q">$$f(0.5) $$f(3)</p>
    <p name="r"><piecewiseFunction name="g"><function domain="(0,1)">5</function><function>6</function><function domain="(s,t)">x</function></piecewiseFunction></p>
expect:
    showsOf:
        - { name: p, shows: '\begin{cases} x & \text{if } {s} < x < t\\ x^{2} & \text{if } 0 < x < 1\\ 5 & \text{otherwise} \end{cases}' }
        - { name: q, shows: "0.25 5" }
        - { name: r, shows: '\begin{cases} 5 & \text{if } 0 < x < 1\\ 6 & \text{otherwise} \end{cases}' }
expectedFailures:
    cells:
        ref: "#5272"
        reason: "the piece is left out"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a piece with letters before one that holds every number has its line, and the other is otherwise
doenetML: <p name="p"><piecewiseFunction><function domain="(s,t)">x^2</function><function>x</function></piecewiseFunction></p>
expect:
    showsOf: [{ name: p, shows: '\begin{cases} x^{2} & \text{if } {s} < x < t\\ x & \text{otherwise} \end{cases}' }]
expectedFailures:
    cells:
        ref: "#5272"
        reason: "the piece is left out"
        fails:
            - "after the load: p shows"
```

## Extrema

### piecewiseFunction.extrema: its extrema are those of the whole, where its pieces meet too

**Statement.** The extrema of a piecewiseFunction (function.extrema) are those of the function its
pieces make: a piece's extremum counts only where that piece is used, and a number where two pieces
meet is one when the value there is greater, or less, than those on both sides near it, whichever
piece it belongs to. The end of a piece that no other piece meets is none. The global ones (function.global-extrema) are
found over all its pieces. The extrema of pieces made through points are an open item.

```yaml case
name: at a jump, by which piece holds the number
doenetML: |
    <setup>
      <piecewiseFunction name="f"><function domain="(0,Infinity)">x^2</function><function>-x^2</function></piecewiseFunction>
      <piecewiseFunction name="g"><function domain="(0.1,Infinity)">x^2</function><function>-x^2</function></piecewiseFunction>
      <piecewiseFunction name="h"><function domain="[0.1,Infinity)">x^2</function><function>-x^2</function></piecewiseFunction>
      <piecewiseFunction name="k"><function domain="(-0.1,Infinity)">x^2</function><function>-x^2</function></piecewiseFunction>
      <piecewiseFunction name="l"><function domain="[-0.1,Infinity)">x^2</function><function>-x^2</function></piecewiseFunction>
    </setup>
    <p name="p">$f.numExtrema|$g.minima|$g.maxima|$h.minima|$h.maxima|$k.minima|$k.maxima|$l.minima|$l.maxima</p>
expect: { showsOf: [{ name: p, shows: "0|( 0.1, -0.01 )|( 0, 0 )||( 0, 0 )|( 0, 0 )||( 0, 0 )|( -0.1, 0.01 )" }] }
```

```yaml case
name: at an end of its own domain, but not where its piece ends, there too or not
doenetML: |
    <setup>
      <piecewiseFunction name="f"><function domain="[0,2]">cos(pi x)</function></piecewiseFunction>
      <piecewiseFunction name="g" domain="[0,2]"><function>cos(pi x)</function></piecewiseFunction>
      <piecewiseFunction name="h" domain="[0,2]"><function domain="[0,2]">cos(pi x)</function></piecewiseFunction>
    </setup>
    <p name="p">$f.maxima|$f.minima|$g.maxima|$g.minima|$h.maxima|$h.minima</p>
expect: { showsOf: [{ name: p, shows: "|( 1, -1 )|( 0, 1 ), ( 2, 1 )|( 1, -1 )||( 1, -1 )" }] }
```

```yaml case
name: where pieces meet, within a piece, and not where an earlier piece is used
doenetML: |
    <setup>
      <piecewiseFunction name="f"><function domain="(1,Infinity)">(x-2)^2</function><function domain="(-Infinity,-1)">(x+2)^2</function><function>cos(pi x/2)</function></piecewiseFunction>
      <piecewiseFunction name="g"><function domain="(-1,1)">x^2</function><function domain="(0,Infinity)">(x-1)^2+1</function><function>(x+1)^2+1</function></piecewiseFunction>
      <piecewiseFunction name="h"><function domain="(-1,1)">x^2</function><function domain="(0,Infinity)">(x-2)^2+1</function><function>(x+2)^2+1</function></piecewiseFunction>
    </setup>
    <p name="p">$f.minimumLocations|$f.maxima|$g.minima|$g.maxima|$h.minima|$h.maxima</p>
expect: { showsOf: [{ name: p, shows: "-2, -1, 1, 2|( 0, 1 )|( 0, 0 )||( -2, 1 ), ( 0, 0 ), ( 2, 1 )|( -1, 2 ), ( 1, 2 )" }] }
```

```yaml case
name: single numbers and gaps, and the global extrema
doenetML: |
    <graph>
      <piecewiseFunction name="f"><function domain="[1,1]">x</function><function domain="[2,2]">x^2/10</function><function domain="(1,3)">x^3/100</function></piecewiseFunction>
      <piecewiseFunction name="g" domain="(-5,5)"><function domain="(-1,0.1)">3</function><function domain="(3,4)">1/x-1</function><function domain="(4,5)">1/x-1</function><function domain="(-6,Infinity)">-2-(x+4)^2</function></piecewiseFunction>
      <piecewiseFunction name="h" domain="(-10,10]" variables="u"><function domain="(0,Infinity)" variables="q">q</function><function domain="(-Infinity,0)" variables="y">2-y</function></piecewiseFunction>
    </graph>
    <p name="v">$$f(1) $$f(1.5) $$f(2) $$f(2.5)|$$g(-4) $$g(-1) $$g(0) $$g(0.1) $$g(3) $$g(3.5) $$g(4) $$g(4.5)</p>
    <p name="p">$f.maxima|$f.minima|$f.globalMaximum|$f.globalInfimum</p>
    <p name="q">$g.maxima|$g.minima|$g.globalMinimum|$g.globalMaximum[2]|$g.globalSupremum[2]</p>
    <p name="r">$h.globalInfimum|$h.globalSupremum</p>
expect:
    showsOf:
        - { name: v, shows: "1 0.0338 0.4 0.156|-2 -11 3 -18.81 -51 -0.714 -66 -0.778" }
        - { name: p, shows: "( 2, 0.4 )||( 1, 1 )|( 1, 0.01 )" }
        - { name: q, shows: "( -4, -2 )|( -1, -11 ), ( 3, -51 ), ( 4, -66 )|( 4, -66 )|3|3" }
        - { name: r, shows: "( 0, 0 )|( -10, 12 )" }
    renders:
        f: { extent: [1, 3], passesThrough: [[0, null], [2.5, 0.156], [4, null]] }
        g: { extent: [-5, 5], passesThrough: [[-5.5, null], [-4, -2], [5.5, null]] }
```

```yaml case
name: a piece's extrema are its formula's, minima and maxima as exact as each other
doenetML: |
    <setup><piecewiseFunction name="f" displayDigits="8"><function domain="(-20,20)">(x+8)(x-8)/((x-2)(x+4)(x-5.1)^2)</function></piecewiseFunction></setup>
    <p name="p">$f.minimumLocations|$f.maximumLocations</p>
expect: { showsOf: [{ name: p, shows: "-2.282056|-11.681168, 3.2319992, 9.7312243" }] }
```

```yaml case
principle: function.global-extrema
name: the global extrema of pieces that go on without end
doenetML: |
    <setup><piecewiseFunction name="f"><function domain="(-infinity,0)">0</function><function>1</function></piecewiseFunction><piecewiseFunction name="g"><function domain="(-infinity,0)">x^3</function><function domain="[0,2]">x</function></piecewiseFunction></setup>
    <p name="p">$f.globalMinimum[2] $f.globalMaximum[2]</p><p name="q">$g.globalMinimum[2]|$g.globalMaximum|$g.globalInfimum|$g.globalSupremum</p>
expect:
    showsOf: [{ name: p, shows: "0 1" }, { name: q, shows: '＿|(2, 2)|(-\infty, -\infty)|(2, 2)' }]
expectedFailures:
    js:
        ref: "#5269"
        reason: "a number from a search over a range"
        fails:
            - "after the load: q shows"
    cells:
        ref: "#5269"
        reason: "a number from a search over a range"
        fails:
            - "after the load: q shows"
```

## Children that are no piece

### piecewiseFunction.not-a-piece: a child that isn't a function is a warning at it, and the others make the function

**Statement.** A child that isn't a function, a `<label>` aside (INHERITANCE-1.9), such as a
`<math>`, is no piece: it is left out, with a warning at it (DIAGNOSTICS-2.1).

```yaml case
principle: DIAGNOSTICS-2.1
name: a math among the pieces
doenetML: |
    <setup><piecewiseFunction name="f"><math>x^2</math><function domain="(0,1)">x</function><function>2</function></piecewiseFunction></setup>
    <p name="p">$$f(0.5) $$f(3)</p>
expect:
    showsOf: [{ name: p, shows: "0.5 2" }]
    diagnostics: [{ level: warning, marks: "<math>x^2</math>" }]
expectedFailures:
    js:
        ref: "#5211"
        reason: "the warning is at the piecewiseFunction, and again at each evaluation"
        fails:
            - 'after the load: no warning at "<math>x^2</math>"'
            - 'after the load: unexpected warning doenet-w0107 at "<piecewiseFunction name=\"f\"><math>x^2</math><function domain=\"(0,1)\">x</function><function>2</function></piecewiseFunction>"'
            - 'after the load: unexpected warning doenet-w0107 at "$$f(0.5)"'
            - 'after the load: unexpected warning doenet-w0107 at "$$f(3)"'
    cells:
        ref: "#5211"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<math>x^2</math>"'
```

## Open items

- **What a piecewiseFunction with no piece that holds a number shows**, and one whose pieces of one
  formula hold every number together, none of them alone: not stated. For the first the JavaScript core shows an empty
  brace, the cells core a blank; for the second both cores show `x if x ∈ R`.
- **The extrema of pieces made through points**: not stated (#5230). With a second piece neither core finds a
  maximum of `<function domain="(1,3)" maxima="(2,5)"/>` at `(2,5)`; with that piece alone the cells
  core does.
- **`variable` written on a `<function>` made from a piecewiseFunction**: not stated (#5231). The JavaScript core
  evaluates it as the piecewiseFunction; on the cells core `$$g(2)` shows its cases, or its formula.
- **The numbers a nested piecewiseFunction with an empty piece, `domain="(9,8)"`, holds**: not stated.
  With another piece on `(0,1)`, the JavaScript core leaves the empty one out, and the cells core holds
  the gap up to it too; with no other piece the first holds every number, the second none.
- **`$f.formula`**: not stated. The JavaScript core gives a blank; the cells core its cases.
- **How pieces with one formula share a line when a piece whose domain has a letter for an end is
  among them, or between them**: not stated. The JavaScript core joins a piece with a letter only to
  the line just before it, and joins no piece to a line that comes before a line with a letter; the
  cells core leaves out a piece with a letter.
- **Whether the piecewiseFunction's own `domain` should be written among its cases**: neither core
  writes it (piecewiseFunction.shown); #368 asks for it.
- **The line of a piece that is a piecewiseFunction itself**: not stated. The JavaScript core shows
  `＿` on it; the cells core a blank for the whole.
- **Pieces with several inputs or outputs**: not stated (#439).
