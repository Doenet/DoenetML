# `<extractMath>`

What an `<extractMath>` makes: a part of a math, as its `type` names. This is a tag spec
([README](README.md)): each statement has an id from what it says, and under it the cases that
check it, run on the JavaScript core and the cells core.

## The parts

### extractMath.parts: the operands, the number of them, a function and its arguments

**Statement.** `type` names the part, in any case (NAMES-1.1):

- `numOperands`: how many operands the math's outermost operator has (`1` for a function applied
  to an argument);
- `operand`: the operand `operandNumber` names, counting from 1 (for a function applied to an
  argument, the whole application);
- `recursiveOperands`: the operands of the math, and of each of them that is built with an
  operator, whichever, down to the parts that aren't, as a list, in order (the operands of `a+b/c`
  are `a`, `b` and `c`); a function applied to an argument is one operand;
- `function`: the function of a function applied to an argument;
- `functionArgument`: its argument `argumentNumber` names, or, without one, all of them, a tuple
  of several.

A part that isn't there (an operand past the last, the function of what isn't a function applied,
an argument past the last) is a blank, `＿`. The part follows the math and `operandNumber` and
`argumentNumber`, as they change.

```yaml case
name: the parts of a sum of functions applied and a product
doenetML: |
    <math name="expr" functionSymbols="f g">f(x)+g(y,z)+h(q)</math>
    <p name="p1"><extractMath type="numOperands">$expr</extractMath>|<extractMath type="Operand" name="operand1" operandNumber="1">$expr</extractMath>|<extractMath type="Operand" name="operand2" operandNumber="2">$expr</extractMath>|<extractMath type="Operand" name="operand3" operandNumber="3">$expr</extractMath>|<extractMath type="Operand" operandNumber="4">$expr</extractMath>|<extractMath type="recursiveOperands">$expr</extractMath></p>
    <p name="p2"><extractMath type="function">$operand1</extractMath>|<extractMath type="function">$operand2</extractMath>|<extractMath type="function">$operand3</extractMath></p>
    <p name="p3"><extractMath type="functionArgument">$operand1</extractMath>|<extractMath type="functionArgument" argumentNumber="1">$operand1</extractMath>|<extractMath type="functionArgument" argumentNumber="2">$operand1</extractMath>|<extractMath type="functionArgument">$operand2</extractMath>|<extractMath type="functionArgument" argumentNumber="1">$operand2</extractMath>|<extractMath type="functionArgument" argumentNumber="2">$operand2</extractMath>|<extractMath type="functionArgument" argumentNumber="3">$operand2</extractMath>|<extractMath type="functionArgument">$operand3</extractMath></p>
    <p name="p4"><extractMath type="numOperands">$operand1</extractMath>|<extractMath type="operand" operandNumber="1">$operand1</extractMath></p>
expect:
    showsOf:
        - { name: p1, shows: "3|f(x)|g( y, z )|h q|＿|f(x), g( y, z ), h, q" }
        - { name: p2, shows: "f|g|＿" }
        - { name: p3, shows: "x|x|＿|( y, z )|y|z|＿|＿" }
        - { name: p4, shows: "1|f(x)" }
```

```yaml case
name: the parts follow operandNumber and argumentNumber
doenetML: |
    <math name="expr" functionSymbols="f g">f(x)+g(y,z)+h(q)</math>
    <mathInput name="nOperand" prefill="1"/><mathInput name="nArgument" prefill="1"/>
    <p name="p"><extractMath type="operand" operandNumber="$nOperand" name="operandN">$expr</extractMath>|<extractMath type="function">$operandN</extractMath>|<extractMath type="functionArgument" argumentNumber="$nArgument">$operandN</extractMath></p>
expect: { showsOf: [{ name: p, shows: "f(x)|f|x" }], diagnostics: [{ level: info, marks: 'operandNumber="$nOperand"' }, { level: info, marks: 'argumentNumber="$nArgument"' }] }
steps:
    - { do: typeMath, name: nArgument, value: "2", expect: { showsOf: [{ name: p, shows: "f(x)|f|＿" }] } }
    - { do: typeMath, name: nOperand, value: "2", expect: { showsOf: [{ name: p, shows: "g( y, z )|g|z" }] } }
    - { do: typeMath, name: nArgument, value: "3", expect: { showsOf: [{ name: p, shows: "g( y, z )|g|＿" }] } }
    - { do: typeMath, name: nArgument, value: "1", expect: { showsOf: [{ name: p, shows: "g( y, z )|g|y" }] } }
    - { do: typeMath, name: nOperand, value: "3", expect: { showsOf: [{ name: p, shows: "h q|＿|＿" }] } }
    - { do: typeMath, name: nOperand, value: "4", expect: { showsOf: [{ name: p, shows: "＿|＿|＿" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "operandNumber=\"$nOperand\""'
            - 'no info at "argumentNumber=\"$nArgument\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "operandNumber=\"$nOperand\""'
            - 'no info at "argumentNumber=\"$nArgument\""'
```

```yaml case
name: all operands, down through every operator
doenetML: <p><extractMath type="recursiveOperands">a+b/c</extractMath>|<extractMath type="recursiveOperands">f(x)</extractMath>|<extractMath type="recursiveOperands">f(x)+a (g(y+z) + bc)/(d+e)</extractMath></p>
expect: { shows: "a, b, c|f(x)|f(x), a, g(y + z), b, c, d, e" }
```

### extractMath.operand-number: an operand needs `operandNumber`, an error without it

**Statement.** An extractMath with `type="operand"` and no `operandNumber` can't work: it is an error at
the tag, with an error box in its place (DIAGNOSTICS-2.1).

```yaml case
name: an operand with no operandNumber is an error at the tag
doenetML: <math name="expr">x+y</math><p><extractMath type="Operand">$expr</extractMath></p>
expect:
    shows: "x + y⟦⟧"
    diagnostics:
        - { level: error, marks: '<extractMath type="Operand">$expr</extractMath>' }
expectedFailures:
    js:
        ref: "#5235"
        reason: "a blank, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<extractMath type=\"Operand\">$expr</extractMath>"'
            - 'after the load: unexpected warning doenet-w0058 at "<extractMath type=\"Operand\">$expr</extractMath>"'
    cells:
        ref: "#5235"
        reason: "a blank, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<extractMath type=\"Operand\">$expr</extractMath>"'
            - 'after the load: unexpected warning doenet-w0058 at "<extractMath type=\"Operand\">$expr</extractMath>"'
```
