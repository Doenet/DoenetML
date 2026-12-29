# `<solveEquations>`

What a `<solveEquations>` does: it finds, numerically, the solutions of the equation in it. This is a
tag spec ([README](README.md)): each statement has an id from what it says, `solveEquations.solutions`,
and under it the cases that check it, run on the JavaScript core and the cells core.

It is one thing, not a list (LISTS-1.3, which checks it): an index after it names nothing, and its first solution is
`$s.solutions[1]`.

## Solutions

### solveEquations.solutions: `solutions` are the values of its variable that solve the equation, in increasing order

**Statement.** A `<solveEquations>` holds an equation in one variable, `x` unless `variables` names
another. `$s.solutions` are its solutions between `minVar` and `maxVar`, from -10 to 10 when they aren't written,
the ends included, in increasing order, and `$s.numSolutions` is how many there are. The equation may call a function, or come from a math
or a math input. The solutions are found numerically, so they are near
the exact ones, not equal to them. One without a solution there has none, and
so has one whose solutions depend on another letter that has no value (`x^2-a=0`); where they don't
depend on it, they are found (`ab=0`, solved for `b`, has 0). It shows nothing itself.

```yaml case
name: the solutions of a polynomial, an exponential and a trigonometric equation, in increasing order
doenetML: |
    <p name="z">a<solveEquations name="a">x^2-1=0</solveEquations>b</p>
    <setup><solveEquations name="b">x-0.1exp(x)=0</solveEquations><solveEquations name="c">sin(10x)=x^3</solveEquations><solveEquations name="d">x^2+0.1x=0</solveEquations><solveEquations name="e">exp(-x)x^2=e^(-x)x</solveEquations></setup>
    <p name="p">$a.numSolutions: $a.solutions|$b.numSolutions: <list extend="$b.solutions" displayDigits="4"/>|$c.numSolutions: <list extend="$c.solutions" displayDigits="4"/>|$d.numSolutions: $d.solutions|$e.solutions[2]</p>
expect:
    showsOf:
        - { name: z, shows: ab }
        - { name: p, shows: "2: -1, 1|2: 0.1118, 3.577|7: -0.8705, -0.6571, -0.3111, 0, 0.3111, 0.6571, 0.8705|2: -0.1, 0|1" }
```

```yaml case
name: a solution where the two sides touch, or where a side ends, is found
doenetML: |
    <setup><solveEquations name="a">cos(pi x)=1</solveEquations><solveEquations name="b">cos(pi x)+1=0</solveEquations><solveEquations name="c">sqrt(x-pi)=0</solveEquations><solveEquations name="d">sqrt(pi^2-x^2)=0</solveEquations><solveEquations name="e">10000000000 sqrt(pi^2-x^2)=0</solveEquations><solveEquations name="f">0.00000000000000000001 sqrt(x^2-pi^2)=0</solveEquations></setup>
    <p name="p">$a.solutions|$b.solutions|$c.solutions|$d.solutions|$e.solutions|$f.solutions</p>
expect:
    showsOf: [{ name: p, shows: "-10, -8, -6, -4, -2, 0, 2, 4, 6, 8, 10|-9, -7, -5, -3, -1, 1, 3, 5, 7, 9|3.14|-3.14, 3.14|-3.14, 3.14|-3.14, 3.14" }]
```

```yaml case
name: two solutions close together are both found, and there is none where the sides come close and don't meet
doenetML: |
    <setup><solveEquations name="a">(x+0.03)(x+0.0301)=0</solveEquations><solveEquations name="b">(x+0.03)(x+0.0301)=-0.1</solveEquations><solveEquations name="c">43.241(x+4.52352)(x+4.52368)(x-8.58230)(x-8.58263)=0</solveEquations><solveEquations name="d">x^2-0.001x=0</solveEquations><solveEquations name="e">x^2+1=0</solveEquations></setup>
    <p name="p"><list extend="$a.solutions" displayDigits="4"/>|$b.numSolutions|<list extend="$c.solutions" displayDigits="6"/>|<list extend="$d.solutions" displayDigits="3"/>|$e.numSolutions</p>
expect:
    showsOf: [{ name: p, shows: "-0.0301, -0.03|0|-4.52368, -4.52352, 8.5823, 8.58263|0, 0.001|0" }]
```

```yaml case
name: the equation may call a function made from another
doenetML: |
    <setup><function name="f1">x</function><function name="f2">$$f1(x/2)</function><solveEquations name="s">$$f2(x) = 1</solveEquations></setup>
    <p name="p">$s.numSolutions|$s.solutions|$s.solutions[1]</p>
expect: { showsOf: [{ name: p, shows: "1|2|2" }] }
```

```yaml case
name: a letter without a value leaves an equation unsolved, unless the solution doesn't depend on it
doenetML: |
    <setup><solveEquations name="a">x^2-a=0</solveEquations><solveEquations name="b">a^2=4</solveEquations><solveEquations name="c" variables="b">ab=0</solveEquations></setup>
    <p name="p">$a.numSolutions|$b.numSolutions|$c.solutions</p>
expect: { showsOf: [{ name: p, shows: "0|0|0" }] }
expectedFailures:
    cells:
        ref: "#5509"
        reason: "no solution where one side is 0 whatever the letter is"
        fails:
            - 'after the load: p shows'
```

### solveEquations.settings: `variables`, `minVar` and `maxVar` say what is solved for, and between what

**Statement.** `variables` names the variable solved for, which may have a subscript, and `$s.variable` is it.
`minVar` and `maxVar` are the ends of the range the solutions are in. Each may come from an input, as
the equation may, and the solutions follow it.

```yaml case
name: the equation, the variable and the ends of the range follow inputs, through a reload
principle: SAVING-2.1
doenetML: |
    <mathInput name="v" prefill="x"/><mathInput name="lo" prefill="-10"/><mathInput name="hi" prefill="10"/><mathInput name="eq" prefill="x^2-1=0"/>
    <setup><solveEquations name="s" variables="$v" minVar="$lo" maxVar="$hi">$eq</solveEquations></setup>
    <p name="p">$s.variable|$s.numSolutions|<list extend="$s.solutions" displayDigits="4"/></p>
expect: { showsOf: [{ name: p, shows: "x|2|-1, 1" }], diagnostics: [{ level: info, marks: '<solveEquations name="s" variables="$v" minVar="$lo" maxVar="$hi">$eq</solveEquations>', code: doenet-w0057 }] }
steps:
    - { do: typeMath, name: eq, value: a^2=4, expect: { showsOf: [{ name: p, shows: "x|0|" }] } }
    - { do: typeMath, name: v, value: a, expect: { showsOf: [{ name: p, shows: "a|2|-2, 2" }] } }
    - { do: typeMath, name: lo, value: "0", expect: { showsOf: [{ name: p, shows: "a|1|2" }] } }
    - { do: typeMath, name: hi, value: "1", expect: { showsOf: [{ name: p, shows: "a|0|" }] } }
    - { do: typeMath, name: v, value: x_1, expect: {} }
    - { do: typeMath, name: eq, value: "x_1-0.1\\exp(x_1)=0", expect: { showsOf: [{ name: p, shows: "x_{1}|1|0.1118" }] } }
    - { do: typeMath, name: hi, value: "100", expect: { showsOf: [{ name: p, shows: "x_{1}|2|0.1118, 3.577" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "x_{1}|2|0.1118, 3.577" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<solveEquations name=\"s\" variables=\"$v\" minVar=\"$lo\" maxVar=\"$hi\">$eq</solveEquations>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<solveEquations name=\"s\" variables=\"$v\" minVar=\"$lo\" maxVar=\"$hi\">$eq</solveEquations>"'
```

```yaml case
name: a solution at an end of the range is one, and one past an end isn't
doenetML: |
    <setup><solveEquations name="a" minVar="0">x=0</solveEquations><solveEquations name="b" maxVar="-1">x=-1</solveEquations><solveEquations name="c" minVar="1">x=0</solveEquations><solveEquations name="d">x=50</solveEquations><solveEquations name="e" maxVar="100">x=50</solveEquations></setup>
    <p name="p">$a.solutions|$b.solutions|$c.numSolutions|$d.numSolutions|$e.solutions</p>
expect: { showsOf: [{ name: p, shows: "0|-1|0|0|50" }] }
```

### solveEquations.not-solvable: an equation that can't be evaluated is a warning at it, and has no solutions

**Statement.** An equation with something in it that has no numeric value, such as a subscript that
isn't a name, can't be solved: the tag has no solutions, with a warning at it, or an info where a
reader could enter it (DIAGNOSTICS-2.2); an empty tag has a warning too (DIAGNOSTICS-2.1). A letter
without a value is no reason for a warning, whether or not the equation has solutions
(solveEquations.solutions).

```yaml case
name: an equation that can't be evaluated is a warning at the tag, and one with a letter without a value isn't
principle: DIAGNOSTICS-2.2
doenetML: |
    <solveEquations name="s">x_(2t)=1</solveEquations><solveEquations name="t">x=t</solveEquations>
    <p name="p">$s.numSolutions|$t.numSolutions</p>
expect: { showsOf: [{ name: p, shows: "0|0" }], diagnostics: [{ level: warning, marks: '<solveEquations name="s">x_(2t)=1</solveEquations>', code: doenet-w0057 }] }
expectedFailures:
    cells:
        ref: "#5510"
        reason: "no warning"
        fails:
            - 'no warning at "<solveEquations name=\"s\">x_(2t)=1</solveEquations>"'
```

```yaml case
name: an empty tag has no solutions, with a warning at it
principle: DIAGNOSTICS-2.1
doenetML: <solveEquations name="u"/><p>$u.numSolutions</p>
expect: { shows: "0", diagnostics: [{ level: warning, marks: <solveEquations name="u"/> }] }
expectedFailures:
    js:
        ref: "#5558"
        reason: "no warning"
        fails:
            - 'no warning at "<solveEquations name=\"u\"/>"'
    cells:
        ref: "#5558"
        reason: "no warning"
        fails:
            - 'no warning at "<solveEquations name=\"u\"/>"'
```

## Open items

- **How many solutions it can miss**: it looks at `numDiscretizationPoints` places in the range, 100
  when not written, so it misses solutions between two of them; which it finds isn't stated.
- **A place where the sides change order without being equal** is given as a solution (#163).
- **An equation true everywhere** (`x=x`): what its solutions are isn't stated.
