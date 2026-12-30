# `<m>`

What an `<m>` does: it typesets the LaTeX written in it, inline, in the line of text around it. What
it holds is LaTeX: it computes nothing, but a reference, a value or an input written in it puts its
value in the LaTeX. This is a tag spec ([README](README.md)): each statement has an id from what it
says, `m.latex`, `m.block-tags`, `m.answer`, `m.values`, `m.inputs` or `m.as-value`, and under it the cases
that check it, run on the JavaScript core and the cells core.

A result reads as the principle cases do: `shows` reads an `<m>` as text from its LaTeX
(`docs/principles/README.md`): `\times` and `\cdot` read as spaces, `\left` and `\right` are
dropped, and a blank is `＿`; other commands stay as written. The LaTeX itself is read through
`$m.latex`. A list in an `<m>` is LISTS'; a `<shortDescription>`'s own rules are the
`<shortDescription>` spec's, and how an embedded input is named for a screen reader is
DIAGNOSTICS-1.3's; the text style of an `<m>` is INHERITANCE-1.5's; how a
viewer draws an embedded input is its renderer's, which no case reads.

## LaTeX

### m.latex: an `<m>` draws the LaTeX written in it, and `$m.latex` is that LaTeX

**Statement.** An `<m>` draws the LaTeX written in it as written: its commands (`\times`,
`\cdot`, `\frac`, `\%`, `\approx`, `\mathrm`, `\left(` `\right)`, `\text{}`, `\{ \}`), and
its commas, which in an `<m>` are LaTeX, not lists (`<intComma>` included). `$m.latex` is the LaTeX
it draws, and `$m.text` its text, for LaTeX that reads as a math. What `$m.text` is for LaTeX that
doesn't read as a math is open. `$m.latex` can be set, by an action or an input bound to it, where the `<m>`
holds only LaTeX written in it, or nothing; where it holds a reference or an input beside LaTeX, it can't.
Whether that of an `<m>` holding one reference alone, or of an `<me>`, can be set isn't stated.

```yaml case
name: an m draws its LaTeX commands and commas as written
doenetML: <p><m>3 \times 4 \cdot 5 \div 2</m>, <m>\frac{1}{2} \approx 0.5</m>, <m>50\% \mathrm{kg}</m>, <m>\left(x\right) \text{ cm}</m>, <m>\{1, 2\} + \tfrac{1}{4}</m>, <m>1,000 + (1,2)</m>, <m><intComma>25236501.35</intComma></m></p>
expect: { shows: "3 4 5 \\div 2, \\frac{1}{2} \\approx 0.5, 50\\% \\mathrm{kg}, (x) \\text{ cm}, \\{1, 2\\} + \\tfrac{1}{4}, 1,000 + (1,2), 25,236,501.35" }
```

```yaml case
name: latex is the LaTeX drawn, and text its text
doenetML: <m name="a">\frac{1}{2} \cdot 50\%</m><m name="b">x^2+y</m><p>{$a.latex} {$b.latex} {$b.text}</p>
expect: { shows: "\\frac{1}{2} 50\\% x^2+y {\\frac{1}{2} \\cdot 50\\%} {x^2+y} {x² + y}" }
```

```yaml case
name: an escaped ampersand is drawn as written
doenetML: <m name="a">a \& b</m><p>{$a.latex}</p>
expect: { shows: "a \\& b {a \\& b}" }
expectedFailures:
    js:
        ref: "#5599"
        reason: "it becomes an alignment mark"
        fails:
            - 'after the load: shows'
```

```yaml case
name: the text of an m and of an md writes numbers in subscripts and superscripts in Unicode, as a math's does
doenetML: |
    <p><m name="a">2x_1y_{23}+z_{456}-a_{7+8-90}</m></p>
    <p><m name="b">2x^1y^{23}+z^{456}-a^{7+8-90}</m></p>
    <p>{$a.text} {$b.text}</p>
    <md name="d"><mrow>2x_1y_{23}</mrow><mrow>z^{456}-a^{7+8-90}</mrow></md>
    <p>{$d.text}</p>
expect: { shows: "2x_1y_{23}+z_{456}-a_{7+8-90} 2x^1y^{23}+z^{456}-a^{7+8-90} {2 x₁ y₂₃ + z₄₅₆ - a₇₊₈₋₉₀} {2 x¹ y²³ + z⁴⁵⁶ - a⁷⁺⁸⁻⁹⁰} \\notag 2x_1y_{23}\\\\\\notag z^{456}-a^{7+8-90} {2 x₁ y₂₃\\\\\nz⁴⁵⁶ - a⁷⁺⁸⁻⁹⁰}" }
```

```yaml case
name: the text of an m or an md holds a blank for an empty input and the text of what is typed, and its math the value
principle: [m.latex, m.inputs, m.as-value]
doenetML: |
    <p name="a"><m name="m">x = <textInput name="ti"/> + 3</m></p><p name="b">$m.text|$m.math</p><md name="d"><mrow>q \amp = \sin(x)</mrow><mrow>w \amp = <textInput name="tj"/></mrow></md>
    <p name="c">$d.latex</p><p name="e">$d.text</p><p name="f"><m name="n">x = <mathInput name="mi"/></m></p><p name="g">$n.latex|$n.text|$n.math</p>
expect:
    showsOf:
        - { name: b, shows: "x = ＿ + 3|x = ＿ + 3" }
        - { name: c, shows: '\notag q \amp = \sin(x)\\\notag w \amp = \underline{\hspace{2em}}' }
        - { name: e, shows: 'q = sin(x)\\ w = ＿' }
steps:
    - { do: typeText, name: tj, value: "5", expect: { showsOf: [{ name: c, shows: '\notag q \amp = \sin(x)\\\notag w \amp = 5' }, { name: e, shows: 'q = sin(x)\\ w = 5' }] } }
    - { do: typeMath, name: mi, value: "\\sqrt{2}", expect: { showsOf: [{ name: g, shows: 'x = \sqrt{2}|x = sqrt(2)|x = \sqrt{2}' }] } }
```

```yaml case
# Pinning: no principle decides whether an m's latex can be set. Both cores do this.
name: an m that holds only its own LaTeX, or nothing, has it set by an action or a bound input, through a reload, and one that holds a reference doesn't
doenetML: |
    <math name="k">3</math><m name="m"/><m name="n">x</m><m name="w">y $k</m><updateValue name="u" target="$m.latex" newValue="\frac{1}{2}"/><updateValue name="z" target="$w.latex" newValue="q"/><textInput name="b" bindValueTo="$n.latex"/>
    <p name="p">$m.latex|$n.latex|$w.latex</p>
expect: { showsOf: [{ name: p, shows: "|x|y 3" }], diagnostics: [{ level: error, marks: '<updateValue name="z" target="$w.latex" newValue="q"/>' }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: '\frac{1}{2}|x|y 3' }] } }
    - { do: typeText, name: b, value: "z^2", expect: { showsOf: [{ name: p, shows: '\frac{1}{2}|z^2|y 3' }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: '\frac{1}{2}|z^2|y 3' }] } }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error at an action that can never act"
        fails:
            - 'no error at "<updateValue name=\"z\" target=\"$w.latex\" newValue=\"q\"/>"'
    cells:
        ref: "#4120, #5859"
        reason: "a warning at an action that can never act; what an action gave the empty m is lost on a reload"
        fails:
            - 'no error at "<updateValue name=\"z\" target=\"$w.latex\" newValue=\"q\"/>"'
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"z\" target=\"$w.latex\" newValue=\"q\"/>"'
            - "after step 3 (reload): p shows"
```

### m.block-tags: a block tag in typeset math isn't drawn, with a warning

**Statement.** Inside typeset math (an `<m>`, an `<me>`, or an `<mrow>` of an `<md>`), only what can
be written in LaTeX is drawn (DIAGNOSTICS-2.1), besides the inputs `m.inputs` states. A block tag
written there, such as a `<p>` or a `<section>`, isn't drawn, and there is a warning at it
(DIAGNOSTICS-2.1), one for each. A paragraph can't be typeset inside
LaTeX.

```yaml case
name: a block tag in an m, an me or an md's row isn't drawn, with a warning at it
doenetML: <p>a <m>x <p>y</p></m> b</p><p><m>z <section><p>w</p></section></m></p><me>x <p>y</p></me><md><mrow>x <p>y</p></mrow></md>
expect:
    shows: "a x bzx\\notag x"
    diagnostics:
        - { level: warning, marks: <p>y</p> }
        - { level: warning, marks: <section><p>w</p></section> }
        - { level: warning, marks: <p>y</p> }
        - { level: warning, marks: <p>y</p> }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<p>y</p>"'
            - 'after the load: no warning at "<section><p>w</p></section>"'
            - 'after the load: unexpected warning doenet-w0107 at "<m>x <p>y</p></m>"'
            - 'after the load: unexpected warning doenet-w0107 at "<m>z <section><p>w</p></section></m>"'
            - 'after the load: unexpected warning doenet-w0107 at "<me>x <p>y</p></me>"'
            - 'after the load: unexpected warning doenet-w0107 at "<mrow>x <p>y</p></mrow>"'
    cells:
        ref: "#4304"
        reason: "a block tag in typeset math is drawn as text in it, with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<p>y</p>"'
            - 'after the load: no warning at "<section><p>w</p></section>"'
```

### m.answer: an `<answer>` in typeset math isn't drawn, with a warning

**Statement.** An `<answer>` written inside typeset math (an `<m>`, an `<me>`, or an `<mrow>` of an
`<md>`) isn't drawn, nor any input it holds or makes, and there is a warning (DIAGNOSTICS-2.1) at
the `<answer>`, as for a block tag (`m.block-tags`): an answer can't be typeset inside LaTeX. The
warning suggests what works: the input written in the math, naming the answer with `forAnswer`, and
the `<answer>` outside the math, comparing that input in a `<when>`. That input is drawn in the math
(`m.inputs`), and shows the answer's correctness once it is submitted:

```xml
<m>x = <mathInput name="mi" forAnswer="$ans"/> + 3</m>
<answer name="ans"><award><when>$mi = 5</when></award></answer>
```

```yaml case
name: an answer in an m, an me or an md's row isn't drawn, with a warning at it
doenetML: <p>a <m>x = <answer>5</answer></m> b</p><p><m>y = <answer><mathInput/><award>5</award></answer></m></p><me>z = <answer>1</answer></me><md><mrow>w = <answer>2</answer></mrow></md>
expect:
    shows: "a x = by =z =\\notag w ="
    diagnostics:
        - { level: warning, marks: <answer>5</answer>, quotes: ["<answer>", forAnswer] }
        - { level: warning, marks: <answer><mathInput/><award>5</award></answer>, quotes: ["<answer>", forAnswer] }
        - { level: warning, marks: <answer>1</answer>, quotes: ["<answer>", forAnswer] }
        - { level: warning, marks: <answer>2</answer>, quotes: ["<answer>", forAnswer] }
expectedFailures:
    js:
        ref: "#4412"
        reason: "nothing of the answer is drawn, but there is no warning"
        fails:
            - 'after the load: no warning at "<answer>5</answer>" quoting ["<answer>","forAnswer"]'
            - 'after the load: no warning at "<answer><mathInput/><award>5</award></answer>" quoting ["<answer>","forAnswer"]'
            - 'after the load: no warning at "<answer>1</answer>" quoting ["<answer>","forAnswer"]'
            - 'after the load: no warning at "<answer>2</answer>" quoting ["<answer>","forAnswer"]'
    cells:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<answer>5</answer>" quoting ["<answer>","forAnswer"]'
            - 'after the load: no warning at "<answer><mathInput/><award>5</award></answer>" quoting ["<answer>","forAnswer"]'
            - 'after the load: no warning at "<answer>1</answer>" quoting ["<answer>","forAnswer"]'
            - 'after the load: no warning at "<answer>2</answer>" quoting ["<answer>","forAnswer"]'
            - 'after the load: unexpected warning cells-answer-in-math at "<m>x = <answer>5</answer></m>"'
            - 'after the load: unexpected warning cells-answer-in-math at "<m>y = <answer><mathInput/><award>5</award></answer></m>"'
            - 'after the load: unexpected warning cells-answer-in-math at "<me>z = <answer>1</answer></me>"'
            - 'after the load: unexpected warning cells-answer-in-math at "<mrow>w = <answer>2</answer></mrow>"'
```

```yaml case
name: an input in an m answered by an answer outside it with forAnswer is drawn in the math and shows its correctness
doenetML: |
    <m>x = <mathInput name="mi" forAnswer="$ans"/> + 3</m>
    <answer name="ans"><award><when>$mi = 5</when></award></answer>
    <p>$ans.creditAchieved</p>
expect:
    shows: "x = ＿ + 3 [answer] 0"
    renders:
        mi: { correctness: none }
        ans: { checkWork: { state: unsubmitted } }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "x = 5 + 3 [answer] 0" } }
    - do: submit
      name: ans
      expect:
          shows: "x = 5 + 3 [answer] 1"
          renders:
              mi: { correctness: correct }
              ans: { checkWork: { state: correct } }
    - { do: typeMath, name: mi, value: "4", expect: { shows: "x = 4 + 3 [answer] 1" } }
    - do: submit
      name: ans
      expect:
          shows: "x = 4 + 3 [answer] 0"
          renders:
              mi: { correctness: incorrect }
              ans: { checkWork: { state: incorrect } }
```

## Values

### m.values: a reference, a value or a text written in an `<m>` puts its value in the LaTeX

**Statement.** A reference in an `<m>` puts the value it names in the LaTeX, and follows it as it
changes; two written side by side are typeset side by side. A referenced input that is empty puts a
blank in. A `<math>` or a `<number>` written in it puts its value, typeset; a `<boolean>` its `true`
or `false`; a `<point>` its coordinates as a tuple; a `<function>` its formula; a `<text>` its
characters, raw, as if written there (#3250, VALUES-2.7).

```yaml case
name: a reference puts its value in, and follows it
doenetML: <number name="n">3</number><mathInput name="mi" prefill="y"/><m name="a">x = $n + $mi^2</m>
expect: { shows: "3 [y] x = 3 + y ^2" }
steps:
    - { do: typeMath, name: mi, value: "z", expect: { shows: "3 [z] x = 3 + z ^2" } }
```

```yaml case
name: two references side by side are typeset side by side
doenetML: |
    <math name="b">beta</math><math name="s">s</math><m name="a">$b$s</m><me name="e">$b$s</me><md name="d"><mrow>$b$s</mrow></md>
    <setup><text name="al" extend="$a.latex"/><text name="el" extend="$e.latex"/><text name="dl" extend="$d.latex"/></setup>
expect:
    shows: "\\beta s \\beta s \\beta s \\notag \\beta s"
    references:
        - { ref: $al, value: "\\beta s" }
        - { ref: $a.text, value: β s }
        - { ref: $el, value: "\\beta s" }
        - { ref: $e.text, value: β s }
        - { ref: $dl, value: "\\notag \\beta s" }
        - { ref: $d.text, value: β s }
```

```yaml case
name: a point puts its coordinates in, and a function its formula
doenetML: <setup><point name="P">(1,2)</point><function name="f">x^2+1</function></setup><m>A = $P, f = $f</m>
expect: { shows: "A = ( 1, 2 ), f = x^{2} + 1" }
```

```yaml case
name: a referenced empty input puts a blank in
doenetML: <mathInput name="mi"/><m>x = $mi</m>
expect: { shows: "[] x = ＿" }
```

```yaml case
name: a math and a number written in it are typeset
doenetML: <m>x = <number>3</number> + <math>y^2</math></m>
expect: { shows: "x = 3 + y^{2}" }
```

```yaml case
name: a boolean and a text written in it go in as their values
doenetML: <m>a <boolean>true</boolean> <text>hi</text> <text>\beta</text></m>
expect: { shows: "a true hi \\beta" }
```

## Inputs

### m.inputs: an input written in an `<m>` is a blank until filled, then its value

**Statement.** A `<mathInput>` or a `<textInput>` written in an `<m>` is drawn in the math (how a
`<choiceInput>` is drawn is open): while it is empty, the LaTeX has a blank in its place, and once
it is filled, its value; cleared, it is a blank again. An inline `<choiceInput>` puts a blank in the LaTeX
until a choice is chosen, and then that choice. `$m.latex` holds the value of each input and
reference in it. An `<m>` is a value (VALUES-1.5), so a hidden input or math written in it still
takes part in it (INHERITANCE-1.12): a filled hidden input's value goes in, and an empty one leaves
a blank, with no box drawn for it. A `<shortDescription>` in the input changes nothing drawn.

```yaml case
name: an empty input is a blank, a filled one its value, and cleared a blank again
doenetML: <m name="a">x = <mathInput name="mi"><shortDescription>value of x</shortDescription></mathInput></m>
expect: { shows: "x = ＿" }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "x = 5" } }
    - { do: typeMath, name: mi, value: "", expect: { shows: "x = ＿" } }
```

```yaml case
name: an input is drawn in the math, empty or filled, and a hidden one isn't
doenetML: <m name="a">x = <mathInput name="mi"/> + <textInput/></m><m name="b">y = <textInput hide prefill="abc"/></m><m name="c">z</m><md name="d"><mrow>a + <mathInput/></mrow><mrow>b</mrow></md>
expect: { renders: { a: { inputsDrawn: 2 }, b: { inputsDrawn: 0 }, c: { inputsDrawn: 0 }, d: { inputsDrawn: 1 } } }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { renders: { a: { inputsDrawn: 2 } } } }
```

```yaml case
name: the latex holds the blank, then the value
doenetML: <m name="a">x = <mathInput name="mi"/></m><p>{$a.latex}</p>
expect: { shows: "x = ＿ {x = \\underline{\\hspace{2em}}}" }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "x = 5 {x = 5}" } }
```

```yaml case
# Pinning: both cores agree. How the choice input is drawn in the math is open.
name: an inline choice input is a blank until a choice is chosen, then that choice
doenetML: |
    <m name="a">x = <choiceInput inline name="c"><shortDescription>x</shortDescription><choice>1</choice><choice>2</choice></choiceInput></m>
    <m name="b">y = <choiceInput inline preselectChoice="2"><shortDescription>y</shortDescription><choice>1</choice><choice>2</choice></choiceInput></m>
    <p name="p">{$a.latex} {$b.latex} {$b.text}</p>
expect: { showsOf: [{ name: p, shows: '{x = \underline{\hspace{2em}}} {y = 2} {y = 2}' }] }
steps:
    - { do: choose, name: c, index: 1, expect: { showsOf: [{ name: p, shows: "{x = 1} {y = 2} {y = 2}" }] } }
```

```yaml case
name: the latex holds a reference's value and a prefilled input's value
doenetML: <number name="n">3</number><m name="a">x = $n</m><m name="b">y = <textInput name="ti" prefill="abc"/></m><p>{$a.latex} {$b.latex}</p>
expect: { shows: "3 x = 3 y = abc {x = 3} {y = abc}" }
```

```yaml case
name: an empty text input is a blank too
doenetML: <m>x = <textInput/> + 3</m>
expect: { shows: "x = ＿ + 3" }
```

```yaml case
name: a filled text input goes in as its text
doenetML: <m>y = <textInput name="ti"/></m><m name="b">x = <textInput name="tb"/> + 3</m><p>{$b.latex}</p>
expect: { shows: "y = ＿x = ＿ + 3 {x = \\underline{\\hspace{2em}} + 3}" }
steps:
    - { do: typeText, name: ti, value: "abc", expect: { shows: "y = abcx = ＿ + 3 {x = \\underline{\\hspace{2em}} + 3}" } }
    - { do: typeText, name: tb, value: "y^2", expect: { shows: "y = abcx = y^2 + 3 {x = y^2 + 3}" } }
```

```yaml case
name: LaTeX typed into an input goes into the math as LaTeX
doenetML: <m name="a">x = <mathInput name="mi"/></m><p>{$a.latex}</p>
expect: { shows: "x = ＿ {x = \\underline{\\hspace{2em}}}" }
steps:
    - { do: typeMath, name: mi, value: "\\sqrt{2}", expect: { shows: "x = \\sqrt{2} {x = \\sqrt{2}}" } }
```

```yaml case
name: a hidden input's or math's value still goes in
doenetML: <m>x = <mathInput hide prefill="2"/> + <math hide>y</math></m>
expect: { shows: "x = 2 + y" }
```

```yaml case
name: an empty hidden input is a blank
doenetML: <m>x = <mathInput hide/></m>
expect: { shows: "x = ＿" }
expectedFailures:
    js:
        ref: "#4308"
        reason: "an empty hidden input leaves nothing, not a blank"
        fails:
            - "after the load: shows"
```

## As a value

### m.as-value: an `<m>` read as a math or a text is its math, and an input bound to it writes back

**Statement.** An `<m>` read where a math is read is its math, as in a `<math>` (LISTS): `$m` in a
`<math>` is the math of its LaTeX. An input bound to an `<m>` shows that math, and what is typed
writes back to the `<m>` (REFERENCES-1.4). An `<m>` or an `<me>` read as a text (`<text>$m</text>`)
is the text of its math, as `$m.text` is (`x² + y`), not its LaTeX.

```yaml case
name: an m read as a math is its math
doenetML: <m name="m">x^2+y</m><math name="b">$m + 1</math>
expect: { shows: "x^2+y x^{2} + y + 1" }
```

```yaml case
name: an m with an empty input read as a math has a blank in it
doenetML: <m name="a">x = <mathInput/> + 3</m><math>$a</math>
expect: { shows: "x = ＿ + 3 x = ＿ + 3" }
```

```yaml case
name: an input bound to an m writes back to it
doenetML: <m name="m">x^2+y</m><mathInput name="mi">$m</mathInput>
expect: { shows: "x^2+y [x^{2} + y]" }
steps:
    - { do: typeMath, name: mi, value: "x^2 y", expect: { shows: "x^{2} y [x^2 y]" } }
```

```yaml case
name: an m or an me read as a text is the text of its math, not its LaTeX
doenetML: <m name="m">x^2+y</m><m name="n">\frac{1}{2}</m><me name="e">x^2</me><p><text>$m</text>; <text>$n</text>; <text>$e</text>; <text>a $m b</text></p>
expect: { shows: "x^2+y\\frac{1}{2}x^2x² + y; 1/2; x²; a x² + y b" }
```

## Open

These are not decided, so no case pins them:
- **`$m.text` for LaTeX that doesn't read as a math** (`\approx`, a chain of `\div`): `text` is
  pinned only for LaTeX that reads as a math.
- **A `<choiceInput>` inside an `<m>`**: how it is drawn in the math, and what one that isn't `inline`
  gives. On the JavaScript core that one isn't shown, with a warning at it (`doenet-w0125`); on the
  cells core it is a blank, with no diagnostic.
