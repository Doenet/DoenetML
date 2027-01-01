# `<math>`

What a `<math>` does: how its content is read into one mathematical expression, what `simplify`
and `expand` do to it, how it is shown (its display settings and what each does to a math), what
its properties are, and where it is drawn in a graph. This is a tag spec ([README](README.md)):
each statement has an id from what it says, `math.simplify`, and under it the cases that check it,
run on the JavaScript core and the cells core. The statements are grouped under headings that
carry no id. What every value shares is stated by the principles, and checked there, with maths
among their cases; a statement here names the principle:

- a math is one value, and several values are a `<list>` (LISTS-1.7);
- a reference read in its content acts as its value written there (VALUES-1.1), and what is
  written inside it is part of its value (VALUES-1.5);
- a reference to one thing that isn't there is a blank, `＿` (VALUES-1.2), and `valueOnBlank`
  (VALUES-2.5);
- display settings travel with the value and pass down from containers (INHERITANCE-1.8,
  VALUES-2.1), and a math whose whole content is one value, a reference or a math or number written
  there, takes its display settings and its `unordered` unless it writes its own (VALUES-2.1);
- a property is a new value (PROPERTIES-1.1), and a change to it changes the math
  (PROPERTIES-1.2);
- an extend follows the source's definition, and an attribute written on it replaces the
  source's (REFERENCES-2.4, REFERENCES-1.5), and a copy of a property holds its value
  (COPIES-1.5);
- an input bound to a math shows it and changes it (INTERACTION-1.1), to a tuple of another size
  too (INTERACTION-1.6's exceptions), back through a formula (INTERACTION-1.3), or snaps back
  (INTERACTION-2.2);
- an index reaches an entry of its value (NAMES-1.3).

A result reads as the principle cases do: `shows` is what the document shows, a math showing the
LaTeX it is typeset from, read as text (`\frac{x}{y}`, `x^{2}`; `\cdot` and spacing are dropped,
and whitespace isn't compared). A reference check is a reference's exact `value`: a math compared
as math, so `1 + 1` equals `2`, a tuple equals a vector, and `-0` equals `0`. What `simplify`,
`expand` and the display settings do is checked by what is shown, and a value by a reference.

## The expression

### math.content: a math's content is one expression, kept as written

**Statement.** The content of a `<math>` is read as one mathematical expression (LISTS-1.7), in
text notation unless `format` says otherwise (math.format, math.notation). Its value is the
expression as written: nothing is combined, reordered or evaluated unless `simplify` or `expand`
asks for it (math.simplify, math.expand), so `<math>1+1</math>` is `1 + 1`, and `<math>2 3 4</math>`
the product `2 · 3 · 4`. A `<math>` or a reference written in the content is one operand, as if
in parentheses: `<math>3<math>x+1</math>+5</math>` is `3 (x + 1) + 5` (VALUES-1.1, VALUES-1.5). A
`<group>` is read as its content, as if the group weren't there, whether written there, by a
reference or by an extend: with `<math>x</math>` and `<math>y</math>` in `g`, `<math>2$g^2</math>`
is `2 x y^2` (REFERENCES-1.3, PLACEMENT-1.1). `displayWithCommas` on it changes nothing there. A math with no content, or only spaces, is a blank, `＿`
(VALUES-1.2).

```yaml case
name: an expression is kept as written
doenetML: <p><math>1+1</math>|<math>2 3 4</math>|<math>x/y</math>|<math>(x-3)(2x+4)</math>|<math>(-3)^2</math></p>
expect: { shows: '1 + 1|2 3 4|\frac{x}{y}|(x - 3) (2 x + 4)|(-3)^{2}' }
```

```yaml case
name: a math written inside is one operand, whatever it holds
doenetML: |
    <math name="h" hide>x+1</math>
    <p><math>3<math>x+1</math>+5</math>|<math>3<math extend="$h"/>+5</math>|<math simplify>3<math>x+1</math>+5</math>|<math name="a" simplify><math name="x">x</math> + $x + $z</math>|<math name="z">z</math></p>
expect:
    shows: '3 (x + 1) + 5|3 (x + 1) + 5|5 + 3 (x + 1)|2 x + z|z'
    references:
        - { ref: $a, value: 2x+z }
```

```yaml case
name: a group of several in a math is read as its content, by a reference and written there
principle: [REFERENCES-1.3, PLACEMENT-1.1]
doenetML: |
    <setup><group name="g"><math>x</math><math>y</math></group><group name="w"><math>a</math> b <math>c</math></group><group name="s"><math>x+1</math><math>y</math></group></setup>
    <p><math>$g</math>|<math>2$g</math>|<math>$g^2</math>|<math>($g, 1)</math>|<math>sin($g)</math>|<math>$w</math>|<math>2$s^2</math></p>
    <p><math><group><math>x</math><math>y</math></group></math>|<math>2<group><math>x</math><math>y</math></group>^2</math></p>
expect: { shows: 'x y|2 x y|x y^{2}|(x y, 1)|\sin(x y)|a b c|2 (x + 1) y^{2} x y|2 x y^{2}' }
```

```yaml case
name: a math with no content is a blank
doenetML: <p><math></math>|<math> </math>|<math/></p>
expect: { shows: "＿|＿|＿" }
```

```yaml case
name: a number written inside is an operand, not evaluated
doenetML: <p><math>sin(<number>4</number>)</math>|<math>2<number>4</number></math></p>
expect: { shows: '\sin(4)|2 4' }
```

```yaml case
name: an extend of a math holding maths and references shows the same
principle: REFERENCES-1.2
doenetML: <setup><math name="z">z</math></setup><p><math name="a" simplify><math name="x">x</math> + $x + $z</math>|<math extend="$a"/></p>
expect: { shows: "2 x + z|2 x + z" }
```

```yaml case
name: a point of one coordinate in a math is a number
principle: VALUES-1.1
doenetML: <setup><point name="P">3</point></setup><p><math simplify>2 + $P</math></p>
expect: { shows: "5" }
```

```yaml case
name: a number in a numerator is kept as written, its sign in front
principle: math.latex-text
doenetML: <setup><number name="a">-3</number></setup><p><math name="f">$a/4</math>|<math>-3/4</math>|<math name="g">(-3)/4</math></p>
expect:
    shows: '-\frac{3}{4}|-\frac{3}{4}|-\frac{3}{4}'
    references:
        - { ref: $f.text, value: "-3/4" }
        - { ref: $g.text, value: "-3/4" }
```

```yaml case
name: a group in a math is read as its content by an extend written there, with displayWithCommas too
principle: [REFERENCES-1.3, PLACEMENT-1.1]
doenetML: |
    <setup><group name="g"><math>x</math><math>y</math></group></setup>
    <p><math><group extend="$g"/></math>|<math>2<group extend="$g"/></math>|<math>(<group extend="$g"/>, 1)</math>|<math>f(<group extend="$g"/>)</math></p>
    <p><math><group extend="$g" displayWithCommas/></math>|<math>2<group extend="$g" displayWithCommas/></math>|<math>(<group extend="$g" displayWithCommas/>)</math></p>
expect: { shows: "x y|2 x y|(x y, 1)|f(x y) x y|2 x y|x y" }
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is not a name yet: e0004"
        fails:
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas"'
```

```yaml case
name: asList on a group in a math, the old name of displayWithCommas, doesn't make it a list
principle: [PLACEMENT-1.1, LISTS-1.1]
doenetML: <setup><group name="g"><math>x</math><math>y</math></group></setup><p name="p"><math><group extend="$g" asList/></math>|<math>2<group extend="$g" asList/></math>|<math>(<group extend="$g" asList/>, 1)</math></p>
expect:
    shows: "x y|2 x y|(x y, 1)"
    diagnostics:
        - { level: warning, marks: asList }
        - { level: warning, marks: asList }
        - { level: warning, marks: asList }
expectedFailures:
    js:
        ref: "#2747, #2845"
        reason: "asList makes the group a list, and is read with no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "asList"'
```

```yaml case
name: a group of several with an input in a math follows what is typed
principle: REFERENCES-1.3
doenetML: <group name="g"><math>x</math> <mathInput name="i" prefill="y"/></group><p name="p"><math>$g</math>|<math>2$g^2</math></p>
expect: { showsOf: [{ name: p, shows: "x y|2 x y^{2}" }] }
steps:
    - { do: typeMath, name: i, value: "z", expect: { showsOf: [{ name: p, shows: "x z|2 x z^{2}" }] } }
```

```yaml case
name: a reference beside a derivative
doenetML: |
    <number name="k">4</number>
    <p name="p"><math>dy/dx = $k</math>|<math>$k dy/dx</math>|<math>$k + dy/dx</math>|<math>d^2y/dx^2 = $k</math></p>
    <p name="q"><math format="latex">\frac{dy}{dx} = $k</math>|<math format="latex">$k\frac{dy}{dx}</math></p>
    <mathInput name="i"/>
    <answer name="a"><award><when>$i = $k dy/dx</when></award></answer>
    <p name="r">$a.creditAchieved</p>
expect:
    showsOf: [{ name: p, shows: '\frac{dy}{dx} = 4|4 \frac{dy}{dx}|4 + \frac{dy}{dx}|\frac{d^2y}{dx^2} = 4' }, { name: q, shows: '\frac{dy}{dx} = 4|4 \frac{dy}{dx}' }]
steps:
    - { do: typeMath, name: i, value: '4\frac{dy}{dx}', expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: r, shows: "1" }] } }
```

### math.notation: text notation

**Statement.** In text notation (`format="text"`, the default): `+`, `-`, `*` and `/`; `^` for a
power, a chain of them grouping from the right (`2^3^2` is `2^(3^2)`, 512), and `_` for a subscript; a product written by putting factors side by side or with spaces
between them (`2x`, `2 3 4`); a function applied to its argument in parentheses (`sin(x)`,
`sqrt(x)`, `log(x)`, natural; `4!`, `binom(5,3)`), with which letters are functions decided by
math.function-symbols and how words split into letters by math.split-symbols; `pi`, `e` and `i`;
`±` (`a ± b`, `±sqrt(x)`); the relations `=`, `<` (followed by a space or a line break, or written
`&lt;`), `<=`, `>` and `>=`; the units `$5`, `25%` and `60 deg`; the logical operators `not` (or
`!`), `implies` (`⇒`, `⟹`), `impliedby` (`⇐`, `⟸`) and `iff` (`⇔`, `⟺`); the arrows `rightarrow`
(`→`, `⟶`), `leftarrow` (`←`, `⟵`) and `leftrightarrow` (`↔`, `⟷`); `vec a`; `linesegment(A, B)`; `v perp u` and
`v^perp`; `v parallel u`; and integrals, `int f(x) dx` and `int_a^b f(x) dx`. A tuple is written in parentheses, `(1, 2)`, a
vector in angle brackets, `⟨1, 2⟩`, and a matrix in LaTeX (math.format).

An ion's charge is a superscript: one sign (`Na^+`, `Cl^-`), or, in parentheses, signs or a number
and a sign (`Ca^(++)`, `Ca^(2+)`, `SO_4^(2-)`); in LaTeX these are `Na^+`, `Ca^{++}` and
`Ca^{2+}`. The charge is kept as written, so `Ca^(++)` isn't equal to `Ca^(2+)`, and it has no
blank, so it gives no diagnostic (math.display-blanks).

```yaml case
name: what text notation reads
doenetML: |
    <p><math>±sqrt(x)</math>|<math>a ± b</math>|<math>x &lt; y</math>|<math>x < y</math>|<math>x <= y</math></p>
    <p><math>$5</math>|<math>25%</math>|<math>60 deg</math>|<math>sin(90 deg)</math></p>
    <p><math>vec a</math>|<math>linesegment(A,B)</math>|<math>v perp u</math>|<math>v^perp</math>|<math>v parallel u</math>|<math>int_a^b f(x) dx</math></p>
    <p><math>not a</math>|<math>!a</math>|<math>a implies b</math>|<math>a impliedby b</math>|<math>a iff b</math></p>
    <p><math>4!</math>|<math>⟨1,2⟩</math>|<math>x = y</math>|<math>x > y</math>|<math>x >= y</math>|<math>int f(x) dx</math>|<math>x <
    y</math></p>
    <p><math>a ⇒ b</math>|<math>a ⟹ b</math>|<math>a ⇐ b</math>|<math>a ⟸ b</math>|<math>a ⇔ b</math>|<math>a ⟺ b</math>|<math>a rightarrow b</math>|<math>a → b</math>|<math>a leftarrow b</math>|<math>a ← b</math>|<math>a leftrightarrow b</math>|<math>a ↔ b</math></p>
expect:
    shows: '\pm \sqrt{x}|a \pm b|x < y|x < y|x \le y \$ 5|25 \%|60^{\circ}|\sin(90^{\circ}) \vec{a}|\overline{A B}|v \perp u|v^{\perp}|v \parallel u|\int_{a}^{b} f(x) dx \lnot a|\lnot a|a \implies b|a \impliedby b|a \iff b 4!|\langle 1, 2 \rangle|x = y|x > y|x \ge y|\int f(x) dx|x < y a \implies b|a \implies b|a \impliedby b|a \impliedby b|a \iff b|a \iff b|a \rightarrow b|a \rightarrow b|a \leftarrow b|a \leftarrow b|a \leftrightarrow b|a \leftrightarrow b'
```

```yaml case
name: the long arrows
doenetML: <p><math>a ⟶ b</math>|<math>a ⟵ b</math>|<math>a ⟷ b</math></p>
expect: { shows: 'a \rightarrow b|a \leftarrow b|a \leftrightarrow b' }
```

```yaml case
name: an ion's charge is a superscript, in text and in LaTeX
doenetML: |
    <p><math>Na^+</math>|<math>Cl^-</math>|<math>Ca^(++)</math>|<math>Ca^(2+)</math>|<math>O^(--)</math>|<math>SO_4^(2-)</math></p>
    <p><math format="latex">Na^+</math>|<math format="latex">Cl^-</math>|<math format="latex">Ca^{++}</math>|<math format="latex">Ca^{2+}</math>|<math format="latex">O^{--}</math>|<math format="latex">SO_4^{2-}</math></p>
expect:
    shows: 'N a^{+}|C l^{-}|C a^{\operatorname{++}}|C a^{\operatorname{2+}}|O^{\operatorname{--}}|S O_{4}^{\operatorname{2-}} N a^{+}|C l^{-}|C a^{\operatorname{++}}|C a^{\operatorname{2+}}|O^{\operatorname{--}}|S O_{4}^{\operatorname{2-}}'
```

```yaml case
name: an ion in text equals the same ion in LaTeX, and not one written with another charge
doenetML: |
    <setup><math name="a">Ca^(++)</math><math name="b" format="latex">Ca^{++}</math><math name="c">Ca^(2+)</math><math name="d" format="latex">Ca^{2+}</math><math name="e">Na^+</math><math name="f" format="latex">Na^+</math><math name="g">Na^-</math></setup>
    <p><boolean>$a = $b</boolean>|<boolean>$c = $d</boolean>|<boolean>$e = $f</boolean>|<boolean>$a = $c</boolean>|<boolean>$e = $g</boolean></p>
expect: { shows: "true|true|true|false|false" }
```

```yaml case
name: a chain of powers groups from the right, in a math, a number and a comparison
principle: VALUES-2.8
doenetML: |
    <p name="p"><number>2^3^2</number>|<math simplify>2^3^2</math>|<boolean>2^3^2 = 512</boolean>|<boolean>x^y^z = x^(y^z)</boolean>|<boolean>x^y^z = (x^y)^z</boolean></p>
    <math name="m">x^y^z</math><math name="g" simplify>(2^3)^2</math>
expect:
    showsOf: [{ name: p, shows: "512|512|true|true|false" }]
    references:
        - { ref: $m, value: "x^(y^z)" }
        - { ref: $g, value: 64 }
expectedFailures:
    js:
        ref: "#4789"
        reason: "a chain of powers groups from the left"
        fails:
            - "after the load: p shows"
            - "after the load: $m is"
```

### math.format: `format="latex"` reads the content as LaTeX

**Statement.** `format` is `text`, the default (math.notation), or `latex`, written in any case.
With `latex`, the content is read as LaTeX: `\frac{x}{z}` is `x/z`, and `\pm`, `\lt` (or `<`),
`\le`, `\$` (or `$`), `\%` (or `%`), `^{\circ}`, `\vec`, `\overline`, `\perp`, `\parallel`,
`\int`, `\lnot` (or `\neg`, or `!` before a letter), `\implies` (or `\Rightarrow` or
`\Longrightarrow`), `\impliedby` (or `\Leftarrow` or `\Longleftarrow`), `\iff` (or
`\Leftrightarrow` or `\Longleftrightarrow`), `\to` (or `\rightarrow` or `\longrightarrow`),
`\gets` (or `\leftarrow` or `\longleftarrow`) and `\leftrightarrow` (or `\longleftrightarrow`)
read as the text notation's `±`, `<`, `<=`, `$`, `%`, `deg`, `vec`, `linesegment`,
`perp`, `parallel`, `int`, `not`, `implies`, `impliedby`, `iff`, `rightarrow`, `leftarrow` and
`leftrightarrow`; a matrix is written `\begin{bmatrix} … \end{bmatrix}`, or with `pmatrix`, which is the same
matrix, shown in square brackets too. Each math
reads its own content in its own format, so a math written inside one of the other format is read
in its own (INHERITANCE-1.8). `format` is written literally: a reference there is an error at the
attribute, and the math is made without it (TYPES-2.5).

```yaml case
name: LaTeX content
doenetML: <p><math name="m" format="latex">\frac{x}{z}</math>|<math format="LaTeX">\frac{x}{z}</math>|<math format="text">x/z</math></p>
expect:
    shows: '\frac{x}{z}|\frac{x}{z}|\frac{x}{z}'
    references:
        - { ref: $m, value: x/z }
```

```yaml case
name: what LaTeX reads
doenetML: |
    <p><math format="latex">\pm \sqrt{x}</math>|<math format="latex">a \pm b</math>|<math format="latex">x \lt y</math>|<math format="latex">x \le y</math></p>
    <p><math format="latex">\$5</math>|<math format="latex">60^{\circ}</math>|<math format="latex">\vec{a}</math>|<math format="latex">\lnot a</math>|<math format="latex">a \implies b</math>|<math format="latex">a \iff b</math></p>
    <p><math format="latex">\overline{AB}</math>|<math format="latex">v \perp u</math>|<math format="latex">v^\perp</math>|<math format="latex">v \parallel u</math>|<math format="latex">\int f(x) dx</math></p>
    <p><math format="latex">x < y</math>|<math format="latex">x &lt; y</math>|<math format="latex">$5</math>|<math format="latex">25\%</math>|<math format="latex">25%</math>|<math format="latex">\neg a</math>|<math format="latex">a \Rightarrow b</math>|<math format="latex">a \impliedby b</math>|<math format="latex">a \Leftarrow b</math>|<math format="latex">a \Leftrightarrow b</math></p>
    <p><math format="latex">a \to b</math>|<math format="latex">a \rightarrow b</math>|<math format="latex">a \gets b</math>|<math format="latex">a \leftarrow b</math>|<math format="latex">a \leftrightarrow b</math></p>
expect:
    shows: '\pm \sqrt{x}|a \pm b|x < y|x \le y \$ 5|60^{\circ}|\vec{a}|\lnot a|a \implies b|a \iff b \overline{A B}|v \perp u|v^{\perp}|v \parallel u|\int f(x) dx x < y|x < y|\$ 5|25 \%|25 \%|\lnot a|a \implies b|a \impliedby b|a \impliedby b|a \iff b a \rightarrow b|a \rightarrow b|a \leftarrow b|a \leftarrow b|a \leftrightarrow b'
```

```yaml case
name: a math inside is read in its own format
doenetML: <p><math>2+<math format="latex">\frac{1}{2}</math></math>|<math format="latex">2+<math>pi x</math></math>|<math format="latex">pi x</math></p>
expect: { shows: '2 + \frac{1}{2}|2 + \pi x|p i x' }
```

```yaml case
name: the format property is how the content is read
principle: PROPERTIES-2.1
doenetML: <math name="m" format="LaTeX">x</math><math name="n">y</math>
expect:
    references:
        - { ref: $m.format, value: latex }
        - { ref: $n.format, value: text }
```

```yaml case
name: an integral with limits in LaTeX
doenetML: <math format="latex">\int_a^b f(x) dx</math>
expect: { shows: '\int_{a}^{b} f(x) dx' }
```

```yaml case
name: LaTeX's long arrows, ! before a letter, and a pmatrix
doenetML: |
    <setup><math name="p" format="latex">\begin{pmatrix}a & b\\c & d\end{pmatrix}</math><math name="b" format="latex">\begin{bmatrix}a & b\\c & d\end{bmatrix}</math></setup>
    <p><math format="latex">!a</math>|<math format="latex">a \Longrightarrow b</math>|<math format="latex">a \Longleftarrow b</math>|<math format="latex">a \Longleftrightarrow b</math>|<math format="latex">a \longrightarrow b</math>|<math format="latex">a \longleftarrow b</math>|<math format="latex">a \longleftrightarrow b</math></p>
    <p>$p|<boolean>$p = $b</boolean></p>
expect:
    shows: '\lnot a|a \implies b|a \impliedby b|a \iff b|a \rightarrow b|a \leftarrow b|a \leftrightarrow b \begin{bmatrix} a & b \ c & d \end{bmatrix}|true'
```

```yaml case
name: a format written on an extend is the extend's own, and reads the source's content again
principle: REFERENCES-1.5
doenetML: |
    <p name="p"><math name="m">sin(x)</math>|<math extend="$m" format="latex"/>|<math extend="$m"/></p>
expect: { showsOf: [{ name: p, shows: '\sin(x)|s i n x|\sin(x)' }] }
```

```yaml case
name: a format it doesn't take is an error at it, on an extend too, and the content is read as text; an extend of that math reports nothing more
principle: [DIAGNOSTICS-2.4, DIAGNOSTICS-2.8]
doenetML: |
    <p name="p"><math name="m" format="new1">sin(x)</math></p><p name="q"><math extend="$m"/></p><p name="r"><math extend="$m" format="new2"/></p>
expect:
    showsOf: [{ name: p, shows: '\sin(x) ⟦⟧' }, { name: q, shows: '\sin(x)' }, { name: r, shows: '\sin(x) ⟦⟧' }]
    diagnostics:
        - { level: error, marks: 'format="new1"' }
        - { level: error, marks: 'format="new2"' }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the tag, with no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: r shows'
            - 'after the load: no error at "format=\"new1\""'
            - 'after the load: no error at "format=\"new2\""'
            - 'after the load: unexpected info doenet-i0048 at "<math name=\"m\" format=\"new1\">sin(x)</math>"'
            - 'after the load: unexpected info doenet-i0048 at "<math extend=\"$m\" format=\"new2\"/>"'
```

```yaml case
name: a reference after a plus-minus, and in the subscript of an overlined or arrowed letter
doenetML: |
    <number name="k">4</number>
    <p name="p"><math format="latex">\pm $k</math>|<math format="latex">\overline{x}_{$k}</math>|<math format="latex">\vec{x}_{$k}</math></p>
expect:
    showsOf: [{ name: p, shows: '\pm 4|\overline{x}_{4}|\vec{x}_{4}' }]
```

### math.split-symbols: a word is the product of its letters, unless `splitSymbols="false"`

**Statement.** In text notation, a word of letters is the product of its letters (`xyz` is
`x y z`), unless it names a function or a constant (`sin`, `pi`); a word with a digit after its
first letter is one symbol (`x2y`, `x2`), and a number before letters multiplies them (`2x`). A
subscript belongs to the letter just before it: `xy_uv` is `x y_u v`, and one that starts with a
number stops before a letter: `x2_2x` is `x2_2 x`. `splitSymbols="false"` keeps every
word one symbol (`xy_uv` is `xy_{uv}`), in LaTeX too (`<math format="latex"
splitSymbols="false">xyx</math>` is one symbol). In LaTeX, a word in `\operatorname` is one symbol
whatever `splitSymbols` says, and a subscript or superscript written with no braces is one
character, as LaTeX reads it (`2x_x2` is `2 x_x 2`), or with `splitSymbols="false"` a whole word
(`3^x2` is `3^{x2}`; a number is still one digit, so `x^23` is `x^2 3`). It is written literally (TYPES-2.5). A math written
inside another takes the outer math's `splitSymbols` unless it writes its own (INHERITANCE-1.8), and
a text a math reads takes that math's `splitSymbols` too (VALUES-2.7). (On an extend: REFERENCES-2.4.)

```yaml case
name: words split into letters unless splitSymbols is false
doenetML: |
    <p><math>xyz</math>|<math splitSymbols="false">xyz</math>|<math>xy uv x2y 2x x2</math>|<math splitSymbols="false">xy uv x2y 2x x2</math>|<math simplify>xyx</math>|<math simplify splitSymbols="false">xyx</math>|<math>xy_uv</math>|<math splitSymbols="false">xy_uv</math></p>
expect:
    shows: 'x y z|\operatorname{xyz}|x y u v \operatorname{x2y} 2 x \operatorname{x2}|\operatorname{xy} \operatorname{uv} \operatorname{x2y} 2 x \operatorname{x2}|x^{2} y|\operatorname{xyx}|x y_{u} v|\operatorname{xy}_{\operatorname{uv}}'
```

```yaml case
name: splitSymbols applies to LaTeX content
doenetML: <p><math format="latex" simplify>xyx</math>|<math format="latex" simplify splitSymbols="false">xyx</math>|<math format="latex" splitSymbols="false">xy+uv</math></p>
expect: { shows: 'x^{2} y|\operatorname{xyx}|\operatorname{xy} + \operatorname{uv}' }
```

```yaml case
name: a word with a digit is a base or a subscript, and a number subscript stops before a letter
doenetML: <p><math>x2_2x</math>|<math>2x_x2</math>|<math splitSymbols="false">x2_2x</math>|<math splitSymbols="false">2x_x2</math></p>
expect:
    shows: '\operatorname{x2}_{2} x|2 x_{\operatorname{x2}}|\operatorname{x2}_{2} x|2 x_{\operatorname{x2}}'
```

```yaml case
name: in LaTeX, \operatorname is one symbol, and a script with no braces is one character, or a whole word with splitSymbols false
doenetML: |
    <p><math format="latex">\operatorname{xyz}</math>|<math format="latex" splitSymbols="false">\operatorname{xyz}</math>|<math format="latex">\operatorname{xy}_\operatorname{uv}</math>|<math format="latex">2x_\operatorname{x2}</math></p>
    <p><math format="latex">xy_uv</math>|<math format="latex">2x_x2</math>|<math format="latex">2x_{x2}</math>|<math format="latex">3^x2</math>|<math format="latex">x^23</math>|<math format="latex">x2_2x</math>|<math format="latex">xy x2y 2x</math></p>
    <p><math format="latex" splitSymbols="false">xy_uv</math>|<math format="latex" splitSymbols="false">2x_x2</math>|<math format="latex" splitSymbols="false">3^x2</math>|<math format="latex" splitSymbols="false">x^23</math>|<math format="latex" splitSymbols="false">x2_2x</math>|<math format="latex" splitSymbols="false">xy x2y 2x</math></p>
expect:
    shows: '\operatorname{xyz}|\operatorname{xyz}|\operatorname{xy}_{\operatorname{uv}}|2 x_{\operatorname{x2}} x y_{u} v|2 x_{x} 2|2 x_{\operatorname{x2}}|3^{x} 2|x^{2} 3|\operatorname{x2}_{2} x|x y \operatorname{x2y} 2 x \operatorname{xy}_{\operatorname{uv}}|2 x_{\operatorname{x2}}|3^{\operatorname{x2}}|x^{2} 3|\operatorname{x2}_{2} x|\operatorname{xy} \operatorname{x2y} 2 x'
```

```yaml case
name: a word that is one symbol stays itself beside a value, whatever letters and digits it has
principle: VALUES-1.1
doenetML: |
    <mathInput name="n" prefill="3"/><p name="p"><math splitSymbols="false">math0 + $n + math</math>|<math splitSymbols="false">math1 $n^2 - $n</math>|<math splitSymbols="false" format="latex">math0 + $n</math></p>
expect: { showsOf: [{ name: p, shows: '\operatorname{math0} + 3 + \operatorname{math}|\operatorname{math1} 3^{2} - 3|\operatorname{math0} + 3' }] }
steps:
    - { do: typeMath, name: n, value: "x", expect: { showsOf: [{ name: p, shows: '\operatorname{math0} + x + \operatorname{math}|\operatorname{math1} x^{2} - x|\operatorname{math0} + x' }] } }
```

### math.function-symbols: which letters are functions

**Statement.** A letter followed by an argument in parentheses is that function applied to it when
the letter is a function symbol, and otherwise their product: `f` and `g` are function symbols,
unless `functionSymbols` lists the letters that are, in their place (`functionSymbols="g h"`: `g`
and `h`, and not `f`). `referencesAreFunctionSymbols` lists references in the content whose values
are function symbols there. `functionSymbols` is written literally (TYPES-2.5). A math written
inside another takes the outer math's `functionSymbols` unless it writes its own (INHERITANCE-1.8),
and a text a math reads takes that math's `functionSymbols` too (VALUES-2.7). (On an
extend: REFERENCES-2.4.)

```yaml case
name: f and g are functions, unless functionSymbols says which letters are
doenetML: |
    <p><math simplify>f(x) - f x</math>|<math simplify>g(t) - g t</math>|<math simplify>h(z) - h z</math>|<math simplify functionSymbols="g h">f(x) - f x + h(z) - h z</math></p>
expect:
    shows: '-f x + f(x)|-g t + g(t)|0|-h z + h(z)'
```

```yaml case
name: a reference listed in referencesAreFunctionSymbols is a function
doenetML: |
    <math name="f">h</math>
    <p><math>$f(x)</math>|<math referencesAreFunctionSymbols="$f">$f(x)</math></p>
expect: { shows: "h h x|h(x)" }
```

```yaml case
principle: REFERENCES-2.4
name: referencesAreFunctionSymbols written on an extend reads the content again with it
doenetML: |
    <math name="f">h</math>
    <math name="m">$f(x)</math>
    <math name="g" referencesAreFunctionSymbols="$f">$f(x)</math>
    <p><math extend="$m" referencesAreFunctionSymbols="$f"/>|<math extend="$g" referencesAreFunctionSymbols=""/></p>
expect: { shows: "h h x h(x) h(x)|h x" }
expectedFailures:
    js:
        ref: "#3493"
        reason: "an extend's referencesAreFunctionSymbols naming a math is ignored: h x"
        fails:
            - "after the load: shows"
```

```yaml case
name: a reference not listed in referencesAreFunctionSymbols is not a function
doenetML: <setup><math name="f">h</math><math name="x">t</math></setup><p><math referencesAreFunctionSymbols="$f">$f($x)</math>|<math referencesAreFunctionSymbols="$f">$x($f)</math></p>
expect: { shows: "h(t)|t h" }
```

### math.functions: the functions a math knows, kept as written until a full simplify computes them

**Statement.** These words, followed by their arguments in parentheses, separated by commas, are
functions in a math: `sum`, `prod`, `mean`, `median`, `variance`, `std`, `count`, `min`, `max`,
`mod`, `round`, `floor`, `ceil`, `abs`, `sign`, `sqrt`, `cbrt`, `nthroot`, `exp`, `ln`, `log`
(natural), `log10`, `binom`, `nCr`, `nPr`, and the trigonometric functions `sin`, `cos`, `tan`,
`sec`, `csc` and `cot` and their inverses, each with two names (`arcsin` or `asin`, `arccos` or
`acos`, and so on to `arccot` or `acot`), the hyperbolic ones and their inverses (`sinh`, and `arcsinh` or `asinh`, and so on), `atan2`,
`erf`, `re`, `im`, `arg`, and `det` and `trace`, of a matrix, or of a number, which is its own. `n!` is the factorial, `|x|` is `abs(x)`, and in LaTeX
(math.format) `\lfloor x \rfloor` and `\lceil x \rceil` are `floor(x)` and `ceil(x)`, `\max` and `\min` are
`max` and `min`, and a function with no LaTeX command of its own is `\operatorname{…}` of its name. A word that
isn't a function is the product of its letters (math.split-symbols): `product`, `var`, `stdev` and
`factorial` aren't functions.

A function is kept as written, `min(3, 1, 2)`, `⌊2.9⌋` or `|-3|`, and isn't a number (math.number),
until a full simplify (math.simplify) computes it; `simplify="numbers"` combines the numbers in its
arguments and doesn't compute it. A full simplify computes each function below whose arguments are
numbers, as the tag of the same name computes its items, a fraction staying exact (`mean(1/2, 1/3)`
is `5/12`):

- `sum`, `prod`, `mean` and `median` as sum.value, product.value, mean.value and median.middle;
- `variance` and `std` the sample's, as variance.sample and standardDeviation.sample
  (`std(13, 25, 1)` is 12, `std(0, 1/2, 1)` is `1/2`); of one value there is none, and the function
  is left as written, `variance(5)`;
- `count` the number of its arguments, as count.items: `count(3 17)` is 1, and a tuple or an array
  is one argument (LISTS-1.7), so `count((1, 2, 3))` is 1 and `count((1, 2), 3)` is 2;
- `min` and `max` the smallest and the largest, as min.value and max.value;
- `round` to the nearest whole number, a half away from zero, as round.digits does; with a second
  argument `n`, to `n` decimal places, as `numDecimals` does: `round(3.14159, 1)` is 3.1;
- `floor` and `ceil` as floor.value and ceil.value, a value within floating-point roundoff of a
  whole number counting as that number: `floor(0.29*100)` is 29;
- `mod` the remainder, which takes the sign of the divisor, as mod.value: `mod(-7, 3)` is 2;
- `abs` and `sign` as abs.value and sign.value.

The other functions it simplifies as it does any number (math.simplify): `sqrt(40)` is
`2 \sqrt{10}`.

An exact number that isn't a fraction, such as `pi`, `e` or `sqrt(2)`, is a number here too: a full
simplify computes a function of it when the answer is exact (`floor(pi)` is 3, `max(pi, 3)` is
`π`, `abs(-pi)` is `π`, `sign(-pi)` is -1), and never replaces an exact value with a rounded
decimal: where it doesn't compute the answer exactly, the function is left as written, so
`std(1, 2)` stays `std(1, 2)`.

An argument with no numerical value leaves the function as written: `min(x, 1)` stays
`min(x, 1)`. Each argument is one value (LISTS-1.7): a product written between two commas is one
argument, so `sum(3 17)` is 51; a reference to a number or a math, and a `<number>` or `<math>`
written there, is its value (VALUES-1.1, VALUES-1.5); a list given by reference gives its items,
beside other arguments too (`sum(1, $l, 10)` of the list `3 1 2` is 17); and a `<group>` of
several is a type mismatch, an error at the reference (LISTS-1.7).

A `<number>` reads its content as a math does and evaluates it (VALUES-2.8), so it computes these
functions with no `simplify`: `<number>mod(17, 3)</number>` is 2, and
`<number>floor(0.29*100)</number>` is 29. So does a comparison in a `<boolean>`.

Not stated yet: `gcd` and `lcm`, which are to become functions in a math later (#4830); a
negative second argument to `round`; and whether a written decimal is read exactly (#4720).

```yaml case
name: a function is kept as written until a full simplify computes it
doenetML: |
    <math name="m1">min(3,17,5-4)</math><math name="m2" simplify>min(3,17,5-4)</math><math name="m3" simplify="numbers">min(3,17,5-4)</math>
    <p><math>max(3,17,5-4)</math>|<math>sum(3,17,5-4)</math>|<math>mod(17,3)</math>|<math>round(2.5)</math>|<math>floor(55.3)</math>|<math>ceil(log(31.1))</math>|<math>abs(-3)</math>|<math>count(3,17,5-4)</math></p>
    <p><math simplify="numbers">mod(17,3)</math>|<math simplify="numbers">floor(2.9)</math>|<math simplify="numbers">abs(-3)</math></p>
expect:
    shows: '\operatorname{min}(3, 17, 5 - 4) 1 \operatorname{min}(3, 17, 1) \operatorname{max}(3, 17, 5 - 4)|\operatorname{sum}(3, 17, 5 - 4)|\operatorname{mod}(17, 3)|\operatorname{round}(2.5)|\lfloor 55.3 \rfloor|\lceil \log(31.1) \rceil||-3||\operatorname{count}(3, 17, 5 - 4) \operatorname{mod}(17, 3)|\lfloor 2.9 \rfloor||-3|'
    references:
        - { ref: $m1.isNumber, value: false }
        - { ref: $m2.isNumber, value: true }
        - { ref: $m3.isNumber, value: false }
```

```yaml case
principle: math.format
name: max, min, mod and the statistics are functions in LaTeX too, kept as written until a full simplify computes them
doenetML: |
    <p name="k"><math format="latex">\operatorname{max}(3,17,1)</math>|<math format="latex">\operatorname{min}(3,17,1)</math>|<math format="latex">\operatorname{mean}(3,17,1)</math>|<math format="latex">\operatorname{median}(3,17,1)</math>|<math format="latex">\operatorname{sum}(3,17,1)</math>|<math format="latex">\operatorname{prod}(3,17,1)</math>|<math format="latex">\operatorname{variance}(3,17,1)</math>|<math format="latex">\operatorname{std}(13,25,1)</math>|<math format="latex">\operatorname{count}(3,17,1)</math>|<math format="latex">\operatorname{mod}(17,3)</math></p>
    <p name="s"><math format="latex" simplify>\operatorname{max}(3,17,1)</math>|<math format="latex" simplify>\operatorname{min}(3,17,1)</math>|<math format="latex" simplify>\operatorname{mean}(3,17,1)</math>|<math format="latex" simplify>\operatorname{median}(3,17,1)</math>|<math format="latex" simplify>\operatorname{sum}(3,17,1)</math>|<math format="latex" simplify>\operatorname{prod}(3,17,1)</math>|<math format="latex" simplify>\operatorname{variance}(3,17,1)</math>|<math format="latex" simplify>\operatorname{std}(13,25,1)</math>|<math format="latex" simplify>\operatorname{count}(3,17,1)</math>|<math format="latex" simplify>\operatorname{mod}(17,3)</math></p>
    <p name="c"><math format="latex">\max(x,3)</math>|<math format="latex">\min(x,3)</math>|<math format="latex" simplify>\max(7,3)</math>|<math format="latex" simplify>\min(7,3)</math></p>
expect:
    showsOf:
        - { name: k, shows: '\operatorname{max}(3, 17, 1)|\operatorname{min}(3, 17, 1)|\operatorname{mean}(3, 17, 1)|\operatorname{median}(3, 17, 1)|\operatorname{sum}(3, 17, 1)|\operatorname{prod}(3, 17, 1)|\operatorname{variance}(3, 17, 1)|\operatorname{std}(13, 25, 1)|\operatorname{count}(3, 17, 1)|\operatorname{mod}(17, 3)' }
        - { name: s, shows: "17|1|7|3|21|51|76|12|3|2" }
        - { name: c, shows: '\operatorname{max}(x, 3)|\operatorname{min}(x, 3)|7|3' }
expectedFailures:
    cells:
        ref: "#5950"
        reason: "each name is a symbol times what is in the parentheses, and `\\max` and `\\min` are blanks with a warning"
        fails:
            - 'after the load: s shows'
            - 'after the load: c shows'
            - 'after the load: unexpected warning cells-bad-math at "<math format=\"latex\">\\max(x,3)</math>"'
            - 'after the load: unexpected warning cells-bad-math at "<math format=\"latex\">\\min(x,3)</math>"'
            - 'after the load: unexpected warning cells-bad-math at "<math format=\"latex\" simplify>\\max(7,3)</math>"'
            - 'after the load: unexpected warning cells-bad-math at "<math format=\"latex\" simplify>\\min(7,3)</math>"'
```

```yaml case
name: the statistics of numbers
doenetML: |
    <p><math simplify>sum(3,17,5-4)</math>|<math simplify>prod(3,17,5-4)</math>|<math simplify>mean(3,17,5-4)</math>|<math simplify>median(3,17,1)</math>|<math simplify>median(3,17,1,5)</math>|<math simplify>variance(3,17,5-4)</math>|<math simplify>std(13,25,5-4)</math>|<math simplify>count(3,17,5-4)</math></p>
    <p><math simplify>sum(1/2,1/3)</math>|<math simplify>mean(1/2,1/3)</math>|<math simplify>variance(251)</math>|<math simplify>std(251)</math>|<math simplify>std(0,1/2,1)</math></p>
expect:
    shows: '21|51|7|3|4|76|12|3 \frac{5}{6}|\frac{5}{12}|\operatorname{variance}(251)|\operatorname{std}(251)|\frac{1}{2}'
```

```yaml case
principle: [VALUES-1.1, VALUES-1.5]
name: each statistic, min, max and mod, written with numbers, numbers inside and references, separated by commas or side by side
doenetML: |
    <setup><number name="a">3</number><number name="b">17</number><number name="c">5-4</number><number name="d">13</number><number name="e">25</number></setup>
    <p><math name="sum0">sum(3,17,5-4)</math>|<math name="sum0s" simplify>sum(3,17,5-4)</math>|<math name="sum1">sum(3 17 5-4)</math>|<math name="sum1s" simplify>sum(3 17 5-4)</math>|<math name="sum2">sum(<number>3</number>,<number>17</number>,<number>5-4</number>)</math>|<math name="sum2s" simplify>sum(<number>3</number>,<number>17</number>,<number>5-4</number>)</math>|<math name="sum3">sum(<number>3</number><number>17</number><number>5-4</number>)</math>|<math name="sum3s" simplify>sum(<number>3</number><number>17</number><number>5-4</number>)</math>|<math name="sum4">sum($a,$b,$c)</math>|<math name="sum4s" simplify>sum($a,$b,$c)</math>|<math name="sum5">sum($a$b$c)</math>|<math name="sum5s" simplify>sum($a$b$c)</math></p>
    <p><math name="prod0">prod(3,17,5-4)</math>|<math name="prod0s" simplify>prod(3,17,5-4)</math>|<math name="prod1">prod(3 17 5-4)</math>|<math name="prod1s" simplify>prod(3 17 5-4)</math>|<math name="prod2">prod(<number>3</number>,<number>17</number>,<number>5-4</number>)</math>|<math name="prod2s" simplify>prod(<number>3</number>,<number>17</number>,<number>5-4</number>)</math>|<math name="prod3">prod(<number>3</number><number>17</number><number>5-4</number>)</math>|<math name="prod3s" simplify>prod(<number>3</number><number>17</number><number>5-4</number>)</math>|<math name="prod4">prod($a,$b,$c)</math>|<math name="prod4s" simplify>prod($a,$b,$c)</math>|<math name="prod5">prod($a$b$c)</math>|<math name="prod5s" simplify>prod($a$b$c)</math></p>
    <p><math name="mean0">mean(3,17,5-4)</math>|<math name="mean0s" simplify>mean(3,17,5-4)</math>|<math name="mean1">mean(3 17 5-4)</math>|<math name="mean1s" simplify>mean(3 17 5-4)</math>|<math name="mean2">mean(<number>3</number>,<number>17</number>,<number>5-4</number>)</math>|<math name="mean2s" simplify>mean(<number>3</number>,<number>17</number>,<number>5-4</number>)</math>|<math name="mean3">mean(<number>3</number><number>17</number><number>5-4</number>)</math>|<math name="mean3s" simplify>mean(<number>3</number><number>17</number><number>5-4</number>)</math>|<math name="mean4">mean($a,$b,$c)</math>|<math name="mean4s" simplify>mean($a,$b,$c)</math>|<math name="mean5">mean($a$b$c)</math>|<math name="mean5s" simplify>mean($a$b$c)</math></p>
    <p><math name="variance0">variance(3,17,5-4)</math>|<math name="variance0s" simplify>variance(3,17,5-4)</math>|<math name="variance1">variance(3 17 5-4)</math>|<math name="variance1s" simplify>variance(3 17 5-4)</math>|<math name="variance2">variance(<number>3</number>,<number>17</number>,<number>5-4</number>)</math>|<math name="variance2s" simplify>variance(<number>3</number>,<number>17</number>,<number>5-4</number>)</math>|<math name="variance3">variance(<number>3</number><number>17</number><number>5-4</number>)</math>|<math name="variance3s" simplify>variance(<number>3</number><number>17</number><number>5-4</number>)</math>|<math name="variance4">variance($a,$b,$c)</math>|<math name="variance4s" simplify>variance($a,$b,$c)</math>|<math name="variance5">variance($a$b$c)</math>|<math name="variance5s" simplify>variance($a$b$c)</math></p>
    <p><math name="std0">std(13,25,5-4)</math>|<math name="std0s" simplify>std(13,25,5-4)</math>|<math name="std1">std(13 25 5-4)</math>|<math name="std1s" simplify>std(13 25 5-4)</math>|<math name="std2">std(<number>13</number>,<number>25</number>,<number>5-4</number>)</math>|<math name="std2s" simplify>std(<number>13</number>,<number>25</number>,<number>5-4</number>)</math>|<math name="std3">std(<number>13</number><number>25</number><number>5-4</number>)</math>|<math name="std3s" simplify>std(<number>13</number><number>25</number><number>5-4</number>)</math>|<math name="std4">std($d,$e,$c)</math>|<math name="std4s" simplify>std($d,$e,$c)</math>|<math name="std5">std($d$e$c)</math>|<math name="std5s" simplify>std($d$e$c)</math></p>
    <p><math name="count0">count(3,17,5-4)</math>|<math name="count0s" simplify>count(3,17,5-4)</math>|<math name="count1">count(3 17 5-4)</math>|<math name="count1s" simplify>count(3 17 5-4)</math>|<math name="count2">count(<number>3</number>,<number>17</number>,<number>5-4</number>)</math>|<math name="count2s" simplify>count(<number>3</number>,<number>17</number>,<number>5-4</number>)</math>|<math name="count3">count(<number>3</number><number>17</number><number>5-4</number>)</math>|<math name="count3s" simplify>count(<number>3</number><number>17</number><number>5-4</number>)</math>|<math name="count4">count($a,$b,$c)</math>|<math name="count4s" simplify>count($a,$b,$c)</math>|<math name="count5">count($a$b$c)</math>|<math name="count5s" simplify>count($a$b$c)</math></p>
    <p><math name="min0">min(3,17,5-4)</math>|<math name="min0s" simplify>min(3,17,5-4)</math>|<math name="min1">min(3 17 5-4)</math>|<math name="min1s" simplify>min(3 17 5-4)</math>|<math name="min2">min(<number>3</number>,<number>17</number>,<number>5-4</number>)</math>|<math name="min2s" simplify>min(<number>3</number>,<number>17</number>,<number>5-4</number>)</math>|<math name="min3">min(<number>3</number><number>17</number><number>5-4</number>)</math>|<math name="min3s" simplify>min(<number>3</number><number>17</number><number>5-4</number>)</math>|<math name="min4">min($a,$b,$c)</math>|<math name="min4s" simplify>min($a,$b,$c)</math>|<math name="min5">min($a$b$c)</math>|<math name="min5s" simplify>min($a$b$c)</math></p>
    <p><math name="max0">max(3,17,5-4)</math>|<math name="max0s" simplify>max(3,17,5-4)</math>|<math name="max1">max(3 17 5-4)</math>|<math name="max1s" simplify>max(3 17 5-4)</math>|<math name="max2">max(<number>3</number>,<number>17</number>,<number>5-4</number>)</math>|<math name="max2s" simplify>max(<number>3</number>,<number>17</number>,<number>5-4</number>)</math>|<math name="max3">max(<number>3</number><number>17</number><number>5-4</number>)</math>|<math name="max3s" simplify>max(<number>3</number><number>17</number><number>5-4</number>)</math>|<math name="max4">max($a,$b,$c)</math>|<math name="max4s" simplify>max($a,$b,$c)</math>|<math name="max5">max($a$b$c)</math>|<math name="max5s" simplify>max($a$b$c)</math></p>
    <p><math name="mod0">mod(17,3)</math>|<math name="mod0s" simplify>mod(17,3)</math>|<math name="mod1">mod(<number>17</number>,<number>3</number>)</math>|<math name="mod1s" simplify>mod(<number>17</number>,<number>3</number>)</math>|<math name="mod2">mod($b,$a)</math>|<math name="mod2s" simplify>mod($b,$a)</math></p>
expect:
    shows: '\operatorname{sum}(3, 17, 5 - 4)|21|\operatorname{sum}(3 17 5 - 4)|251|\operatorname{sum}(3, 17, 1)|21|\operatorname{sum}(3 17 1)|51|\operatorname{sum}(3, 17, 1)|21|\operatorname{sum}(3 17 1)|51 \operatorname{prod}(3, 17, 5 - 4)|51|\operatorname{prod}(3 17 5 - 4)|251|\operatorname{prod}(3, 17, 1)|51|\operatorname{prod}(3 17 1)|51|\operatorname{prod}(3, 17, 1)|51|\operatorname{prod}(3 17 1)|51 \operatorname{mean}(3, 17, 5 - 4)|7|\operatorname{mean}(3 17 5 - 4)|251|\operatorname{mean}(3, 17, 1)|7|\operatorname{mean}(3 17 1)|51|\operatorname{mean}(3, 17, 1)|7|\operatorname{mean}(3 17 1)|51 \operatorname{variance}(3, 17, 5 - 4)|76|\operatorname{variance}(3 17 5 - 4)|\operatorname{variance}(251)|\operatorname{variance}(3, 17, 1)|76|\operatorname{variance}(3 17 1)|\operatorname{variance}(51)|\operatorname{variance}(3, 17, 1)|76|\operatorname{variance}(3 17 1)|\operatorname{variance}(51) \operatorname{std}(13, 25, 5 - 4)|12|\operatorname{std}(13 25 5 - 4)|\operatorname{std}(1621)|\operatorname{std}(13, 25, 1)|12|\operatorname{std}(13 25 1)|\operatorname{std}(325)|\operatorname{std}(13, 25, 1)|12|\operatorname{std}(13 25 1)|\operatorname{std}(325) \operatorname{count}(3, 17, 5 - 4)|3|\operatorname{count}(3 17 5 - 4)|1|\operatorname{count}(3, 17, 1)|3|\operatorname{count}(3 17 1)|1|\operatorname{count}(3, 17, 1)|3|\operatorname{count}(3 17 1)|1 \operatorname{min}(3, 17, 5 - 4)|1|\operatorname{min}(3 17 5 - 4)|251|\operatorname{min}(3, 17, 1)|1|\operatorname{min}(3 17 1)|51|\operatorname{min}(3, 17, 1)|1|\operatorname{min}(3 17 1)|51 \operatorname{max}(3, 17, 5 - 4)|17|\operatorname{max}(3 17 5 - 4)|251|\operatorname{max}(3, 17, 1)|17|\operatorname{max}(3 17 1)|51|\operatorname{max}(3, 17, 1)|17|\operatorname{max}(3 17 1)|51 \operatorname{mod}(17, 3)|2|\operatorname{mod}(17, 3)|2|\operatorname{mod}(17, 3)|2'
    references:
        - { ref: $sum0.isNumber, value: false }
        - { ref: $sum0s.isNumber, value: true }
        - { ref: $prod0.isNumber, value: false }
        - { ref: $prod0s.isNumber, value: true }
        - { ref: $mean0.isNumber, value: false }
        - { ref: $mean0s.isNumber, value: true }
        - { ref: $variance0.isNumber, value: false }
        - { ref: $variance0s.isNumber, value: true }
        - { ref: $std0.isNumber, value: false }
        - { ref: $std0s.isNumber, value: true }
        - { ref: $count0.isNumber, value: false }
        - { ref: $count0s.isNumber, value: true }
        - { ref: $min0.isNumber, value: false }
        - { ref: $min0s.isNumber, value: true }
        - { ref: $max0.isNumber, value: false }
        - { ref: $max0s.isNumber, value: true }
        - { ref: $mod0.isNumber, value: false }
        - { ref: $mod0s.isNumber, value: true }
        - { ref: $variance1.isNumber, value: false }
        - { ref: $variance1s.isNumber, value: false }
        - { ref: $std1.isNumber, value: false }
        - { ref: $std1s.isNumber, value: false }
        - { ref: $sum1.isNumber, value: false }
        - { ref: $sum1s.isNumber, value: true }
        - { ref: $sum2.isNumber, value: false }
        - { ref: $sum2s.isNumber, value: true }
        - { ref: $sum3.isNumber, value: false }
        - { ref: $sum3s.isNumber, value: true }
        - { ref: $sum4.isNumber, value: false }
        - { ref: $sum4s.isNumber, value: true }
        - { ref: $sum5.isNumber, value: false }
        - { ref: $sum5s.isNumber, value: true }
        - { ref: $prod1.isNumber, value: false }
        - { ref: $prod1s.isNumber, value: true }
        - { ref: $prod2.isNumber, value: false }
        - { ref: $prod2s.isNumber, value: true }
        - { ref: $prod3.isNumber, value: false }
        - { ref: $prod3s.isNumber, value: true }
        - { ref: $prod4.isNumber, value: false }
        - { ref: $prod4s.isNumber, value: true }
        - { ref: $prod5.isNumber, value: false }
        - { ref: $prod5s.isNumber, value: true }
        - { ref: $mean1.isNumber, value: false }
        - { ref: $mean1s.isNumber, value: true }
        - { ref: $mean2.isNumber, value: false }
        - { ref: $mean2s.isNumber, value: true }
        - { ref: $mean3.isNumber, value: false }
        - { ref: $mean3s.isNumber, value: true }
        - { ref: $mean4.isNumber, value: false }
        - { ref: $mean4s.isNumber, value: true }
        - { ref: $mean5.isNumber, value: false }
        - { ref: $mean5s.isNumber, value: true }
        - { ref: $count1.isNumber, value: false }
        - { ref: $count1s.isNumber, value: true }
        - { ref: $count2.isNumber, value: false }
        - { ref: $count2s.isNumber, value: true }
        - { ref: $count3.isNumber, value: false }
        - { ref: $count3s.isNumber, value: true }
        - { ref: $count4.isNumber, value: false }
        - { ref: $count4s.isNumber, value: true }
        - { ref: $count5.isNumber, value: false }
        - { ref: $count5s.isNumber, value: true }
        - { ref: $min1.isNumber, value: false }
        - { ref: $min1s.isNumber, value: true }
        - { ref: $min2.isNumber, value: false }
        - { ref: $min2s.isNumber, value: true }
        - { ref: $min3.isNumber, value: false }
        - { ref: $min3s.isNumber, value: true }
        - { ref: $min4.isNumber, value: false }
        - { ref: $min4s.isNumber, value: true }
        - { ref: $min5.isNumber, value: false }
        - { ref: $min5s.isNumber, value: true }
        - { ref: $max1.isNumber, value: false }
        - { ref: $max1s.isNumber, value: true }
        - { ref: $max2.isNumber, value: false }
        - { ref: $max2s.isNumber, value: true }
        - { ref: $max3.isNumber, value: false }
        - { ref: $max3s.isNumber, value: true }
        - { ref: $max4.isNumber, value: false }
        - { ref: $max4s.isNumber, value: true }
        - { ref: $max5.isNumber, value: false }
        - { ref: $max5s.isNumber, value: true }
        - { ref: $variance2.isNumber, value: false }
        - { ref: $variance2s.isNumber, value: true }
        - { ref: $variance3.isNumber, value: false }
        - { ref: $variance3s.isNumber, value: false }
        - { ref: $variance4.isNumber, value: false }
        - { ref: $variance4s.isNumber, value: true }
        - { ref: $variance5.isNumber, value: false }
        - { ref: $variance5s.isNumber, value: false }
        - { ref: $std2.isNumber, value: false }
        - { ref: $std2s.isNumber, value: true }
        - { ref: $std3.isNumber, value: false }
        - { ref: $std3s.isNumber, value: false }
        - { ref: $std4.isNumber, value: false }
        - { ref: $std4s.isNumber, value: true }
        - { ref: $std5.isNumber, value: false }
        - { ref: $std5s.isNumber, value: false }
        - { ref: $mod1.isNumber, value: false }
        - { ref: $mod1s.isNumber, value: true }
        - { ref: $mod2.isNumber, value: false }
        - { ref: $mod2s.isNumber, value: true }
```

```yaml case
name: each function a formula may use has its value at a number, in a function and in a number
principle: function.evaluate
doenetML: |
    <setup>
      <function name="f0">abs(x)</function><number name="n0">$$f0(-2)</number><number name="d0">abs(-2)</number>
      <function name="f1">exp(x)</function><number name="n1">$$f1(0)</number><number name="d1">exp(0)</number>
      <function name="f2">log(x)</function><number name="n2">$$f2(1)</number><number name="d2">log(1)</number>
      <function name="f3">ln(x)</function><number name="n3">$$f3(1)</number><number name="d3">ln(1)</number>
      <function name="f4">log10(x)</function><number name="n4">$$f4(100)</number><number name="d4">log10(100)</number>
      <function name="f5">sign(x)</function><number name="n5">$$f5(-2)</number><number name="d5">sign(-2)</number>
      <function name="f6">sqrt(x)</function><number name="n6">$$f6(9)</number><number name="d6">sqrt(9)</number>
      <function name="f7">cbrt(x)</function><number name="n7">$$f7(8)</number><number name="d7">cbrt(8)</number>
      <function name="f8">nthroot(x,3)</function><number name="n8">$$f8(8)</number><number name="d8">nthroot(8,3)</number>
      <function name="f9">erf(x)</function><number name="n9">$$f9(0.5)</number><number name="d9">erf(0.5)</number>
      <function name="f10">cos(x)</function><number name="n10">$$f10(0)</number><number name="d10">cos(0)</number>
      <function name="f11">cosh(x)</function><number name="n11">$$f11(0)</number><number name="d11">cosh(0)</number>
      <function name="f12">acos(x)</function><number name="n12">$$f12(1)</number><number name="d12">acos(1)</number>
      <function name="f13">acosh(x)</function><number name="n13">$$f13(1)</number><number name="d13">acosh(1)</number>
      <function name="f14">arccos(x)</function><number name="n14">$$f14(1)</number><number name="d14">arccos(1)</number>
      <function name="f15">arccosh(x)</function><number name="n15">$$f15(1)</number><number name="d15">arccosh(1)</number>
      <function name="f16">cot(x)</function><number name="n16">$$f16(pi/4)</number><number name="d16">cot(pi/4)</number>
      <function name="f17">coth(x)</function><number name="n17">$$f17(1)</number><number name="d17">coth(1)</number>
      <function name="f18">acot(x)</function><number name="n18">$$f18(1)</number><number name="d18">acot(1)</number>
      <function name="f19">acoth(x)</function><number name="n19">$$f19(2)</number><number name="d19">acoth(2)</number>
      <function name="f20">arccot(x)</function><number name="n20">$$f20(1)</number><number name="d20">arccot(1)</number>
      <function name="f21">arccoth(x)</function><number name="n21">$$f21(2)</number><number name="d21">arccoth(2)</number>
      <function name="f22">csc(x)</function><number name="n22">$$f22(pi/2)</number><number name="d22">csc(pi/2)</number>
      <function name="f23">csch(x)</function><number name="n23">$$f23(1)</number><number name="d23">csch(1)</number>
      <function name="f24">acsc(x)</function><number name="n24">$$f24(1)</number><number name="d24">acsc(1)</number>
      <function name="f25">acsch(x)</function><number name="n25">$$f25(1)</number><number name="d25">acsch(1)</number>
      <function name="f26">arccsc(x)</function><number name="n26">$$f26(1)</number><number name="d26">arccsc(1)</number>
      <function name="f27">arccsch(x)</function><number name="n27">$$f27(1)</number><number name="d27">arccsch(1)</number>
      <function name="f28">sec(x)</function><number name="n28">$$f28(0)</number><number name="d28">sec(0)</number>
      <function name="f29">sech(x)</function><number name="n29">$$f29(0)</number><number name="d29">sech(0)</number>
      <function name="f30">asec(x)</function><number name="n30">$$f30(1)</number><number name="d30">asec(1)</number>
      <function name="f31">asech(x)</function><number name="n31">$$f31(1)</number><number name="d31">asech(1)</number>
      <function name="f32">arcsec(x)</function><number name="n32">$$f32(1)</number><number name="d32">arcsec(1)</number>
      <function name="f33">arcsech(x)</function><number name="n33">$$f33(1)</number><number name="d33">arcsech(1)</number>
      <function name="f34">sin(x)</function><number name="n34">$$f34(0)</number><number name="d34">sin(0)</number>
      <function name="f35">sinh(x)</function><number name="n35">$$f35(0)</number><number name="d35">sinh(0)</number>
      <function name="f36">asin(x)</function><number name="n36">$$f36(0)</number><number name="d36">asin(0)</number>
      <function name="f37">asinh(x)</function><number name="n37">$$f37(0)</number><number name="d37">asinh(0)</number>
      <function name="f38">arcsin(x)</function><number name="n38">$$f38(0)</number><number name="d38">arcsin(0)</number>
      <function name="f39">arcsinh(x)</function><number name="n39">$$f39(0)</number><number name="d39">arcsinh(0)</number>
      <function name="f40">tan(x)</function><number name="n40">$$f40(0)</number><number name="d40">tan(0)</number>
      <function name="f41">tanh(x)</function><number name="n41">$$f41(0)</number><number name="d41">tanh(0)</number>
      <function name="f42">atan(x)</function><number name="n42">$$f42(1)</number><number name="d42">atan(1)</number>
      <function name="f43">atan2(x,1)</function><number name="n43">$$f43(1)</number><number name="d43">atan2(1,1)</number>
      <function name="f44">atanh(x)</function><number name="n44">$$f44(0)</number><number name="d44">atanh(0)</number>
      <function name="f45">arctan(x)</function><number name="n45">$$f45(1)</number><number name="d45">arctan(1)</number>
      <function name="f46">arctanh(x)</function><number name="n46">$$f46(0)</number><number name="d46">arctanh(0)</number>
      <function name="f47">arg(x)</function><number name="n47">$$f47(2)</number><number name="d47">arg(2)</number>
      <function name="f48">min(x,3)</function><number name="n48">$$f48(1)</number><number name="d48">min(1,3)</number>
      <function name="f49">max(x,3)</function><number name="n49">$$f49(1)</number><number name="d49">max(1,3)</number>
      <function name="f50">mean(x,3)</function><number name="n50">$$f50(1)</number><number name="d50">mean(1,3)</number>
      <function name="f51">median(x,3,7)</function><number name="n51">$$f51(1)</number><number name="d51">median(1,3,7)</number>
      <function name="f52">floor(x)</function><number name="n52">$$f52(2.5)</number><number name="d52">floor(2.5)</number>
      <function name="f53">ceil(x)</function><number name="n53">$$f53(2.5)</number><number name="d53">ceil(2.5)</number>
      <function name="f54">round(x)</function><number name="n54">$$f54(2.4)</number><number name="d54">round(2.4)</number>
      <function name="f55">sum(x,3)</function><number name="n55">$$f55(1)</number><number name="d55">sum(1,3)</number>
      <function name="f56">prod(x,3)</function><number name="n56">$$f56(2)</number><number name="d56">prod(2,3)</number>
      <function name="f57">variance(x,3,8)</function><number name="n57">$$f57(1)</number><number name="d57">variance(1,3,8)</number>
      <function name="f58">std(x,3,8)</function><number name="n58">$$f58(1)</number><number name="d58">std(1,3,8)</number>
      <function name="f59">count(x,3)</function><number name="n59">$$f59(1)</number><number name="d59">count(1,3)</number>
      <function name="f60">mod(x,3)</function><number name="n60">$$f60(7)</number><number name="d60">mod(7,3)</number>
      <function name="f61">re(x)</function><number name="n61">$$f61(-2)</number><number name="d61">re(-2)</number>
      <function name="f63">im(x)</function><number name="n63">$$f63(-2)</number><number name="d63">im(-2)</number>
      <function name="f65">det(x)</function><number name="n65">$$f65(3)</number><number name="d65">det(3)</number>
      <function name="f66">trace(x)</function><number name="n66">$$f66(3)</number><number name="d66">trace(3)</number>
      <function name="f67">nPr(x,3)</function><number name="n67">$$f67(5)</number><number name="d67">nPr(5,3)</number>
      <function name="f68">nCr(x,3)</function><number name="n68">$$f68(5)</number><number name="d68">nCr(5,3)</number>
    </setup>
expect:
    references:
        - { ref: $n0, value: 2 }
        - { ref: $d0, value: 2 }
        - { ref: $n1, value: 1 }
        - { ref: $d1, value: 1 }
        - { ref: $n2, value: 0 }
        - { ref: $d2, value: 0 }
        - { ref: $n3, value: 0 }
        - { ref: $d3, value: 0 }
        - { ref: $n4, value: 2 }
        - { ref: $d4, value: 2 }
        - { ref: $n5, value: -1 }
        - { ref: $d5, value: -1 }
        - { ref: $n6, value: 3 }
        - { ref: $d6, value: 3 }
        - { ref: $n7, value: 2 }
        - { ref: $d7, value: 2 }
        - { ref: $n8, value: 2 }
        - { ref: $d8, value: 2 }
        - { ref: $n9, value: 0.5204998778130465 }
        - { ref: $d9, value: 0.5204998778130465 }
        - { ref: $n10, value: 1 }
        - { ref: $d10, value: 1 }
        - { ref: $n11, value: 1 }
        - { ref: $d11, value: 1 }
        - { ref: $n12, value: 0 }
        - { ref: $d12, value: 0 }
        - { ref: $n13, value: 0 }
        - { ref: $d13, value: 0 }
        - { ref: $n14, value: 0 }
        - { ref: $d14, value: 0 }
        - { ref: $n15, value: 0 }
        - { ref: $d15, value: 0 }
        - { ref: $n16, value: 1 }
        - { ref: $d16, value: 1 }
        - { ref: $n17, value: 1.3130352854993315 }
        - { ref: $d17, value: 1.3130352854993315 }
        - { ref: $n18, value: 0.7853981633974483 }
        - { ref: $d18, value: 0.7853981633974483 }
        - { ref: $n19, value: 0.5493061443340548 }
        - { ref: $d19, value: 0.5493061443340548 }
        - { ref: $n20, value: 0.7853981633974483 }
        - { ref: $d20, value: 0.7853981633974483 }
        - { ref: $n21, value: 0.5493061443340548 }
        - { ref: $d21, value: 0.5493061443340548 }
        - { ref: $n22, value: 1 }
        - { ref: $d22, value: 1 }
        - { ref: $n23, value: 0.8509181282393216 }
        - { ref: $d23, value: 0.8509181282393216 }
        - { ref: $n24, value: 1.5707963267948966 }
        - { ref: $d24, value: 1.5707963267948966 }
        - { ref: $n25, value: 0.881373587019543 }
        - { ref: $d25, value: 0.881373587019543 }
        - { ref: $n26, value: 1.5707963267948966 }
        - { ref: $d26, value: 1.5707963267948966 }
        - { ref: $n27, value: 0.881373587019543 }
        - { ref: $d27, value: 0.881373587019543 }
        - { ref: $n28, value: 1 }
        - { ref: $d28, value: 1 }
        - { ref: $n29, value: 1 }
        - { ref: $d29, value: 1 }
        - { ref: $n30, value: 0 }
        - { ref: $d30, value: 0 }
        - { ref: $n31, value: 0 }
        - { ref: $d31, value: 0 }
        - { ref: $n32, value: 0 }
        - { ref: $d32, value: 0 }
        - { ref: $n33, value: 0 }
        - { ref: $d33, value: 0 }
        - { ref: $n34, value: 0 }
        - { ref: $d34, value: 0 }
        - { ref: $n35, value: 0 }
        - { ref: $d35, value: 0 }
        - { ref: $n36, value: 0 }
        - { ref: $d36, value: 0 }
        - { ref: $n37, value: 0 }
        - { ref: $d37, value: 0 }
        - { ref: $n38, value: 0 }
        - { ref: $d38, value: 0 }
        - { ref: $n39, value: 0 }
        - { ref: $d39, value: 0 }
        - { ref: $n40, value: 0 }
        - { ref: $d40, value: 0 }
        - { ref: $n41, value: 0 }
        - { ref: $d41, value: 0 }
        - { ref: $n42, value: 0.7853981633974483 }
        - { ref: $d42, value: 0.7853981633974483 }
        - { ref: $n43, value: 0.7853981633974483 }
        - { ref: $d43, value: 0.7853981633974483 }
        - { ref: $n44, value: 0 }
        - { ref: $d44, value: 0 }
        - { ref: $n45, value: 0.7853981633974483 }
        - { ref: $d45, value: 0.7853981633974483 }
        - { ref: $n46, value: 0 }
        - { ref: $d46, value: 0 }
        - { ref: $n47, value: 0 }
        - { ref: $d47, value: 0 }
        - { ref: $n48, value: 1 }
        - { ref: $d48, value: 1 }
        - { ref: $n49, value: 3 }
        - { ref: $d49, value: 3 }
        - { ref: $n50, value: 2 }
        - { ref: $d50, value: 2 }
        - { ref: $n51, value: 3 }
        - { ref: $d51, value: 3 }
        - { ref: $n52, value: 2 }
        - { ref: $d52, value: 2 }
        - { ref: $n53, value: 3 }
        - { ref: $d53, value: 3 }
        - { ref: $n54, value: 2 }
        - { ref: $d54, value: 2 }
        - { ref: $n55, value: 4 }
        - { ref: $d55, value: 4 }
        - { ref: $n56, value: 6 }
        - { ref: $d56, value: 6 }
        - { ref: $n57, value: 13 }
        - { ref: $d57, value: 13 }
        - { ref: $n58, value: 3.605551275463989 }
        - { ref: $d58, value: 3.605551275463989 }
        - { ref: $n59, value: 2 }
        - { ref: $d59, value: 2 }
        - { ref: $n60, value: 1 }
        - { ref: $d60, value: 1 }
        - { ref: $n61, value: -2 }
        - { ref: $d61, value: -2 }
        - { ref: $n63, value: 0 }
        - { ref: $d63, value: 0 }
        - { ref: $n65, value: 3 }
        - { ref: $d65, value: 3 }
        - { ref: $n66, value: 3 }
        - { ref: $d66, value: 3 }
        - { ref: $n67, value: 60 }
        - { ref: $d67, value: 60 }
        - { ref: $n68, value: 10 }
        - { ref: $d68, value: 10 }
```

```yaml case
name: the determinant and the trace of a matrix are numbers, equal to their value
doenetML: |
    <p name="p"><number><math format="latex">\det\begin{pmatrix}1&2\\3&4\end{pmatrix}</math></number>|<number><math format="latex">\operatorname{trace}\begin{pmatrix}1&2\\3&4\end{pmatrix}</math></number>|<boolean><math format="latex">\det\begin{pmatrix}5&2\\3&4\end{pmatrix}</math> = 14</boolean>|<boolean><math format="latex">\operatorname{trace}\begin{pmatrix}1&2\\3&4\end{pmatrix}</math> = 5</boolean>|<boolean><math format="latex">\det\begin{pmatrix}5&2\\3&4\end{pmatrix}</math> = 15</boolean>|<number>det(3)</number>|<number>trace(3)</number></p>
    <function name="f"><math format="latex">\det\begin{pmatrix}x&2\\3&4\end{pmatrix}</math></function><function name="g"><math format="latex">\operatorname{trace}\begin{pmatrix}x&2\\3&4\end{pmatrix}</math></function>
    <p name="q">$$f(1) $$f(5) $$g(1)</p><p name="r"><boolean><math format="latex">\operatorname{trace}\begin{pmatrix}1&2\\3&4\end{pmatrix}</math> = 6</boolean></p>
expect: { showsOf: [{ name: p, shows: "-2|5|true|true|false|3|3" }, { name: q, shows: "-2 14 5" }, { name: r, shows: "false" }] }
```

```yaml case
name: min, max, round, floor, ceil, mod, abs and sign of numbers
doenetML: |
    <p><math simplify>min(3,17,5-4)</math>|<math simplify>max(3,17,5-4)</math>|<math simplify>min(1/2,1/3)</math>|<math simplify>max(0.5,1/3)</math>|<math simplify>round(2.5)</math>|<math simplify>round(-2.5)</math>|<math simplify>round(2.4)</math></p>
    <p><math simplify>floor(2.9)</math>|<math simplify>floor(-2.1)</math>|<math simplify>ceil(2.1)</math>|<math simplify>ceil(-2.1)</math>|<math simplify>mod(17,3)</math>|<math simplify>mod(-7,3)</math>|<math simplify>mod(7,-3)</math>|<math simplify>mod(7.5,2)</math></p>
    <p><math simplify>abs(-3)</math>|<math simplify>|-3/4|</math>|<math simplify>sign(-3)</math>|<math simplify>sign(0)</math>|<math simplify>2 round(2.4) + max(3,1)</math></p>
expect:
    shows: '1|17|\frac{1}{3}|0.5|3|-3|2 2|-3|3|-2|2|2|-2|1.5 3|\frac{3}{4}|-1|0|7'
```

```yaml case
name: floor and ceil of a value within roundoff of a whole number count it as that number
doenetML: <p><math simplify>floor(0.29*100)</math>|<math simplify>ceil(0.07*100)</math></p>
expect: { shows: "29|7" }
```

```yaml case
name: an argument with no numerical value leaves the function as written
doenetML: |
    <setup><math name="x">x</math><number name="a">3</number></setup>
    <p><math simplify>min(x,1)</math>|<math simplify>max($a,$x)</math>|<math simplify>round(x)</math>|<math simplify>floor(x)</math>|<math simplify>ceil(x)</math>|<math simplify>mod(x,3)</math>|<math simplify>abs(x)</math>|<math simplify>sum(x,y,x)</math>|<math simplify>mean(x,y)</math></p>
expect:
    shows: '\operatorname{min}(x, 1)|\operatorname{max}(3, x)|\operatorname{round}(x)|\lfloor x \rfloor|\lceil x \rceil|\operatorname{mod}(x, 3)||x||\operatorname{sum}(x, y, x)|\operatorname{mean}(x, y)'
```

```yaml case
name: the words that are functions, and words that are products of their letters
doenetML: |
    <p><math simplify>sqrt(16)</math>|<math simplify>cbrt(27)</math>|<math simplify>nthroot(16,4)</math>|<math simplify>exp(0)</math>|<math simplify>ln(e)</math>|<math simplify>log(e^2)</math>|<math simplify>log10(100)</math>|<math simplify>4!</math>|<math simplify>binom(5,3)</math>|<math simplify>nCr(5,3)</math>|<math simplify>nPr(5,3)</math></p>
    <p><math simplify>sin(0)</math>|<math simplify>cos(pi)</math>|<math simplify>tan(0)</math>|<math simplify>sec(0)</math>|<math simplify>csc(pi/2)</math>|<math simplify>cot(pi/4)</math>|<math simplify>arcsin(1)</math>|<math simplify>asin(1)</math>|<math simplify>arccos(1)</math>|<math simplify>acos(1)</math>|<math simplify>arctan(1)</math>|<math simplify>atan(1)</math>|<math simplify>arcsec(1)</math>|<math simplify>asec(1)</math>|<math simplify>arccsc(1)</math>|<math simplify>acsc(1)</math>|<math simplify>arccot(1)</math>|<math simplify>acot(1)</math></p>
    <p><math>product(2,3)</math>|<math>var(2,3)</math>|<math>stdev(2,3)</math>|<math>factorial(4)</math></p>
expect:
    shows: '4|3|2|1|1|2|2|24|10|10|60 0|-1|0|1|1|1|\frac{\pi}{2}|\frac{\pi}{2}|0|0|\frac{\pi}{4}|\frac{\pi}{4}|0|0|\frac{\pi}{2}|\frac{\pi}{2}|\frac{\pi}{4}|\frac{\pi}{4} p r o d u c t (2, 3)|v a r (2, 3)|s t d e v (2, 3)|f a c t o r i a l 4'
```

```yaml case
principle: [VALUES-1.1, VALUES-1.5, REFERENCES-2.4]
name: arguments written as references, as numbers inside, as a product, in LaTeX, and an extend that simplifies
doenetML: |
    <setup><number name="a">3</number><number name="b">17</number><number name="c">5-4</number><math name="f1" format="latex">\lfloor 55.3252326 \rfloor</math><math name="c1">ceil(log(31.1))</math></setup>
    <p><math>sum($a,$b,$c)</math>|<math simplify>sum($a,$b,$c)</math>|<math simplify>max(<number>3</number>,<number>17</number>,<number>5-4</number>)</math>|<math>sum(3 17 5-4)</math>|<math simplify>sum(3 17 5-4)</math>|<math simplify>count(3 17 5-4)</math>|<math simplify>min($a$b$c)</math>|<math simplify>mod($b,$a)</math></p>
    <p>$f1|<math extend="$f1" simplify/>|$c1|<math extend="$c1" simplify/>|<math format="latex" simplify>\lceil 2.1 \rceil</math></p>
expect:
    shows: '\operatorname{sum}(3, 17, 1)|21|17|\operatorname{sum}(3 17 5 - 4)|251|1|51|2 \lfloor 55.33 \rfloor|55|\lceil \log(31.1) \rceil|4|3'
```

```yaml case
principle: VALUES-1.5
name: a math written as an argument is its value, separated by commas or side by side
doenetML: <p><math>sum(<math>3</math>,<math>17</math>,<math>5-4</math>)</math>|<math simplify>sum(<math>3</math>,<math>17</math>,<math>5-4</math>)</math>|<math simplify>sum(<math>3</math><math>17</math>)</math>|<math simplify>max(<math>3</math>,<math>17</math>)</math>|<math simplify>mod(<math>17</math>,<math>3</math>)</math>|<math simplify>min(<math>3</math>,<math>17</math>,<math>5-4</math>)</math></p>
expect: { shows: '\operatorname{sum}( 3, 17, 5 - 4 )|21|51|17|2|1' }
```

```yaml case
name: a floor or ceil of a reference to a floor or ceil, and in LaTeX
doenetML: |
    <setup><math name="f1" format="latex">\lfloor 55.3252326 \rfloor</math><math name="c1">ceil(log(31.1))</math></setup>
    <p><math simplify>floor($f1/$c1)</math>|<math format="latex" simplify>\lfloor $f1/$c1 \rfloor</math>|<math simplify>ceil($c1/$f1)</math>|<math format="latex" simplify>\lceil $c1/$f1 \rceil</math></p>
expect: { shows: "13|13|1|1" }
```

```yaml case
principle: LISTS-1.7
name: a list given by reference gives its items, beside other arguments too
doenetML: |
    <setup><list name="l">3 1 2</list><list name="two">17 3</list><sequence name="s" from="2" to="5"/></setup>
    <p><math simplify>min($l)</math>|<math simplify>max($s)</math>|<math simplify>sum($l)</math>|<math simplify>mean($s)</math>|<math simplify>count($s)</math>|<math simplify>mod($two)</math>|<math simplify>sum(1, $l, 10)</math>|<math simplify>min($l, 0)</math>|<math>max($l)</math></p>
expect:
    shows: '1|5|6|\frac{7}{2}|4|2|17|0|\operatorname{max}(3, 1, 2)'
```

```yaml case
principle: LISTS-1.7
name: a group of several given to a function in a math is an error, with a blank there, with asList too
doenetML: |
    <setup><group name="g"><number>3</number><number>17</number></group><group name="h" asList><number>3</number><number>17</number></group><number name="a">5</number></setup>
    <p><math>sum($g)</math>|<math simplify>max($g)</math>|<math>mean($a, $g)</math>|<math>min($h)</math></p>
expect:
    shows: '\operatorname{sum}(＿) ⟦⟧|\operatorname{max}(＿) ⟦⟧|\operatorname{mean}(5, ＿) ⟦⟧|\operatorname{min}(＿) ⟦⟧'
    diagnostics:
        - { level: warning, marks: asList }
        - { level: error, marks: $g }
        - { level: error, marks: $g }
        - { level: error, marks: $g }
        - { level: error, marks: $h }
expectedFailures:
    js:
        ref: "#3311, #2747, #2845"
        reason: "no error, and no error box; a group is read as the product of its items, with asList as its items, and no warning"
        fails:
            - 'after the load: shows'
            - 'no warning at "asList"'
            - 'no error at "$g"'
            - 'no error at "$h"'
```

```yaml case
principle: VALUES-2.8
name: a number and a condition compute the functions with no simplify
doenetML: |
    <setup><list name="l">3 1 2</list><number name="n">2.6</number></setup>
    <p><number>min(3,17,1)</number>|<number>max(3,17,1)</number>|<number>round(2.5)</number>|<number>ceil(2.1)</number>|<number>floor(-2.1)</number>|<number>mod(17,3)</number>|<number>abs(-3)</number>|<number>sign(-3)</number></p>
    <p><number>sum(3,17,1)</number>|<number>prod(3,17,1)</number>|<number>mean(3,17,1)</number>|<number>median(3,17,1)</number>|<number>variance(3,17,1)</number>|<number>std(13,25,1)</number>|<number>count(3,17,1)</number>|<number>min($l)</number>|<number>sum($l)</number></p>
    <p><boolean>min(3,1) = 1</boolean>|<boolean>round($n) = 3</boolean>|<boolean>mod(17,3) = 2</boolean>|<boolean>abs(-2) = 2</boolean>|<boolean>ceil($n) = 3</boolean>|<boolean>max(2, $n) > 2.5</boolean>|<boolean>sum(1,2) = 3</boolean></p>
expect:
    shows: '1|17|3|3|-3|2|3|-1 21|51|7|3|76|12|3|1|6 true|true|true|true|true|true|true'
```

```yaml case
name: a function of an exact number is computed where the answer is exact, and otherwise left as written
doenetML: |
    <p><math simplify>floor(pi)</math>|<math simplify>ceil(e)</math>|<math simplify>round(pi)</math>|<math simplify>min(pi,3)</math>|<math simplify>max(pi,3)</math>|<math simplify>abs(-pi)</math>|<math simplify>sign(-pi)</math>|<math simplify>floor(sqrt(2))</math>|<math simplify>std(1,2)</math></p>
expect:
    shows: '3|3|3|3|\pi|\pi|-1|1|\operatorname{std}( 1, 2 )'
expectedFailures:
    js:
        ref: "#4834"
        reason: "left as written"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4835"
        reason: "left as written"
        fails:
            - "after the load: shows"
```

```yaml case
name: round with a second argument rounds to that many decimal places
doenetML: |
    <p><math simplify>round(3.14159,1)</math>|<math simplify>round(1234.5678,1)</math>|<math simplify>round(2.5,0)</math>|<number>round(3.14159,1)</number>|<math simplify>round(x,1)</math></p>
expect:
    shows: '3.1|1234.6|3|3.1|\operatorname{round}( x, 1 )'
expectedFailures:
    js:
        ref: "#4832"
        reason: "left as written; NaN in a number"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4832"
        reason: "left as written; NaN in a number"
        fails:
            - "after the load: shows"
```

```yaml case
principle: LISTS-1.7
name: a tuple or an array is one argument of count
doenetML: |
    <p><math simplify>count((1,2,3))</math>|<math simplify>count([3,17,5-4])</math>|<math simplify>count((1,2),3)</math>|<number>count((1,2,3))</number></p>
expect: { shows: "1|1|2|1" }
expectedFailures:
    js:
        ref: "#4836"
        reason: "counts the tuple's entries"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4837"
        reason: "counts the tuple's entries"
        fails:
            - "after the load: shows"
```

```yaml case
principle: VALUES-2.8
name: a floor or ceil in a number or a condition, of a value within roundoff of a whole number, counts it as that number
doenetML: <p><number>floor(0.29*100)</number>|<number>ceil(0.07*100)</number>|<boolean>floor(0.29*100) = 29</boolean></p>
expect: { shows: "29|7|true" }
expectedFailures:
    js:
        ref: "#4737"
        reason: "28, 8 and false: the floor and ceil of the floating-point value"
        fails:
            - "after the load: shows"
```

### math.scientific-notation: `parseScientificNotation` reads `2E3` as 2000

**Statement.** In the content, `E` is a letter, with no numerical value (`e` is Euler's number):
`2E3` is `2` times the symbol `E3`, and `<number>E</number>` is `NaN`. With
`parseScientificNotation`, a number followed by `E` and a whole number is that power of ten: `2E3`
is 2000, `2.5E3` is 2500 and `2E-3` is 0.002. A math written inside another takes the outer math's
`parseScientificNotation` unless it writes its own (INHERITANCE-1.8). It is written literally
(TYPES-2.5). (Two of them in one sum:
#3491.)

```yaml case
name: E is a letter unless parseScientificNotation
doenetML: |
    <p><math simplify>2E3+3E2</math>|<math parseScientificNotation>2E3</math>|<math parseScientificNotation>x+2E3</math>|<math parseScientificNotation>2.5E3</math>|<math parseScientificNotation>2E-3</math>|<math parseScientificNotation displaySmallAsZero="false">1E-15</math></p>
expect:
    shows: '3 \operatorname{E2} + 2 \operatorname{E3}|2000|x + 2000|2500|0.002|1 10^{-15}'
```

```yaml case
name: E has no numerical value
doenetML: <p><number>E</number>|<number>E+1</number>|<isNumber>E</isNumber>|<math simplify>E+E</math>|<number>1E-300</number></p>
expect: { shows: "NaN|NaN|false|2 E|NaN" }
expectedFailures:
    js:
        ref: "#4833"
        reason: "E is Euler's number"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4833"
        reason: "E is Euler's number"
        fails:
            - "after the load: shows"
```

```yaml case
name: in LaTeX, and with a plus sign, E is a letter unless parseScientificNotation
doenetML: |
    <p><math>2E+3</math>|<math parseScientificNotation>2E+3</math>|<math format="latex">2E3</math>|<math format="latex">2E+3</math>|<math format="latex" parseScientificNotation>2E3</math>|<math format="latex" parseScientificNotation>2E+3</math></p>
expect: { shows: '2 E + 3|2000|2 \operatorname{E3}|2 E + 3|2000|2000' }
```

```yaml case
name: an inner math's parseScientificNotation is its own
principle: INHERITANCE-1.8
doenetML: <p><math simplify><math parseScientificNotation>2E3</math>+3E2</math>|<math simplify parseScientificNotation><math parseScientificNotation="false">2E3</math>+3E2</math></p>
expect: { shows: '3 \operatorname{E2} + 2000|2 \operatorname{E3} + 300' }
```

```yaml case
name: in LaTeX, a math inside takes the outer math's parseScientificNotation unless it writes its own
principle: INHERITANCE-1.8
doenetML: |
    <p><math format="latex" simplify parseScientificNotation><math format="latex">2E3</math>+3E2</math>|<math format="latex" simplify parseScientificNotation><math format="latex" parseScientificNotation="false">2E3</math>+3E2</math></p>
expect: { shows: '2300|2 \operatorname{E3} + 300' }
```

```yaml case
name: in an attribute too, e is a letter, so an anchor of 1e3 is 1 times e3
principle: ATTRIBUTES-1.1
doenetML: <graph><math name="m" anchor="(1e3,2)">x</math></graph><p name="p">$m.anchor</p>
expect: { showsOf: [{ name: p, shows: '(\operatorname{e3}, 2)' }] }
```

## Simplifying

### math.simplify: `simplify` and its levels

**Statement.** A math isn't simplified unless it says so: `simplify="none"` (the default, also
`false`). `simplify` written alone, `full` or `true`, applies every simplification: numbers and
like terms are combined, a factor 1 or a term 0 dropped, terms and factors put in a standard
order, and numbers evaluated where the result is exact (`sqrt(40)` is `2 \sqrt{10}`, `i^2` is -1,
`1/0` is ∞). A number divided by zero is ∞ or -∞ by the signs written, a zero written `-0` or
multiplied by a negative number counting as negative: `-1/0` and `1/(-0)` are -∞, and `-1/(-0)` is
∞. A zero written `-0` is shown as written, `-0`, and simplified it is `0`. Products of sums aren't multiplied out (math.expand). `numbers` combines numbers,
drops a factor 1 and a term 0, and puts terms in the standard order, but doesn't combine like
terms; `numbersPreserveOrder` does the same but keeps the order written, so it combines only
numbers written next to each other (`1x^2-3+0x^2+4-2x^2-3+5x^2` is `x^2 + 1 - 2x^2 - 3 + 5x^2`); `normalizeOrder` only
reorders. The keyword is read in any case.

Matrices, vectors and tuples are treated alike. A full simplify adds, subtracts, and multiplies and
divides them by a number, entry by entry, and works out a product of a matrix with a matrix, a
vector or a tuple, or a power of a matrix, as math.expand says; a matrix and a tuple, or matrices of
different sizes, are left as a sum, and a product whose sizes don't fit is left as a product.
`numbers` and `numbersPreserveOrder` work none of this out: `2(5,6)`, a number times a matrix, and a
sum, a product or a power of matrices are left. Each level simplifies the entries as it does any
expression: with `numbers`, `(1+1, x+x)` is `(2, x + x)`.

`createVectors` changes nothing about how a tuple is shown or how it adds, and
`createIntervals` nothing about how it is shown, but they change what it means. A tuple written plainly, `(1,2)`, says neither, so in a
comparison it equals a vector or an open interval. With `createVectors`, `(1,2)` is a vector; with
`createIntervals`, `(1,2)` is an open interval and `[1,2]` a closed one; and a vector doesn't equal
an interval. An interval is left as it is in arithmetic: an interval plus a tuple stays a sum, a
number times an interval stays a product, and an interval plus itself is `2` times it. With both
attributes, `(1,2)` is a vector and `[1,2]` a closed interval. An interval has two ends, so a tuple
of three or more entries is still a tuple with `createIntervals`. `(1,2]` and `[1,2)` are intervals
with neither attribute, and `[1,2]`, with or without `createVectors`, equals a closed interval and
not a tuple or a vector. Both attributes reach a tuple written inside another.

```yaml case
name: the levels of simplify
doenetML: |
    <p><math>1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math></p>
    <p><math simplify="none">1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math></p>
    <p><math simplify>1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math></p>
    <p><math simplify="full">1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math></p>
    <p><math simplify="numbers">1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math></p>
    <p><math simplify="numberspreserveorder">1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math></p>
    <p><math simplify="normalizeorder">1x^2-3 +0x^2 + 4 -2x^2-3 + 5x^2</math></p>
    <p><math simplify="FULL">x+x</math>|<math simplify="true">x+x</math>|<math simplify="false">x+x</math></p>
expect:
    shows: '1 x^{2} - 3 + 0 x^{2} + 4 - 2 x^{2} - 3 + 5 x^{2} 1 x^{2} - 3 + 0 x^{2} + 4 - 2 x^{2} - 3 + 5 x^{2} 4 x^{2} - 2 4 x^{2} - 2 -2 x^{2} + x^{2} + 5 x^{2} - 2 x^{2} + 1 - 2 x^{2} - 3 + 5 x^{2} -2 x^{2} + 0 x^{2} + 1 x^{2} + 5 x^{2} - 3 - 3 + 4 2 x|2 x|x + x'
```

```yaml case
name: simplify from a boolean follows it
principle: ATTRIBUTES-1.2
doenetML: <booleanInput name="b"/><p name="p"><math simplify="$b">x+x</math></p>
expect:
    showsOf: [{ name: p, shows: "x + x" }]
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [{ name: p, shows: "2 x" }]
    - do: setBoolean
      name: b
      value: false
      expect:
          showsOf: [{ name: p, shows: "x + x" }]
```

```yaml case
name: a full simplify evaluates numbers exactly
doenetML: |
    <p><math simplify>sqrt(40)</math>|<math simplify>i^2</math>|<math simplify>i^3</math>|<math simplify>(1+i)(1-i)</math>|<math simplify>4!</math>|<math simplify>binom(5,3)</math>|<math simplify>log(e)</math>|<math simplify>log10(10)</math>|<math simplify>|-1| + abs(-1)</math>|<math simplify>- ((q t)/(3 s ))</math></p>
    <p><math simplify>1/0</math>|<math simplify>-1/0</math>|<math simplify>1/((0)(-1))</math>|<math simplify>-1/(-0)</math>|<math simplify>1/(-0)</math></p>
expect:
    shows: '2 \sqrt{10}|-1|-i|2|24|10|1|1|2|-\frac{q t}{3 s} \infty|-\infty|-\infty|\infty|-\infty'
```

```yaml case
name: -0 is shown as written, and simplified is 0
doenetML: <p><math>-0</math>|<math simplify>-0</math>|<math>0 - - 0</math>|<math simplify>0 - -0</math>|<math>-0+x</math></p>
expect: { shows: "-0|0|0 - -0|0|-0 + x" }
```

```yaml case
name: a plain tuple equals a vector or an interval; a vector doesn't equal an interval
doenetML: |
    <math name="t">(1,2)</math><math name="v" createVectors>(1,2)</math><math name="o" createIntervals>(1,2)</math><math name="c" createIntervals>[1,2]</math>
    <p><boolean>$t = $v</boolean>|<boolean>$t = $o</boolean>|<boolean>$v = $o</boolean>|<boolean>$o = $c</boolean>|<boolean>$v = ⟨1,2⟩</boolean>|<boolean>$o = (1,2)</boolean>|<boolean>$v = $t</boolean>|<boolean>$o = $v</boolean>|<boolean>$c = $v</boolean></p>
expect: { shows: "( 1, 2 ) ( 1, 2 ) ( 1, 2 ) [ 1, 2 ] true|true|false|false|true|true|true|false|false" }
```

```yaml case
name: createVectors and createIntervals change no display, createVectors no arithmetic, and an interval is left as it is
doenetML: |
    <math name="t">(a,b)</math><math name="v" createVectors>(c,d)</math><math name="i" createIntervals>(e,f)</math>
    <p><math simplify>$t+$v</math>|<math simplify>$t+$i</math>|<math simplify>3$i</math>|<math simplify>$i+$i</math></p>
expect: { shows: "( a, b ) ( c, d ) ( e, f ) ( a + c, b + d )|( a, b ) + ( e, f )|3 ( e, f )|2 ( e, f )" }
```

```yaml case
name: tuples, vectors and matrices combine entry by entry
doenetML: |
    <math name="t">(a,b)</math><math name="v">⟨p,q⟩</math><math name="M" format="latex">\begin{bmatrix}a&amp;b\\c&amp;d\end{bmatrix}</math><math name="c" format="latex">\begin{bmatrix}e\\f\end{bmatrix}</math>
    <p><math>$t+$t</math>|<math simplify>$t+$t</math>|<math simplify>$t-$v</math>|<math simplify>m$t</math>|<math simplify>m$v</math>|<math simplify>$M+$M</math>|<math simplify>$M-$M</math>|<math simplify>3$M</math>|<math simplify>$c+$t</math>|<math simplify>$M+$c</math></p>
expect:
    shows: '( a, b ) \langle p, q \rangle \begin{bmatrix} a & b \ c & d \end{bmatrix} \begin{bmatrix} e \ f \end{bmatrix} ( a, b ) + ( a, b )|( 2 a, 2 b )|( a - p, b - q )|( a m, b m )|\langle m p, m q \rangle|\begin{bmatrix} 2 a & 2 b \ 2 c & 2 d \end{bmatrix}|\begin{bmatrix} 0 & 0 \ 0 & 0 \end{bmatrix}|\begin{bmatrix} 3 a & 3 b \ 3 c & 3 d \end{bmatrix}|( a, b ) + \begin{bmatrix} e \ f \end{bmatrix}|\begin{bmatrix} e \ f \end{bmatrix} + \begin{bmatrix} a & b \ c & d \end{bmatrix}'
```

```yaml case
name: vectors, and tuples with createVectors, add, subtract and scale entry by entry, the number on either side
doenetML: |
    <setup><math name="t">(a,b)</math><math name="w" createVectors>(c,d)</math><math name="v">⟨p,q⟩</math></setup>
    <p><math simplify>$v+$v</math>|<math simplify>$w+$w</math>|<math simplify>$w-$v</math>|<math simplify>m$w</math>|<math simplify>$t m</math>|<math simplify>$v m</math>|<math simplify>m$t+$v*n</math></p>
expect:
    shows: '\langle 2 p, 2 q \rangle|(2 c, 2 d)|(c - p, d - q)|(c m, d m)|(a m, b m)|\langle m p, m q \rangle|(a m + n p, b m + n q)'
```

```yaml case
name: an interval stays as it is beside a vector, and times a symbol
doenetML: |
    <setup><math name="w" createVectors>(c,d)</math><math name="v">⟨p,q⟩</math><math name="i" createIntervals>(e,f)</math></setup>
    <p><math simplify>$i m</math>|<math expand>m$i</math>|<math simplify>$w+$i</math>|<math simplify>$v+$i</math></p>
expect: { shows: 'm (e, f)|m (e, f)|(c, d) + (e, f)|\langle p, q \rangle + (e, f)' }
```

```yaml case
name: two matrices of a size add, subtract and scale entry by entry, wherever they are in a sum; other sizes stay a sum
doenetML: |
    <setup>
        <math name="M" format="latex">\begin{bmatrix}a & b\\c & d\end{bmatrix}</math>
        <math name="B" format="latex">\begin{bmatrix}n & o\\p & q\end{bmatrix}</math>
        <math name="col" format="latex">\begin{bmatrix}e\\f\end{bmatrix}</math>
        <math name="row" format="latex">\begin{bmatrix}g & h\end{bmatrix}</math>
    </setup>
    <p><math simplify>$M+$B</math>|<math simplify>$M-$B</math>|<math simplify>$row+$row</math>|<math simplify>$row+(i,j)</math>|<math simplify>$M+$row</math>|<math simplify>$col+$row</math></p>
    <p><math simplify>$M+$col+$row+$row+$col+$M</math>|<math simplify>$M m</math>|<math simplify>m$row</math>|<math simplify>$M+m$B</math></p>
expect:
    shows: '\begin{bmatrix} a + n & b + o \ c + p & d + q \end{bmatrix}|\begin{bmatrix} a - n & b - o \ c - p & d - q \end{bmatrix}|\begin{bmatrix} 2 g & 2 h \end{bmatrix}|(i, j) + \begin{bmatrix} g & h \end{bmatrix}|\begin{bmatrix} g & h \end{bmatrix} + \begin{bmatrix} a & b \ c & d \end{bmatrix}|\begin{bmatrix} g & h \end{bmatrix} + \begin{bmatrix} e \ f \end{bmatrix} \begin{bmatrix} 2 g & 2 h \end{bmatrix} + \begin{bmatrix} 2 e \ 2 f \end{bmatrix} + \begin{bmatrix} 2 a & 2 b \ 2 c & 2 d \end{bmatrix}|\begin{bmatrix} a m & b m \ c m & d m \end{bmatrix}|\begin{bmatrix} g m & h m \end{bmatrix}|\begin{bmatrix} m n + a & m o + b \ m p + c & m q + d \end{bmatrix}'
```

```yaml case
name: complex numbers simplify and expand
principle: math.expand
doenetML: <p><math simplify>i^4</math>|<math simplify>aibici</math>|<math expand>(a+bi)(c+di)</math>|<math expand>(a+bi)(a-bi)</math></p>
expect: { shows: "1|-a b c i|a d i + b c i + a c - b d|a^{2} + b^{2}" }
```

```yaml case
name: the signs of a zero denominator written as a product, and -0 kept in a denominator and as a term
doenetML: |
    <p><math simplify>1/((-1)(-0))</math>|<math simplify>-1/((-1)(-0))</math>|<math simplify>-1/((0)(-1))</math>|<math simplify>1/((-1)(0))</math></p>
    <p><math>-6/-0</math>|<math>4 - <math>-0</math></math>|<math>0 + -0</math></p>
expect: { shows: '\infty|-\infty|\infty|-\infty -\frac{6}{-0}|4 - -0|0 - 0' }
```

```yaml case
name: a fraction simplified equals the one written
principle: boolean.symbolic-equality
doenetML: <setup><math name="m1">-((q t)/(3 s))</math></setup><p><math name="m2" simplify extend="$m1"/> <boolean symbolicEquality>$m1 = $m2</boolean></p>
expect: { shows: '-\frac{q t}{3 s} true' }
```

```yaml case
name: createVectors and createIntervals together, square and half-open brackets, a tuple of three, and tuples inside a tuple
doenetML: |
    <setup>
        <math name="v" createVectors>(1,2)</math><math name="o" createIntervals>(1,2)</math><math name="c" createIntervals>[1,2]</math><math name="t">(1,2)</math>
        <math name="bv" createVectors createIntervals>(1,2)</math><math name="bc" createVectors createIntervals>[1,2]</math>
        <math name="v3" createVectors>(1,2,3)</math><math name="i3" createIntervals>(1,2,3)</math>
        <math name="b">[1,2]</math><math name="bw" createVectors>[1,2]</math>
        <math name="h">(1,2]</math><math name="k">[1,2)</math><math name="ih" createIntervals>(1,2]</math>
        <math name="nv" createVectors>((1,2),3,4)</math><math name="ni" createIntervals>((1,2),3,4)</math><math name="nt">((1,2),3,4)</math>
    </setup>
    <p><boolean>$bv = $v</boolean>|<boolean>$bv = $o</boolean>|<boolean>$bc = $c</boolean>|<boolean>$bc = $v</boolean></p>
    <p>$h|$k|<boolean>$h = $ih</boolean>|<boolean>$h = $v</boolean>|<boolean>$k = $h</boolean>|<boolean>$k = $t</boolean>|<boolean>$h = $t</boolean></p>
    <p><boolean>$b = $c</boolean>|<boolean>$bw = $c</boolean>|<boolean>$b = $t</boolean>|<boolean>$b = $v</boolean>|<boolean>$bw = $v</boolean>|<boolean>$b = $o</boolean></p>
    <p><boolean>$i3 = $v3</boolean>|<boolean>$nv = $ni</boolean>|<boolean>$nt = $ni</boolean>|<boolean>$nt = $nv</boolean></p>
    <p><math simplify createVectors createIntervals>2(1,2)</math>|<math simplify createVectors createIntervals>2[1,2]</math>|<math simplify createIntervals>2(1,2,3)</math></p>
expect: { shows: "true|false|true|false (1, 2]|[1, 2)|true|false|false|false|false true|true|false|false|false|false true|false|true|true (2, 4)|2 [1, 2]|(2, 4, 6)" }
```

```yaml case
name: a full simplify adds, scales and multiplies matrices as it adds and scales vectors, and leaves a product whose sizes don't fit
doenetML: |
    <setup><math name="B" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><math name="c" format="latex">\begin{bmatrix}5\\6\end{bmatrix}</math></setup>
    <p><math simplify>$B/2</math>|<math simplify>(5,6)/2</math>|<math simplify>⟨5,6⟩/2</math>|<math simplify>2$B</math>|<math simplify>2(5,6)</math>|<math simplify>2⟨5,6⟩</math>|<math simplify>$B+$B</math>|<math simplify>(5,6)+(5,6)</math>|<math simplify>⟨5,6⟩+⟨5,6⟩</math>|<math simplify>$B$B</math>|<math simplify>$B^2</math>|<math simplify>$B$c</math>|<math simplify>$B(5,6,7)</math>|<math simplify>$c$c</math></p>
expect:
    shows: '\begin{bmatrix} \frac{1}{2} & 1 \ \frac{3}{2} & 2 \end{bmatrix}|(\frac{5}{2}, 3)|\langle \frac{5}{2}, 3 \rangle|\begin{bmatrix} 2 & 4 \ 6 & 8 \end{bmatrix}|(10, 12)|\langle 10, 12 \rangle|\begin{bmatrix} 2 & 4 \ 6 & 8 \end{bmatrix}|(10, 12)|\langle 10, 12 \rangle|\begin{bmatrix} 7 & 10 \ 15 & 22 \end{bmatrix}|\begin{bmatrix} 7 & 10 \ 15 & 22 \end{bmatrix}|\begin{bmatrix} 17 \ 39 \end{bmatrix}|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix} (5, 6, 7)|\begin{bmatrix} 5 \ 6 \end{bmatrix} \begin{bmatrix} 5 \ 6 \end{bmatrix}'
```

```yaml case
name: a full simplify multiplies a matrix with a vector or a tuple, on either side
doenetML: |
    <setup><math name="B" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><math name="c" format="latex">\begin{bmatrix}5\\6\end{bmatrix}</math></setup>
    <p><math simplify>$B(5,6)</math>|<math simplify>$B⟨5,6⟩</math>|<math simplify>(5,6)$B</math>|<math simplify>⟨5,6⟩$B</math></p>
expect:
    shows: '(17, 39)|\langle 17, 39 \rangle|(23, 34)|\langle 23, 34 \rangle'
expectedFailures:
    js:
        ref: "#4328"
        reason: "the product is left"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4327"
        reason: "the product is left"
        fails:
            - "after the load: shows"
```

```yaml case
name: simplify written as numbers does no arithmetic on vectors, nor on a matrix and a vector
doenetML: |
    <setup><math name="B" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><math name="c" format="latex">\begin{bmatrix}5\\6\end{bmatrix}</math></setup>
    <p><math simplify="numbers">(5,6)/2</math>|<math simplify="numbers">⟨5,6⟩/2</math>|<math simplify="numbers">2(5,6)</math>|<math simplify="numbers">2⟨5,6⟩</math>|<math simplify="numbers">(5,6)+(5,6)</math>|<math simplify="numbers">⟨5,6⟩+⟨5,6⟩</math>|<math simplify="numbers">$B(5,6)</math>|<math simplify="numbers">$B⟨5,6⟩</math>|<math simplify="numbers">(5,6)$B</math>|<math simplify="numbers">⟨5,6⟩$B</math>|<math simplify="numbers">$B(5,6,7)</math>|<math simplify="numbers">$c$c</math></p>
expect:
    shows: '\frac{(5, 6)}{2}|\frac{\langle 5, 6 \rangle}{2}|2 (5, 6)|2 \langle 5, 6 \rangle|(5, 6) + (5, 6)|\langle 5, 6 \rangle + \langle 5, 6 \rangle|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix} (5, 6)|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix} \langle 5, 6 \rangle|(5, 6) \begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}|\langle 5, 6 \rangle \begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix} (5, 6, 7)|\begin{bmatrix} 5 \ 6 \end{bmatrix} \begin{bmatrix} 5 \ 6 \end{bmatrix}'
```

```yaml case
name: simplify written as numbers does no arithmetic on matrices
doenetML: |
    <setup><math name="B" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><math name="c" format="latex">\begin{bmatrix}5\\6\end{bmatrix}</math></setup>
    <p><math simplify="numbers">$B/2</math>|<math simplify="numbers">2$B</math>|<math simplify="numbers">$B+$B</math>|<math simplify="numbers">$B$B</math>|<math simplify="numbers">$B^2</math>|<math simplify="numbers">$B$c</math></p>
expect:
    shows: '\frac{\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}}{2}|2 \begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix} + \begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix} \begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}^{2}|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix} \begin{bmatrix} 5 \ 6 \end{bmatrix}'
expectedFailures:
    js:
        ref: "#4328"
        reason: "sums, multiples, quotients and products of matrices are worked out"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4327"
        reason: "sums, multiples, quotients and products of matrices are worked out"
        fails:
            - "after the load: shows"
```

```yaml case
name: numbersPreserveOrder does no arithmetic on matrices or vectors
doenetML: |
    <setup><math name="B" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math><math name="c" format="latex">\begin{bmatrix}5\\6\end{bmatrix}</math></setup>
    <p><math simplify="numbersPreserveOrder">$B/2</math>|<math simplify="numbersPreserveOrder">(5,6)/2</math>|<math simplify="numbersPreserveOrder">⟨5,6⟩/2</math>|<math simplify="numbersPreserveOrder">2$B</math>|<math simplify="numbersPreserveOrder">2(5,6)</math>|<math simplify="numbersPreserveOrder">2⟨5,6⟩</math>|<math simplify="numbersPreserveOrder">$B+$B</math>|<math simplify="numbersPreserveOrder">(5,6)+(5,6)</math>|<math simplify="numbersPreserveOrder">⟨5,6⟩+⟨5,6⟩</math>|<math simplify="numbersPreserveOrder">$B$B</math>|<math simplify="numbersPreserveOrder">$B^2</math>|<math simplify="numbersPreserveOrder">$B$c</math>|<math simplify="numbersPreserveOrder">$B(5,6)</math>|<math simplify="numbersPreserveOrder">$B⟨5,6⟩</math>|<math simplify="numbersPreserveOrder">(5,6)$B</math>|<math simplify="numbersPreserveOrder">⟨5,6⟩$B</math>|<math simplify="numbersPreserveOrder">$B(5,6,7)</math>|<math simplify="numbersPreserveOrder">$c$c</math></p>
expect:
    shows: '\frac{\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}}{2}|\frac{(5, 6)}{2}|\frac{\langle 5, 6 \rangle}{2}|2 \begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}|2 (5, 6)|2 \langle 5, 6 \rangle|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix} + \begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}|(5, 6) + (5, 6)|\langle 5, 6 \rangle + \langle 5, 6 \rangle|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix} \begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}^{2}|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix} \begin{bmatrix} 5 \ 6 \end{bmatrix}|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix} (5, 6)|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix} \langle 5, 6 \rangle|(5, 6) \begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}|\langle 5, 6 \rangle \begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix} (5, 6, 7)|\begin{bmatrix} 5 \ 6 \end{bmatrix} \begin{bmatrix} 5 \ 6 \end{bmatrix}'
```

```yaml case
name: the entries of a tuple, a vector and a matrix are simplified as numbers and numbersPreserveOrder say, and of a vector and a matrix as a full simplify and normalizeOrder say
doenetML: |
    <setup><math name="N" format="latex">\begin{bmatrix}1+1 & x+x\\3 & 2+y+2\end{bmatrix}</math></setup>
    <p><math simplify="numbers">(1+1, x+x)</math>|<math simplify="numbers">⟨1+1, x+x⟩</math>|<math simplify="numbers">$N</math></p>
    <p><math simplify="numbersPreserveOrder">(1+1, x+x)</math>|<math simplify="numbersPreserveOrder">⟨1+1, x+x⟩</math>|<math simplify="numbersPreserveOrder">$N</math></p>
    <p><math simplify>⟨1+1, x+x⟩</math>|<math simplify>$N</math></p>
    <p><math simplify="normalizeOrder">⟨1+1, x+x⟩</math>|<math simplify="normalizeOrder">$N</math></p>
expect:
    shows: '(2, x + x)|\langle 2, x + x \rangle|\begin{bmatrix} 2 & x + x \ 3 & y + 4 \end{bmatrix} (2, x + x)|\langle 2, x + x \rangle|\begin{bmatrix} 2 & x + x \ 3 & 2 + y + 2 \end{bmatrix} \langle 2, 2 x \rangle|\begin{bmatrix} 2 & 2 x \ 3 & y + 4 \end{bmatrix} \langle 1 + 1, x + x \rangle|\begin{bmatrix} 1 + 1 & x + x \ 3 & y + 2 + 2 \end{bmatrix}'
```

```yaml case
name: the entries of a plain tuple are simplified as a full simplify and normalizeOrder say
doenetML: <p><math simplify>(1+1, x+x)</math>|<math simplify="normalizeOrder">(1+1, x+x)</math></p>
expect: { shows: "(2, 2 x)|(1 + 1, x + x)" }
```

### math.expand: `expand` multiplies out

**Statement.** `expand` multiplies out products and powers of sums, and simplifies the result as
a full `simplify` does: `(x-3)(2x+4)` is `2x^2 - 2x - 12`. A matrix times a matrix, a tuple or a
vector is multiplied out by the rules of matrix products, and a tuple or a vector times a matrix
as a row: `(e, f)` times `[[a, b], [c, d]]` is `(a e + c f, b e + d f)`. A row matrix times a column matrix
is a matrix of one entry, and two matrices whose sizes don't fit (a column times a column) stay a
product. A matrix, a vector or a tuple multiplied or divided by a number is worked out entry by
entry, and a power of a square matrix as a product of it with itself. Without `expand`, a
product of sums stays as written; a full `simplify` works out the products of matrices too
(math.simplify).

```yaml case
name: expand multiplies out and simplifies
doenetML: |
    <p><math>(x-3)(2x+4)</math>|<math expand="true">(x-3)(2x+4)</math>|<math expand>(x-3)(2x+4) - (3x+5)(7-x)</math>|<math expand>2(1-x)(1+x)(-2)</math>|<math simplify="none" expand>(x+1)(x+1)</math></p>
expect:
    shows: '(x - 3) (2 x + 4)|2 x^{2} - 2 x - 12|5 x^{2} - 18 x - 47|4 x^{2} - 4|x^{2} + 2 x + 1'
```

```yaml case
name: expand multiplies matrices
doenetML: |
    <math name="M" format="latex">\begin{bmatrix}a&amp;b\\c&amp;d\end{bmatrix}</math><math name="t">(e,f)</math><math name="v">⟨e,f⟩</math>
    <p><math>$M$t</math>|<math expand>$M$t</math>|<math expand>$M^2</math>|<math expand>$t$M</math>|<math expand>$M$v</math>|<math expand>$v$M</math></p>
expect:
    shows: '\begin{bmatrix} a & b \ c & d \end{bmatrix} ( e, f ) \langle e, f \rangle \begin{bmatrix} a & b \ c & d \end{bmatrix} ( e, f )|( a e + b f, c e + d f )|\begin{bmatrix} a^{2} + b c & a b + b d \ a c + c d & b c + d^{2} \end{bmatrix}|( a e + c f, b e + d f )|\langle a e + b f, c e + d f \rangle|\langle a e + c f, b e + d f \rangle'
```

```yaml case
name: expand multiplies a number into a tuple, a vector or a matrix
doenetML: |
    <setup><math name="t">(a,b)</math><math name="v">⟨p,q⟩</math><math name="M" format="latex">\begin{bmatrix}a & b\\c & d\end{bmatrix}</math></setup>
    <p><math expand>m$t</math>|<math expand>m$v</math>|<math expand>m$t+$v*n</math>|<math expand>m$M</math></p>
expect:
    shows: '(a m, b m)|\langle m p, m q \rangle|(a m + n p, b m + n q)|\begin{bmatrix} a m & b m \ c m & d m \end{bmatrix}'
```

```yaml case
name: expand multiplies different matrices, rows, columns and a vector in the order written
doenetML: |
    <setup>
        <math name="M" format="latex">\begin{bmatrix}a & b\\c & d\end{bmatrix}</math>
        <math name="B" format="latex">\begin{bmatrix}e & f\\g & h\end{bmatrix}</math>
        <math name="col" format="latex">\begin{bmatrix}i\\j\end{bmatrix}</math>
        <math name="row" format="latex">\begin{bmatrix}m & n\end{bmatrix}</math>
        <math name="w" createVectors>(g,h)</math>
    </setup>
    <p><math expand>$M$B</math>|<math expand>$B$M</math>|<math expand>$col$row</math>|<math expand>$M$col$row</math>|<math expand>$M$w</math>|<math expand>$w$M</math></p>
expect:
    shows: '\begin{bmatrix} a e + b g & a f + b h \ c e + d g & c f + d h \end{bmatrix}|\begin{bmatrix} a e + c f & b e + d f \ a g + c h & b g + d h \end{bmatrix}|\begin{bmatrix} i m & i n \ j m & j n \end{bmatrix}|\begin{bmatrix} a i m + b j m & a i n + b j n \ c i m + d j m & c i n + d j n \end{bmatrix}|(a g + b h, c g + d h)|(a g + c h, b g + d h)'
```

```yaml case
name: matrices whose sizes don't fit stay a product, and a row times a column is a matrix of one entry
doenetML: |
    <setup>
        <math name="M" format="latex">\begin{bmatrix}a & b\\c & d\end{bmatrix}</math>
        <math name="col" format="latex">\begin{bmatrix}i\\j\end{bmatrix}</math>
        <math name="row" format="latex">\begin{bmatrix}m & n\end{bmatrix}</math>
    </setup>
    <p><math expand>$col$col</math>|<math expand>$row$row</math>|<math expand>$M$row</math>|<math expand>$col$M</math>|<math expand>$M(e,f,g)</math>|<math expand>$row$col</math></p>
expect:
    shows: '\begin{bmatrix} i \ j \end{bmatrix} \begin{bmatrix} i \ j \end{bmatrix}|\begin{bmatrix} m & n \end{bmatrix} \begin{bmatrix} m & n \end{bmatrix}|\begin{bmatrix} a & b \ c & d \end{bmatrix} \begin{bmatrix} m & n \end{bmatrix}|\begin{bmatrix} i \ j \end{bmatrix} \begin{bmatrix} a & b \ c & d \end{bmatrix}|\begin{bmatrix} a & b \ c & d \end{bmatrix} (e, f, g)|\begin{bmatrix} i m + j n \end{bmatrix}'
```

```yaml case
name: expand divides a matrix, a vector and a tuple by a number alike
doenetML: |
    <setup><math name="B" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math></setup>
    <p><math expand>$B/2</math>|<math expand>(5,6)/2</math>|<math expand>⟨5,6⟩/2</math></p>
expect: { shows: '\begin{bmatrix} \frac{1}{2} & 1 \ \frac{3}{2} & 2 \end{bmatrix}|(\frac{5}{2}, 3)|\langle \frac{5}{2}, 3 \rangle' }
expectedFailures:
    js:
        ref: "#4328"
        reason: "a tuple or a vector divided by a number is left, though a matrix is divided"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4327"
        reason: "a tuple or a vector divided by a number is left, though a matrix is divided"
        fails:
            - "after the load: shows"
```

### math.assumptions: what a full simplify may assume

**Statement.** `assumptions` lists what a full `simplify` may assume about the symbols: relations
(`x > 0`) and memberships (`x elementof R`, `x ∈ R`), joined by `and`. Without one, a step that is
true only under an assumption isn't taken: `sqrt(x^2)` stays as it is; given `x > 0` it is `x`,
and given that `x` is real, `|x|`. A cube root or another odd root of a power is taken back only
under an assumption too.

What can be taken out of a root is, with the rest left inside. A number is taken out with no
assumption (`sqrt(32x)` is `4 sqrt(2x)`), and so is a minus sign from an odd root (`cbrt(-24x^6)`
is `-2 cbrt(3x^6)`). A power of a symbol is taken out only under an assumption: given that `x` is
real, `cbrt(-24x^6)` is `-2x^2 cbrt(3)`, and an odd power taken out of an even root is in absolute
value (`nthroot(128x^6, 6)` is `2|x| nthroot(2, 6)`), which `x > 0` makes `x`.

```yaml case
name: a square root of a square, under assumptions
doenetML: |
    <math name="m1">sqrt(x^2)</math>
    <p><math simplify extend="$m1"/>|<math simplify extend="$m1" assumptions="x > 0"/>|<math simplify extend="$m1" assumptions="x elementof R"/>|<math simplify extend="$m1" assumptions="x ∈ R"/>|<math simplify assumptions="x > 0 and y > 0">sqrt(x^2 y^2)</math></p>
    <p><math simplify>cbrt(x^3)</math>|<math simplify assumptions="x elementof R">cbrt(x^3)</math>|<math simplify>nthroot(x^5, 5)</math>|<math simplify assumptions="x > 0">nthroot(x^5, 5)</math></p>
expect:
    shows: '\sqrt{x^{2}} \sqrt{x^{2}}|x||x|||x||x y \sqrt[3]{x^{3}}|x|\sqrt[5]{x^{5}}|x'
```

```yaml case
name: a number, and a sign of an odd root, are taken out of a root with no assumption, and a power only under one
doenetML: |
    <p><math simplify>sqrt(x^4)</math>|<math simplify>sqrt(32 x^2 y^5)</math>|<math simplify>cbrt(-24x^6)</math>|<math simplify>nthroot(128x^6, 6)</math>|<math simplify>nthroot(a^7 b^6 c^28, 5)</math></p>
    <p><math simplify assumptions="x elementof R">sqrt(x^4)</math>|<math simplify assumptions="x elementof R and y elementof R">sqrt(32 x^2 y^5)</math>|<math simplify assumptions="x elementof R">cbrt(-24x^6)</math>|<math simplify assumptions="x elementof R and y elementof R">cbrt(32 x^2 y^5)</math>|<math simplify assumptions="x elementof R">nthroot(128x^6, 6)</math></p>
    <p><math simplify assumptions="x > 0 and y > 0">sqrt(32 x^2 y^5)</math>|<math simplify assumptions="x > 0">nthroot(128x^6, 6)</math>|<math simplify assumptions="x > 0 and y > 0">nthroot(32 x^2 y^5, 4)</math>|<math simplify assumptions="a > 0 and b > 0 and c > 0">nthroot(a^7 b^6 c^28, 5)</math></p>
expect:
    shows: '\sqrt{x^{4}}|4 \sqrt{2 x^{2} y^{5}}|-2 \sqrt[3]{3 x^{6}}|2 \sqrt[6]{2 x^{6}}|\sqrt[5]{a^{7} b^{6} c^{28}} x^{2}|4 y^{2} |x| \sqrt{2 y}|-2 x^{2} \sqrt[3]{3}|2 y \sqrt[3]{4 x^{2} y^{2}}|2 |x| \sqrt[6]{2} 4 x y^{2} \sqrt{2 y}|2 x \sqrt[6]{2}|2 y \sqrt[4]{2 x^{2} y}|a b c^{5} \sqrt[5]{a^{2} b c^{3}}'
```

```yaml case
name: roots written in LaTeX, a number and a sign taken out
doenetML: |
    <p><math format="latex">\sqrt[3]{-24x^6}</math>|<math format="latex" simplify>\sqrt[3]{-24x^6}</math>|<math format="latex" simplify assumptions="x ∈ R">\sqrt[6]{128x^6}</math></p>
expect: { shows: '\sqrt[3]{-24 x^{6}}|-2 \sqrt[3]{3 x^{6}}|2 |x| \sqrt[6]{2}' }
```

```yaml case
name: an assumption is read with the math's own splitSymbols, so one about xy is about the one symbol
principle: ATTRIBUTES-1.1
doenetML: <p><math simplify splitSymbols="false" assumptions="xy > 0">sqrt(xy^2)</math>|<math simplify splitSymbols="false">sqrt(xy^2)</math></p>
expect: { shows: "\\operatorname{xy}|\\sqrt{\\operatorname{xy}^{2}}" }
expectedFailures:
    js:
        ref: "#4428"
        reason: "the assumption is not used"
        fails:
            - "after the load: shows"
```

```yaml case
name: the assumptions property is the relation read, about the one symbol xy with splitSymbols false and about the product of x and y without
principle: ATTRIBUTES-1.1
doenetML: <setup><math name="a" splitSymbols="false" assumptions="xy > 0">xy</math><math name="b" assumptions="xy > 0">xy</math></setup><p>$a.assumptions|$b.assumptions</p>
expect: { shows: "\\operatorname{xy} > 0|x y > 0" }
```

## How it is shown

### math.rounding: numbers are shown rounded; the value isn't

**Statement.** A math is shown with each number in it rounded, and its value keeps every digit. With
neither `displayDigits` nor `displayDecimals` written, a number is rounded to 3 significant digits
or to 2 decimals, whichever keeps more digits. `displayDigits` alone rounds to that many significant
digits, and `displayDecimals` alone to that many decimals; written together, the one that keeps more
digits wins. `displayDecimals` may be negative, rounding to tens, hundreds and so on: `-3` shows
`35203423.02` as `35203000`. A setting whose value isn't a number counts as not written where the
other one is a number. Where neither is a number, a number is rounded by default, as if neither were
written, with a diagnostic at each setting written that isn't a number, two when both are
(DIAGNOSTICS-2.8, DIAGNOSTICS-2.4): a warning where the DoenetML decides its value, an info, at
load, where a reader could make it so (DIAGNOSTICS-2.9). They are display settings: they travel with
the value and pass down from a container (INHERITANCE-1.8, VALUES-2.1), and may follow a value. A
math whose whole content is one math or number, written there or a reference, takes its settings
unless it writes its own (VALUES-2.1).

```yaml case
name: the default rounding, displayDigits and displayDecimals
doenetML: |
    <p><math name="a">621802.3520303639164826281</math>|<math>31.3835205397397634 x + 4pi</math>|<math>1.001</math>|<math>0.3004 x + 4pi</math></p>
    <p><math displayDigits="5">621802.3520303639164826281</math>|<math displayDigits="5">31.3835205397397634 x + 4pi</math>|<math displayDecimals="5">621802.3520303639164826281</math>|<math displayDecimals="5">31.3835205397397634 x + 4pi</math></p>
    <p><math displayDigits="5" displayDecimals="1">31.3835205397397634 x</math>|<math displayDigits="2" displayDecimals="4">31.3835205397397634 x</math></p>
expect:
    shows: '621802.35|31.38 x + 4 \pi|1|0.3 x + 4 \pi 621800|31.384 x + 4 \pi|621802.35203|31.38352 x + 4 \pi 31.384 x|31.3835 x'
    references:
        - { ref: $a, value: 621802.3520303639 }
```

```yaml case
name: displayDigits follows a value
doenetML: |
    <math name="n">35203423.02352343201</math>
    <mathInput name="d" prefill="3"/>
    <p><math extend="$n" displayDigits="$d"/></p>
expect: { shows: "35203423.02 [3] 35200000", diagnostics: [{ level: info, marks: 'displayDigits="$d"' }] }
steps:
    - do: typeMath
      name: d
      value: "10"
      expect: { shows: "35203423.02 [10] 35203423.02" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "displayDigits=\"$d\""'
```

```yaml case
name: a negative displayDecimals, and a setting that isn't a number
doenetML: |
    <math name="n">35203423.02352343201</math>
    <mathInput name="d" prefill="x"/>
    <p><math extend="$n" displayDecimals="-3"/>|<math extend="$n" displayDigits="$d" displayDecimals="-3"/>|<math extend="$n" displayDigits="$d" displayDecimals="1"/></p>
expect: { shows: "35203423.02 [x] 35203000|35203000|35203423", diagnostics: [{ level: info, marks: 'displayDigits="$d"' }, { level: info, marks: 'displayDigits="$d"' }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "displayDigits=\"$d\""'
```

```yaml case
name: a setting from an input that isn't a number, with no other, rounds by default, with an info
doenetML: |
    <math name="n">35203423.02352343201</math>
    <mathInput name="d" prefill="x"/>
    <p><math extend="$n" displayDigits="$d"/></p>
expect:
    shows: "35203423.02 [x] 35203423.02"
    diagnostics:
        - { level: info, marks: 'displayDigits="$d"' }
steps:
    - do: typeMath
      name: d
      value: "2"
      expect: { shows: "35203423.02 [2] 35000000" }
expectedFailures:
    js:
        ref: "#3494, #3949"
        reason: "every digit is shown, 35203423.02352343201, with no warning; no info at load where a reader could cause it"
        fails:
            - 'after the load: shows'
            - 'no info at "displayDigits=\"$d\""'
```

```yaml case
name: two settings from inputs that aren't numbers round by default, with an info at each
doenetML: |
    <math name="n">35203423.02352343201</math>
    <mathInput name="d" prefill="x"/>
    <mathInput name="e" prefill="y"/>
    <p><math extend="$n" displayDigits="$d" displayDecimals="$e"/></p>
expect:
    shows: "35203423.02 [x] [y] 35203423.02"
    diagnostics:
        - { level: info, marks: 'displayDigits="$d"' }
        - { level: info, marks: 'displayDecimals="$e"' }
steps:
    - do: typeMath
      name: e
      value: "-3"
      expect: { shows: "35203423.02 [x] [-3] 35203000" }
expectedFailures:
    js:
        ref: "#3494, #3949"
        reason: "every digit is shown, 35203423.02352343201, with no warning; no info at load where a reader could cause it"
        fails:
            - 'after the load: shows'
            - 'no info at "displayDigits=\"$d\""'
            - 'no info at "displayDecimals=\"$e\""'
```

```yaml case
name: displayDigits of 0, and a displayDecimals that isn't a number, beside a setting that is
doenetML: |
    <setup><math name="n">35203423.02352343201</math></setup>
    <mathInput name="d" prefill="1"/><mathInput name="e" prefill="y"/>
    <p name="p"><math extend="$n" displayDigits="$d" displayDecimals="$e"/></p>
expect: { showsOf: [{ name: p, shows: "40000000" }], diagnostics: [{ level: info, marks: 'displayDigits="$d"' }, { level: info, marks: 'displayDecimals="$e"' }] }
steps:
    - { do: typeMath, name: e, value: "-8", expect: { showsOf: [{ name: p, shows: "40000000" }] } }
    - { do: typeMath, name: d, value: "0", expect: { showsOf: [{ name: p, shows: "0" }] } }
    - { do: typeMath, name: e, value: "-6", expect: { showsOf: [{ name: p, shows: "35000000" }] } }
    - { do: typeMath, name: d, value: "12", expect: { showsOf: [{ name: p, shows: "35203423.0235" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "displayDigits=\"$d\""'
            - 'no info at "displayDecimals=\"$e\""'
```

### math.pad-zeros: `padZeros` writes the zeros rounding leaves off

**Statement.** With `padZeros`, a number is written with trailing zeros up to the digits or
decimals it is rounded to (math.rounding): `62.1` is `62.100` with `displayDigits="5"`, `62.10000`
with `displayDecimals="5"`, and `62.10` by default.

```yaml case
name: padZeros writes trailing zeros
doenetML: |
    <p><math displayDigits="5" padZeros>62.1</math>|<math displayDigits="5" padZeros>162.1*10^(-3)</math>|<math displayDigits="5" padZeros>1.3 x + 4pi</math>|<math displayDecimals="5" padZeros>62.1</math>|<math displayDecimals="5" padZeros>1.3 x + 4pi</math>|<math displayDigits="5">62.1</math>|<math padZeros>62.1</math></p>
expect:
    shows: '62.100|162.10 10^{-3}|1.3000 x + 4.0000 \pi|62.10000|1.30000 x + 4.00000 \pi|62.1|62.10'
```

```yaml case
name: padZeros pads to the setting that keeps more digits
doenetML: <p><math displayDigits="5" displayDecimals="1" padZeros>62.1</math>|<math displayDigits="5" displayDecimals="1" padZeros>1.3x+4pi</math></p>
expect: { shows: '62.100|1.3000 x + 4.0000 \pi' }
```

### math.small-as-zero: a number smaller than `displaySmallAsZero` is shown as 0

**Statement.** A number smaller in size than `displaySmallAsZero` is shown as `0`: `10^{-14}` by
default, or `true`; `false` shows every number; a number gives the size. Its value is unchanged:
`<math parseScientificNotation>1E-15</math>` is shown `0`, and `10^15` times it is `1`.

```yaml case
name: small numbers are shown as zero, and their value is kept
doenetML: |
    <p><math parseScientificNotation displaySmallAsZero="false">2x + (1E-15)y</math>|<math parseScientificNotation>2x + (1E-15)y</math>|<math parseScientificNotation>2x + (1E-13)y</math>|<math parseScientificNotation displaySmallAsZero>2x + (1E-15)y</math>|<math parseScientificNotation displaySmallAsZero>2x + (1E-13)y</math>|<math parseScientificNotation displaySmallAsZero="1E-12">2x + (1E-13)y</math></p>
    <math name="s" parseScientificNotation>1E-15</math>
    <p><math simplify>10^15 $s</math></p>
expect:
    shows: '2 x + 1 10^{-15} y|2 x + 0 y|2 x + 1 10^{-13} y|2 x + 0 y|2 x + 1 10^{-13} y|2 x + 0 y 0 1'
```

```yaml case
name: the displaySmallAsZero property is the size, 0 for false and 10^(-14) for true
principle: PROPERTIES-2.1
doenetML: <math name="a" displaySmallAsZero="false">x</math><math name="b">x</math><math name="c" displaySmallAsZero="1E-12">x</math>
expect:
    references:
        - { ref: $a.displaySmallAsZero, value: 0 }
        - { ref: $b.displaySmallAsZero, value: 1.0e-14 }
        - { ref: $c.displaySmallAsZero, value: 1.0e-12 }
```

### math.scientific-display: very large and very small numbers are shown in scientific notation

**Statement.** A number of size `10^{21}` or more, or less than `10^{-6}`, is shown in scientific
notation, `7 · 10^{-12}`; others are written out. `avoidScientificNotation` writes every number
out.

```yaml case
name: scientific notation, unless avoidScientificNotation
doenetML: |
    <p><math>0.000001 x</math>|<math>0.0000001 x</math>|<math>100000000000000000000 x</math>|<math>1000000000000000000000 x</math></p>
    <p><math>0.000000000007 x^2</math>|<math avoidScientificNotation>0.000000000007 x^2</math>|<math>2000000000000000000000 x^2</math>|<math avoidScientificNotation>2000000000000000000000 x^2</math></p>
expect:
    shows: '0.000001 x|1 10^{-7} x|100000000000000000000 x|1 10^{21} x 7 10^{-12} x^{2}|0.000000000007 x^{2}|2 10^{21} x^{2}|2000000000000000000000 x^{2}'
```

```yaml case
name: avoidScientificNotation is turned off on an extend
principle: REFERENCES-1.5
doenetML: <setup><math name="m" avoidScientificNotation>0.000000000007 x^2</math></setup><p><math extend="$m"/>|<math extend="$m" avoidScientificNotation="false"/></p>
expect: { shows: "0.000000000007 x^{2}|7 10^{-12} x^{2}" }
```

### math.display-blanks: a missing part of the expression is shown as `＿`

**Statement.** A part of the expression that is missing (an empty exponent `x^()`, a missing
operand `2+2+` or `x+`, an empty entry `(,]`) is shown as `＿`; `displayBlanks="false"` shows nothing in
its place. It may follow a value. An operator written in the DoenetML with nothing on one side, such
as `<math>8/</math>`, `2+`, `x^` or `x+=`, is a warning at the math, as it is likely a typo (an ion's charge, `Na^+`, is no such operator:
math.notation); one typed
by a reader into an input gives no diagnostic (DIAGNOSTICS-2.2), and neither does one in a
`<mathInput>`'s `prefill` (`prefill="/x"`), which is the reader's starting entry, taken as if typed.
A leading subscript or superscript, as in the isotope `_6^14C` or in `^14C`, is not an operator with
nothing on one side: it is shown with a blank before it, `＿_{6}^{14} C`, with no diagnostic.
An empty pair of brackets, the `()`
in `2+()+5` or the empty entry in `(,]`, is a blank written on purpose: no diagnostic. A `<number>`
warns at any blank written in it, as its value can't hold one (number.content).

```yaml case
name: missing parts are shown as blanks, unless displayBlanks is false
doenetML: |
    <p><math>x^() + /2</math>|<math>2+2+</math>|<math>(,]</math>|<math>2+()+5</math>|<math displayBlanks="false">x^() + /2</math>|<math displayBlanks="false">2+()+5</math></p>
expect:
    shows: 'x^{＿} + \frac{＿}{2}|2 + 2 + ＿|( ＿, ＿ ]|2 + ＿ + 5|x^{} + \frac{}{2}|2 + + 5'
    diagnostics:
        - { level: warning, marks: <math>x^() + /2</math> }
        - { level: warning, marks: <math>2+2+</math> }
        - { level: warning, marks: <math displayBlanks="false">x^() + /2</math> }
expectedFailures:
    js:
        ref: "#3509"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<math>x^() + /2</math>"'
            - 'after the load: no warning at "<math>2+2+</math>"'
            - 'after the load: no warning at "<math displayBlanks=\"false\">x^() + /2</math>"'
```

```yaml case
name: a leading subscript or superscript is shown with a blank before it, with no diagnostic
doenetML: <p><math>_6^14C</math>|<math>^14C</math>|<math>_6C</math></p>
expect: { shows: '＿_{6}^{14} C|＿^{14} C|＿_{6} C' }
```

```yaml case
name: a single term followed by an operator has a blank after it
doenetML: <p><math>x+</math>|<math>2+</math>|<math>x-</math>|<math>2x+</math>|<math>x+y+</math></p>
expect:
    shows: 'x + ＿|2 + ＿|x - ＿|2 x + ＿|x + y + ＿'
    diagnostics:
        - { level: warning, marks: <math>x+</math> }
        - { level: warning, marks: <math>2+</math> }
        - { level: warning, marks: <math>x-</math> }
        - { level: warning, marks: <math>2x+</math> }
        - { level: warning, marks: <math>x+y+</math> }
expectedFailures:
    js:
        ref: "#3490"
        reason: "x+ is read as one symbol, \\operatorname{x+}; and no warning for a missing operand (#3509)"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<math>x+</math>"'
            - 'after the load: no warning at "<math>2+</math>"'
            - 'after the load: no warning at "<math>x-</math>"'
            - 'after the load: no warning at "<math>2x+</math>"'
            - 'after the load: no warning at "<math>x+y+</math>"'
    cells:
        ref: "#3490"
        reason: "x+ is read as one symbol, \\operatorname{x+}"
        fails:
            - "after the load: shows"
```

```yaml case
name: displayBlanks may follow a value
doenetML: |
    <booleanInput name="b"/>
    <p><math displayBlanks="$b">x^() + /2</math></p>
expect:
    shows: '[false] x^{} + \frac{}{2}'
    diagnostics:
        - { level: warning, marks: <math displayBlanks="$b">x^() + /2</math> }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          shows: '[true] x^{＿} + \frac{＿}{2}'
          diagnostics:
              - { level: warning, marks: <math displayBlanks="$b">x^() + /2</math> }
expectedFailures:
    js:
        ref: "#3509"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<math displayBlanks=\"$b\">x^() + /2</math>"'
            - 'after step 1 (setBoolean): no warning at "<math displayBlanks=\"$b\">x^() + /2</math>"'
```

```yaml case
principle: DIAGNOSTICS-2.2
name: a missing operand written in a math is a warning
doenetML: <p><math>8/</math>|<math>8/2</math></p>
expect:
    shows: '\frac{8}{＿}|\frac{8}{2}'
    diagnostics:
        - { level: warning, marks: <math>8/</math> }
expectedFailures:
    js:
        ref: "#3509"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<math>8/</math>"'
```

```yaml case
principle: DIAGNOSTICS-2.2
name: a missing operand typed into an input a math reads gives no diagnostic
doenetML: <mathInput name="mi" prefill="4"/><p name="p"><math>$mi</math>|<math>$mi+1</math></p>
expect: { shows: "[4] 4|4 + 1" }
steps:
    - do: typeMath
      name: mi
      value: "8/"
      expect:
          showsOf:
              - { name: p, shows: '\frac{8}{＿}|\frac{8}{＿} + 1' }
```

```yaml case
principle: DIAGNOSTICS-2.2
name: a blank in a mathInput's prefill gives no diagnostic
doenetML: <mathInput name="a" prefill="/x"/><mathInput name="b" prefill="()/x"/><mathInput name="c" prefill="x^"/><mathInput name="d" prefill="()"/><p name="p">$a|$b|$c|$d</p>
expect:
    showsOf:
        - { name: p, shows: '\frac{＿}{x}|\frac{＿}{x}|x^{＿}|＿' }
```

```yaml case
name: what isn't an expression at all is a blank, with a warning, and shows nothing with displayBlanks false
doenetML: |
    <p name="p">[<math>)</math>][<math>2(</math>][<math displayBlanks="false">)</math>]</p>
expect: { showsOf: [{ name: p, shows: "[＿][＿][]" }], diagnostics: [{ level: warning, marks: "<math>)</math>" }, { level: warning, marks: "<math>2(</math>" }, { level: warning, marks: '<math displayBlanks="false">)</math>' }] }
expectedFailures:
    js:
        ref: "#3509"
        reason: "no warning at a math written that doesn't parse"
        fails:
            - 'after the load: no warning at "<math>)</math>"'
            - 'after the load: no warning at "<math>2(</math>"'
            - 'after the load: no warning at "<math displayBlanks=\"false\">)</math>"'
```

### math.render-mode: `renderMode` typesets a math inline or as a display

**Statement.** `renderMode` is `inline`, the default, or `display`, written in any case and with
spaces around it; `$m.renderMode` is the mode in lowercase. Another value is an error at the
attribute, and the math is made without it (DIAGNOSTICS-2.8).

```yaml case
name: renderMode in any case
doenetML: |
    <math name="m1" renderMode="Display">x</math>
    <math name="m2" renderMode=" DISPLAY ">x</math>
    <math name="m3">x</math>
expect:
    references:
        - { ref: $m1.renderMode, value: display }
        - { ref: $m2.renderMode, value: display }
        - { ref: $m3.renderMode, value: inline }
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a renderMode that isn't a mode is an error at the attribute
doenetML: <p><math name="m" renderMode="bananas">x</math></p>
expect:
    shows: x ⟦⟧
    references: [{ ref: $m.renderMode, value: inline }]
    diagnostics:
        - { level: error, marks: renderMode="bananas" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info, i0048, at the whole tag, and no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "renderMode=\"bananas\""'
            - "after the load: unexpected info doenet-i0048 at"
```

## Properties

### math.latex-text: `latex` is the LaTeX it is shown with, `text` the expression in text notation

**Statement.** `$m.latex` is the LaTeX the math is shown with, its display settings applied.
`$m.text` is the expression in text notation, its display settings applied as `latex`'s are, with digits and signs in a subscript or a
superscript written as Unicode subscripts and superscripts (`a² - b₂`), and a negative number in
a fraction's numerator written in front (`2/3 - 3 x/4`). A text written to `text` is read in text
notation, Unicode subscripts and superscripts included, and changes the math (PROPERTIES-1.2).

```yaml case
name: the latex and text of a math
doenetML: |
    <math name="m">x/y</math>
    <number name="a">-3</number>
    <p><math name="f">2/3 + $a x/4</math></p>
    <p><text extend="$m.latex"/></p>
    <math name="r" displayDigits="5" padZeros>62.1</math>
expect:
    shows: '\frac{x}{y} -3 \frac{2}{3} - \frac{3 x}{4} \frac{x}{y} 62.100'
    references:
        - { ref: $m.text, value: x/y }
        - { ref: $f.text, value: 2/3 - 3 x/4 }
        - { ref: $r.text, value: "62.100" }
        - { ref: $r.latex, value: "62.100" }
```

```yaml case
name: subscripts and superscripts in text are Unicode, and a text written back is read
doenetML: |
    <math name="m1">2x_1y_23+z_456-a_(7+8-90)</math>
    <math name="m3">a^2 - b_2</math>
    <updateValue name="uv" type="text" target="$m3.text" newValue="a₂-b²"/>
expect:
    shows: '2 x_{1} y_{23} + z_{456} - a_{7 + 8 - 90} a^{2} - b_{2}'
    references:
        - { ref: $m1.text, value: 2 x₁ y₂₃ + z₄₅₆ - a₇₊₈₋₉₀ }
        - { ref: $m3.text, value: a² - b₂ }
steps:
    - do: click
      name: uv
      expect:
          shows: '2 x_{1} y_{23} + z_{456} - a_{7 + 8 - 90} a_{2} - b^{2}'
          references:
              - { ref: $m3.text, value: a₂ - b² }
```

```yaml case
name: the text of an expression with padded numbers, a power of ten and pi, and superscripts of several digits and signs
doenetML: |
    <math name="q" displayDigits="5" padZeros>162.1*10^(-3)</math><math name="s" displayDigits="5" padZeros>1.3 x + 4pi</math>
    <math name="m">2x^1y^23+z^456-a^(7+8-90)</math>
expect:
    references:
        - { ref: $q.text, value: "162.10 * 10⁻³" }
        - { ref: $s.text, value: "1.3000 x + 4.0000 π" }
        - { ref: $m.text, value: "2 x¹ y²³ + z⁴⁵⁶ - a⁷⁺⁸⁻⁹⁰" }
```

### math.number: `number`, `isNumber` and `isNumeric`

**Statement.** `$m.number` is the math's value as a number: `7` for `3+4`, a complex number when
it is one (`2 i` for `sqrt(-4)`), and `NaN` when it has none (`x+y`). `$m.isNumeric` is `true` when
the value evaluates to a real number (`3+4`) and `false` when it has no number (`x+y`); for a
complex number or an infinity it isn't stated, since what counts as a number is open (#3501). `$m.isNumber` is whether the value is a number as it stands, not yet evaluated, so `3+4`
isn't one and `5` is.

```yaml case
name: the number of a math
doenetML: |
    <math name="n">3+4</math><math name="k">5</math><math name="s">x+y</math><math name="c">sqrt(-4)</math>
    <p>$s.number|$c.number</p>
expect:
    shows: '3 + 4 5 x + y \sqrt{-4} NaN|2 i'
    references:
        - { ref: $n.number, value: 7 }
        - { ref: $k.number, value: 5 }
        - { ref: $n.isNumber, value: false }
        - { ref: $k.isNumber, value: true }
        - { ref: $s.isNumber, value: false }
        - { ref: $c.isNumber, value: false }
        - { ref: $n.isNumeric, value: true }
        - { ref: $s.isNumeric, value: false }
```

```yaml case
name: the number of an empty math follows what is entered in it, and is kept on reload
principle: SAVING-2.1
doenetML: <math name="m"/><mathInput name="i" bindValueTo="$m"/><p name="p"><number>$m.number</number></p>
expect: { showsOf: [{ name: p, shows: "NaN" }] }
steps:
    - { do: typeMath, name: i, value: "5x", expect: { shows: "5 x [5 x] NaN" } }
    - { do: reload, expect: { shows: "5 x [5 x] NaN" } }
    - { do: typeMath, name: i, value: "5", expect: { shows: "5 [5] 5" } }
    - { do: reload, expect: { shows: "5 [5] 5" } }
```

```yaml case
name: the number of a math, and a number or a math that reads it, keep its display settings
principle: [VALUES-2.1, INHERITANCE-1.8]
doenetML: <math name="m" displayDigits="5" padZeros>62.1</math><p name="p"><number extend="$m.number"/>|<number>$m</number>|<math extend="$m.value"/>|<math>$m</math></p>
expect: { showsOf: [{ name: p, shows: "62.100|62.100|62.100|62.100" }] }
```

```yaml case
name: a sum's isNumber says whether it came to a number
doenetML: |
    <setup><number name="a">2</number><number name="b">3</number><math name="x">x</math><matrix name="M"><row>1 2</row></matrix></setup>
    <p name="p"><sum name="s">$a $b</sum>|<sum name="t">$a $x</sum>|<sum name="u">$M[1][2] $b</sum></p><p name="q">$s.isNumber|$t.isNumber|$u.isNumber</p>
expect: { showsOf: [{ name: p, shows: "5|2+x|5" }, { name: q, shows: "true|false|true" }] }
```

### math.entries: a tuple's entries and a matrix's rows

**Statement.** A math holding a tuple or a vector has entries: `$m.numDimensions` counts them,
`$m[i]` is the `i`th, and `$m.x`, `$m.y` and `$m.z` the first
three (NAMES-1.3; on a math that isn't a tuple or a vector: #3241). A math holding a matrix has
`$M.numRows` and `$M.numColumns`, `$M[i]` is its `i`th row as a vector, and `$M[i][j]` the entry
in row `i` and column `j`, whatever the matrix's shape. A row or column matrix is a matrix, not a
vector: `$A[1]` of a 1×n matrix is its only row, `$A[1][j]` an entry, and `$A[2]` names nothing, an
error (NAMES-1.3). `$M.rows[i]` and `$M.columns[j]` are vectors too, and `$M.rows` and
`$M.columns` lists of them (#3495; checked in the `<matrix>` spec). `$m.matrix` is the math as a matrix, and `$m.matrixSize` its
numbers of rows and columns: a tuple or a vector is one column, a transposed one (`(1,2)^T`) one row, and
a math that is none of these one entry. `$m.vector` is a tuple's, a row's or a column's entries as a tuple. An
entry of any of these takes a change, which goes to the math (INTERACTION-1.2). `$m.numDimensions` of a matrix isn't
stated.

```yaml case
name: the entries of a tuple and a vector
doenetML: |
    <math name="m">(a,b,c)</math><math name="v">⟨p,q⟩</math>
    <p>$m[2] $m.y</p>
expect:
    shows: '( a, b, c ) \langle p, q \rangle b b'
    references:
        - { ref: $m.numDimensions, value: 3 }
        - { ref: "$m[2]", value: b }
        - { ref: $m.x, value: a }
        - { ref: $m.z, value: c }
        - { ref: $v.numDimensions, value: 2 }
        - { ref: "$v[2]", value: q }
```

```yaml case
name: the entries of a matrix, a row matrix and a column matrix
doenetML: |
    <math name="M" format="latex">\begin{bmatrix}1&amp;2\\3&amp;4\\5&amp;6\end{bmatrix}</math>
    <math name="A" format="latex">\begin{bmatrix}7&amp;8&amp;9\end{bmatrix}</math>
    <math name="C" format="latex">\begin{bmatrix}7\\8\end{bmatrix}</math>
expect:
    references:
        - { ref: $M.numRows, value: 3 }
        - { ref: $M.numColumns, value: 2 }
        - { ref: "$M[2][1]", value: 3 }
        - { ref: "$A[1][2]", value: 8 }
        - { ref: "$C[2][1]", value: 8 }
```

```yaml case
name: a row of a matrix is a vector, and a row matrix's only row is its first
doenetML: |
    <math name="M" format="latex">\begin{bmatrix}1&amp;2\\3&amp;4\\5&amp;6\end{bmatrix}</math>
    <math name="A" format="latex">\begin{bmatrix}7&amp;8&amp;9\end{bmatrix}</math>
    <math name="i" createIntervals>(3,4)</math>
    <p><boolean>$M[2] = (3,4)</boolean>|<boolean>$M[2] = ⟨3,4⟩</boolean>|<boolean>$M[2] = $i</boolean>|<boolean>$A[1] = ⟨7,8,9⟩</boolean></p>
expect:
    shows: '\begin{bmatrix} 1 & 2 \ 3 & 4 \ 5 & 6 \end{bmatrix} \begin{bmatrix} 7 & 8 & 9 \end{bmatrix} ( 3, 4 ) true|true|false|true'
expectedFailures:
    js:
        ref: "#3241"
        reason: "a row is a 1×n matrix, equal to neither a tuple nor a vector: false|false|false|false"
        fails:
            - "after the load: shows"
```

```yaml case
name: an index past a row matrix's only row is an error
doenetML: |
    <math name="A" format="latex">\begin{bmatrix}7&amp;8&amp;9\end{bmatrix}</math>
    <p>$A[2]</p>
expect:
    shows: '\begin{bmatrix} 7 & 8 & 9 \end{bmatrix} ⟦⟧'
    diagnostics:
        - { level: error, marks: "$A[2]" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a blank, with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$A[2]"'
```

```yaml case
# Pinning: what a tuple is as a matrix. Both cores agree, and no principle decides it.
name: a math's matrix, its size and its vector, of a matrix, a column, a tuple, a tuple transposed and a math that is none of these
doenetML: |
    <setup><math name="a" format="latex">\begin{pmatrix}1&2\\3&4\\5&6\end{pmatrix}</math><math name="c" format="latex">\begin{pmatrix}1\\2\end{pmatrix}</math><math name="v">(1,2,3)</math><math name="t">(1,2,3)^T</math><math name="k">x+1</math></setup>
    <p name="p">$a.matrixSize|$c.matrixSize|$v.matrixSize|$t.matrixSize|$k.matrixSize</p><p name="q">$c.vector|$v.vector|$t.vector|$k.vector</p>
    <p name="r">$c.matrix|$v.matrix|$t.matrix|$k.matrix</p>
expect:
    showsOf:
        - { name: p, shows: "3, 2|2, 1|3, 1|1, 3|1, 1" }
        - { name: q, shows: "(1, 2)|(1, 2, 3)|(1, 2, 3)|x + 1" }
        - { name: r, shows: '\begin{bmatrix} 1 \ 2 \end{bmatrix}|\begin{bmatrix} 1 \ 2 \ 3 \end{bmatrix}|\begin{bmatrix} 1 & 2 & 3 \end{bmatrix}|\begin{bmatrix} x + 1 \end{bmatrix}' }
```

```yaml case
name: an entry of a tuple's, a transposed tuple's, a column's or a matrix's matrix, and of a vector, takes a change, and a drag of a vector made from one moves it
principle: [math.entries, INTERACTION-1.2]
doenetML: |
    <setup><math name="v">(1,2)</math><math name="t">(3,4)^T</math><math name="w">⟨5,6⟩</math><math name="c" format="latex">\begin{pmatrix}5\\6\end{pmatrix}</math><math name="b" format="latex">\begin{pmatrix}1&2\\3&4\end{pmatrix}</math></setup>
    <mathInput name="i1" bindValueTo="$v.matrix[2][1]"/><mathInput name="i2" bindValueTo="$t.matrix[1][2]"/><mathInput name="i3" bindValueTo="$b.matrix[2][1]"/><mathInput name="i4" bindValueTo="$c.matrix[2][1]"/><mathInput name="i5" bindValueTo="$w.vector[1]"/>
    <graph><vector name="d" extend="$c.vector"/></graph><p name="p">$v|$t|$w|$c|$b</p>
expect: { showsOf: [{ name: p, shows: '(1, 2)|(3, 4)^{T}|\langle 5, 6 \rangle|\begin{bmatrix} 5 \ 6 \end{bmatrix}|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}' }] }
steps:
    - { do: typeMath, name: i1, value: "9", expect: { showsOf: [{ name: p, shows: '(1, 9)|(3, 4)^{T}|\langle 5, 6 \rangle|\begin{bmatrix} 5 \ 6 \end{bmatrix}|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}' }] } }
    - { do: typeMath, name: i2, value: "8", expect: { showsOf: [{ name: p, shows: '(1, 9)|(3, 8)^{T}|\langle 5, 6 \rangle|\begin{bmatrix} 5 \ 6 \end{bmatrix}|\begin{bmatrix} 1 & 2 \ 3 & 4 \end{bmatrix}' }] } }
    - { do: typeMath, name: i3, value: "7", expect: { showsOf: [{ name: p, shows: '(1, 9)|(3, 8)^{T}|\langle 5, 6 \rangle|\begin{bmatrix} 5 \ 6 \end{bmatrix}|\begin{bmatrix} 1 & 2 \ 7 & 4 \end{bmatrix}' }] } }
    - { do: typeMath, name: i4, value: "z", expect: { showsOf: [{ name: p, shows: '(1, 9)|(3, 8)^{T}|\langle 5, 6 \rangle|\begin{bmatrix} 5 \ z \end{bmatrix}|\begin{bmatrix} 1 & 2 \ 7 & 4 \end{bmatrix}' }] } }
    - { do: typeMath, name: i5, value: "y", expect: { showsOf: [{ name: p, shows: '(1, 9)|(3, 8)^{T}|\langle y, 6 \rangle|\begin{bmatrix} 5 \ z \end{bmatrix}|\begin{bmatrix} 1 & 2 \ 7 & 4 \end{bmatrix}' }] } }
    - { do: typeMath, name: i4, value: "6", expect: {} }
    - { do: drag, name: d, part: head, to: [7, 8], expect: { showsOf: [{ name: p, shows: '(1, 9)|(3, 8)^{T}|\langle y, 6 \rangle|\begin{bmatrix} 7 \ 8 \end{bmatrix}|\begin{bmatrix} 1 & 2 \ 7 & 4 \end{bmatrix}' }] } }
expectedFailures:
    cells:
        ref: "#3444"
        reason: "a vector made from a math's vector is an error"
        fails:
            - 'after the load: unexpected error cells-arity-mismatch at "<vector name=\"d\" extend=\"$c.vector\"/>"'
            - 'after step 1 (typeMath): unexpected error cells-arity-mismatch at "<vector name=\"d\" extend=\"$c.vector\"/>"'
            - 'after step 2 (typeMath): unexpected error cells-arity-mismatch at "<vector name=\"d\" extend=\"$c.vector\"/>"'
            - 'after step 3 (typeMath): unexpected error cells-arity-mismatch at "<vector name=\"d\" extend=\"$c.vector\"/>"'
            - 'after step 4 (typeMath): unexpected error cells-arity-mismatch at "<vector name=\"d\" extend=\"$c.vector\"/>"'
            - 'after step 5 (typeMath): unexpected error cells-arity-mismatch at "<vector name=\"d\" extend=\"$c.vector\"/>"'
            - 'after step 6 (typeMath): unexpected error cells-arity-mismatch at "<vector name=\"d\" extend=\"$c.vector\"/>"'
            - "after step 7 (drag): Error: a <_error> has no part head to drag"
```

```yaml case
name: a row from rows and a column from columns of a math holding a matrix are vectors
doenetML: |
    <setup><math name="M" format="latex">\begin{bmatrix}1&amp;2\\3&amp;4\end{bmatrix}</math><math name="i" createIntervals>(3,4)</math><math name="j" createIntervals>(1,3)</math></setup>
    <p><boolean>$M.rows[2] = ⟨3,4⟩</boolean>|<boolean>$M.rows[2] = $i</boolean>|<boolean>$M.columns[1] = ⟨1,3⟩</boolean>|<boolean>$M.columns[1] = $j</boolean></p>
    <p>$M.rows[2]|$M.columns[1]</p>
expect: { shows: "true|false|true|false ( 3, 4 )|( 1, 3 )" }
expectedFailures:
    js:
        ref: "#3495"
        reason: "a row from rows and a column from columns are matrices, equal to no vector"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3495"
        reason: "a row from rows and a column from columns are matrices, equal to no vector"
        fails:
            - "after the load: shows"
```

### math.list: `list` is a tuple's entries as a list; `numListItems` is retired

**Statement.** `$m.list` is the entries of a math holding a tuple or a vector, as a list, so a
`<list>` that reads it has them as its entries: `<list>$m.list</list>` of `(1,2,3)` has three. A
math that isn't a tuple or a vector gives one entry, itself. It is how a tuple becomes a list, since
`<list>$m</list>` keeps the tuple as one entry (LISTS-1.7), and the inverse of `($l)`, the tuple of
a list's items (LISTS-2.9). A `<mathInput>` has it too, for the math it holds. `$m.numListItems`,
another name for `numDimensions`, is retired (#3585): a use is still read as `numDimensions`, with
a warning that suggests `numDimensions`, as an entry's name is phased out (PROPERTIES-1.5).

```yaml case
name: the list of a tuple's entries, and of a math that isn't a tuple
doenetML: |
    <math name="m">(1,2,3)</math><math name="v">⟨p,q⟩</math><math name="x">x+1</math>
    <mathInput name="mi" prefill="(4,5)"/>
    <list name="l">$m.list</list><list name="lx">$x.list</list><list name="lm">$m</list>
expect:
    shows: '( 1, 2, 3 ) \langle p, q \rangle x + 1 [( 4, 5 )] 1, 2, 3 x + 1 ( 1, 2, 3 )'
    references:
        - { ref: $l.numItems, value: 3 }
        - { ref: "$l[3]", value: 3 }
        - { ref: "$m.list[2]", value: 2 }
        - { ref: "$v.list[2]", value: q }
        - { ref: $lx.numItems, value: 1 }
        - { ref: "$lx[1]", value: x+1 }
        - { ref: $lm.numItems, value: 1 }
        - { ref: "$mi.list[2]", value: 5 }
```

```yaml case
name: numListItems is still read, with a warning that suggests numDimensions
doenetML: |
    <math name="m">(1,2,3)</math><mathInput name="mi" prefill="(4,5)"/>
    <p name="p">$m.numListItems $mi.numListItems|$m.numDimensions $mi.numDimensions</p>
expect:
    shows: "( 1, 2, 3 ) [( 4, 5 )] 3 2|3 2"
    diagnostics:
        - { level: warning, marks: $m.numListItems }
        - { level: warning, marks: $mi.numListItems }
expectedFailures:
    js:
        ref: "#3585"
        reason: "read with no warning"
        fails:
            - 'after the load: no warning at "$m.numListItems"'
            - 'after the load: no warning at "$mi.numListItems"'
```

### math.unordered: `unordered` compares a tuple's entries in any order

**Statement.** A comparison with a math written `unordered` matches a tuple's entries in any
order: `(3,2)` equals `<math unordered>(2,3)</math>`. `$m.unordered` is whether it is, `false`
by default. An extend that writes `unordered` decides for itself (REFERENCES-1.5). A math whose
whole content is one math, written there or a reference, keeps its `unordered` unless it writes its
own (VALUES-2.1).

```yaml case
name: an unordered math matches entries in any order
doenetML: |
    <math name="u" unordered>(2,3)</math>
    <math name="o">(2,3)</math>
    <math name="o2" extend="$u" unordered="false"/>
    <math name="u2" extend="$o" unordered/>
    <p><boolean>$u = (3,2)</boolean>|<boolean>$o = (3,2)</boolean>|<boolean>$o2 = (3,2)</boolean>|<boolean>$u2 = (3,2)</boolean>|<boolean>(3,2) = $u</boolean></p>
expect:
    shows: "( 2, 3 ) ( 2, 3 ) ( 2, 3 ) ( 2, 3 ) true|false|false|true|true"
    references:
        - { ref: $u.unordered, value: true }
        - { ref: $o.unordered, value: false }
        - { ref: $o2.unordered, value: false }
        - { ref: $u2.unordered, value: true }
```

```yaml case
name: unordered may follow a value
doenetML: |
    <booleanInput name="b"/>
    <math name="d" unordered="$b">(2,3)</math>
    <p><boolean>$d = (3,2)</boolean></p>
expect: { shows: "[false] ( 2, 3 ) false" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] ( 2, 3 ) true" }
```

```yaml case
name: unordered of a math beside others in a math isn't the outer math's
principle: VALUES-2.1
doenetML: <math name="a"><math>4</math><math unordered>(2,3)</math></math><math name="b">4<math unordered>(2,3)</math></math>
expect:
    references:
        - { ref: $a.unordered, value: false }
        - { ref: $b.unordered, value: false }
expectedFailures:
    js:
        ref: "#4320"
        reason: "a math holding text and an unordered math is unordered"
        fails:
            - "after the load: $b.unordered is"
```

```yaml case
name: unordered written on an extend follows its own value, not the source's
principle: REFERENCES-1.5
doenetML: |
    <booleanInput name="b1" prefill="true"/><booleanInput name="b2"/>
    <math name="m1" unordered="$b1">(2,3)</math><math name="m2" extend="$m1" unordered="$b2"/>
expect:
    references: [{ ref: $m1.unordered, value: true }, { ref: $m2.unordered, value: false }]
steps:
    - do: setBoolean
      name: b1
      value: false
      expect:
          references: [{ ref: $m1.unordered, value: false }, { ref: $m2.unordered, value: false }]
    - do: setBoolean
      name: b2
      value: true
      expect:
          references: [{ ref: $m1.unordered, value: false }, { ref: $m2.unordered, value: true }]
```

## In a graph

### math.anchor: a math in a graph is drawn at its anchor

**Statement.** A math in a `<graph>` is drawn there, typeset, at its `anchor`, the origin unless
written, placed beside it as `positionFromAnchor` says, and a reader drags it by it (graph.anchor).
`$m.anchor` is that point, and `$m.positionFromAnchor` the placement. An anchor the DoenetML shows
isn't a point in the plane (`anchor="x"`) is an error at the anchor, and the math is drawn at the
default one (DIAGNOSTICS-2.8). When a value that can change gives it (`anchor="$ai"`), there is an
info at the anchor, at load (DIAGNOSTICS-2.9): while the value isn't a point, the math keeps its last
anchor that was a point, or the default one if it never had one, and moves when the value becomes a
point. This holds for every object placed by an `anchor` (`<math>`, `<text>`, `<number>`, `<label>`, `<image>`, …).

```yaml case
name: a math in a graph and its anchor
doenetML: |
    <graph><math name="m" anchor="(3,4)" positionFromAnchor="left">x^2</math><math name="n">y</math></graph>
expect:
    shows: "[graph: math, math]"
    references:
        - { ref: $m.anchor, value: "(3,4)" }
        - { ref: $n.anchor, value: "(0,0)" }
        - { ref: $m.positionFromAnchor, value: left }
```

```yaml case
name: an anchor whose value isn't a point is an info, and the last point is kept
doenetML: |
    <graph><math name="m" anchor="$ai">x^2</math><text name="t" anchor="$ai">a</text><label name="l" anchor="$ai">b</label><image name="im" anchor="$ai" source="x.png" decorative/><m name="tm" anchor="$ai">y^2</m></graph>
    <mathInput name="ai" prefill="x"/>
expect:
    shows: "[graph: math, text, label, image, m] [x]"
    references:
        - { ref: $m.anchor, value: "(0,0)" }
        - { ref: $t.anchor, value: "(0,0)" }
        - { ref: $l.anchor, value: "(0,0)" }
        - { ref: $im.anchor, value: "(0,0)" }
        - { ref: $tm.anchor, value: "(0,0)" }
    diagnostics:
        - { level: info, marks: anchor="$ai" }
        - { level: info, marks: anchor="$ai" }
        - { level: info, marks: anchor="$ai" }
        - { level: info, marks: anchor="$ai" }
        - { level: info, marks: anchor="$ai" }
steps:
    - do: typeMath
      name: ai
      value: "(1,2)"
      expect:
          references:
              - { ref: $m.anchor, value: "(1,2)" }
              - { ref: $t.anchor, value: "(1,2)" }
              - { ref: $l.anchor, value: "(1,2)" }
              - { ref: $im.anchor, value: "(1,2)" }
              - { ref: $tm.anchor, value: "(1,2)" }
    - do: typeMath
      name: ai
      value: "q"
      expect:
          references:
              - { ref: $m.anchor, value: "(1,2)" }
              - { ref: $t.anchor, value: "(1,2)" }
              - { ref: $l.anchor, value: "(1,2)" }
              - { ref: $im.anchor, value: "(1,2)" }
              - { ref: $tm.anchor, value: "(1,2)" }
expectedFailures:
    js:
        ref: "#3488"
        reason: "the anchor takes the value that isn't a point, x, with no info"
        fails:
            - 'after the load: $m.anchor is'
            - 'after the load: $t.anchor is'
            - 'after the load: $l.anchor is'
            - 'after the load: $im.anchor is'
            - 'after the load: $tm.anchor is'
            - 'after step 2 (typeMath): $m.anchor is'
            - 'after step 2 (typeMath): $t.anchor is'
            - 'after step 2 (typeMath): $l.anchor is'
            - 'after step 2 (typeMath): $im.anchor is'
            - 'after step 2 (typeMath): $tm.anchor is'
            - 'no info at "anchor=\"$ai\""'
    cells:
        ref: "#3488, #3293, #4253, #4414"
        reason: "an anchor that isn't a point has no value (a math's is NaN); a text's, a label's and an m's anchor from an input has no value; an image refuses anchor, with an error box"
        fails:
            - 'after the load: $m.anchor is'
            - 'after the load: $t.anchor is'
            - 'after the load: $l.anchor is'
            - 'after the load: $im.anchor is'
            - 'after the load: $tm.anchor is'
            - 'after step 2 (typeMath): $m.anchor is'
            - 'after step 2 (typeMath): $t.anchor is'
            - 'after step 2 (typeMath): $l.anchor is'
            - 'after step 2 (typeMath): $im.anchor is'
            - 'after step 2 (typeMath): $tm.anchor is'
```

```yaml case
name: an anchor written that isn't a point is an error, and the default anchor is used
principle: DIAGNOSTICS-2.8
doenetML: |
    <graph><text name="t" anchor="x">a</text><math name="m" anchor="(1,2,3)">b</math><number name="n" anchor="(1,2)">3</number></graph>
expect:
    renders:
        t: { anchor: [0, 0] }
        m: { anchor: [0, 0] }
        n: { anchor: [1, 2] }
    diagnostics:
        - { level: error, marks: anchor="x" }
        - { level: error, marks: 'anchor="(1,2,3)"' }
expectedFailures:
    js:
        ref: "#3488"
        reason: "the anchor is what is written, with no error"
        fails:
            - "after the load: renders t: anchor"
            - "after the load: renders m: anchor"
            - 'after the load: no error at "anchor=\"x\""'
            - 'after the load: no error at "anchor=\"(1,2,3)\""'
```
