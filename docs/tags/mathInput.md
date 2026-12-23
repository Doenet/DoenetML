# `<mathInput>`

What a `<mathInput>` does: how what a reader types is read into one math, what the input holds,
what its `prefill` is, what it takes when it is bound to a value of each type, what
`<mathInput list>` adds, its properties, and the least width of its box, `minWidth`. This is a
tag spec ([README](README.md)): each statement has an id from what it says, `mathInput.entry`, and
under it the cases that check it, run on the JavaScript core and the cells core. A math input reads what is typed as a `<math>`
reads its content, so what is the math's is stated by the [`<math>` spec](math.md) and named here,
not restated. What every input shares is stated by the principles, and checked there, with math
inputs among their cases; a statement here names the principle:

- an input shows the value it is bound to, by a reference child or `bindValueTo`, and what is
  entered asks that value to change; it changes, or the input snaps back; a value refuses an entry
  it can't hold; an input bound to nothing follows its `prefill` until the reader enters a value,
  and a bound input's `prefill` isn't used; a binding that can never write is a warning
  (INTERACTION-1.1); an entry runs back through a formula (INTERACTION-1.3), or snaps back
  (INTERACTION-2.2);
- an entry never changes an object's dimension (INTERACTION-1.6), and an input bound to a list sets
  it as a whole (INTERACTION-1.7);
- a math is one value: in a plain math input, an entry with a comma outside brackets is a blank,
  with an info, and `<mathInput list>` holds a list of maths (LISTS-1.7);
- a bare reference to an input is its value, not a second input, and an extend of it is the same
  input shown again (REFERENCES-1.3, REFERENCES-1.11, SAVING-2.2);
- an edit typed and not entered is entered when the input isn't being edited: at a reload, when it
  is shown again, disabled or hidden (SAVING-2.4); a reload restores what the reader entered
  (SAVING-2.1);
- `disabled` and `fixed` (INHERITANCE-1.4), written on it or on a container (INHERITANCE-1.5);
- display settings travel with the value and pass down from containers (INHERITANCE-1.8,
  VALUES-2.1);
- an index reaches an entry of its value (NAMES-1.3), and a math input has a math's properties of
  its value (math.entries).

A result reads as the principle cases do: `shows` is what the document shows, an input showing
what its box holds in brackets (`[x + 1]`), read from the LaTeX it holds as text, and a reference
check is a reference's exact `value`, a math compared as math. "Type `x+1` in `mi`" is a reader
typing `x+1` and entering it (Enter, or leaving the input). The `typeMath` step gives both cores
what is typed as the editor's LaTeX, and then Enter, as the editor sends them.

## The entry

### mathInput.entry: what is typed is read as one math, from the LaTeX the editor holds

**Statement.** What a reader types is held by the input's editor as LaTeX, and an entry is that
LaTeX read as one math, as `<math format="latex">` reads its content (math.format): `x^{2}` is
`x^2`, `\frac{1}{2}` is `1/2`, and `\sqrt{4}` is `sqrt(4)`. A superscript or subscript without
braces takes the one character after it (`3^25` is `3^2 · 5`), and with braces the group
(`3^{25}`). A part left empty is a blank in its place (`a^{ }` is `a^＿`), as in a math
(math.display-blanks), with no diagnostic: the reader's entry decided it. The words `and` and `or`
written apart, or beside a bracket, are the logical operators (`x=1 or u=x`), `and` joining before
`or`, and inside a word they are letters. A
character typed in Unicode is read as the symbol it is: a Greek letter (`α` is `alpha`), `−` as a
minus, `·`, `⋅` and `×` as a product, `∪` a union and `∩` an intersection, `µ` and `μ` mu, `∞` infinity, and `′` a prime. The input's own
reading settings apply (mathInput.reading-settings).

```yaml case
name: an entry is read as LaTeX
doenetML: <mathInput name="mi"/><p name="p"><math simplify>$mi</math></p>
expect: { shows: "[] ＿" }
steps:
    - do: typeMath
      name: mi
      value: '\frac{1}{2}+\sqrt{4}'
      expect:
          shows: '[\frac{1}{2} + \sqrt{4}] \frac{5}{2}'
          references:
              - { ref: $mi, value: 1/2+sqrt(4) }
    - do: typeMath
      name: mi
      value: "x^{2}"
      expect:
          shows: "[x^{2}] x^{2}"
          references:
              - { ref: $mi, value: x^2 }
expectedFailures:
    cells:
        ref: "#3630"
        reason: "the box shows the value, not the LaTeX typed"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
```

```yaml case
name: a script without braces takes one character, with braces the group
doenetML: <mathInput name="mi"/><mathInput name="mj"/><p name="p">$mi|$mj</p>
expect: { shows: "[] [] ＿|＿" }
steps:
    - do: typeMath
      name: mi
      value: "3^25"
      expect:
          references:
              - { ref: $mi, value: 3^2*5 }
    - do: typeMath
      name: mj
      value: "3^{25}"
      expect:
          references:
              - { ref: $mj, value: "3^(25)" }
    - do: typeMath
      name: mi
      value: "x_32"
      expect:
          showsOf:
              - { name: p, shows: "x_{3} 2|3^{25}" }
    - do: typeMath
      name: mj
      value: "x_{32}"
      expect:
          showsOf:
              - { name: p, shows: "x_{3} 2|x_{32}" }
```

```yaml case
name: a part left empty is a blank in its place, with no diagnostic
doenetML: <mathInput name="mi"/><p name="p">$mi</p>
expect: { shows: "[] ＿" }
steps:
    - do: typeMath
      name: mi
      value: "a^{ }"
      expect:
          showsOf:
              - { name: p, shows: "a^{＿}" }
    - do: typeMath
      name: mi
      value: "a^{bc+d}-"
      expect:
          showsOf:
              - { name: p, shows: "a^{b c + d} - ＿" }
```

```yaml case
name: and and or written apart are logical operators
doenetML: <mathInput name="mi"/><mathInput name="mj"/>
expect: { shows: "[] []" }
steps:
    - do: typeMath
      name: mi
      value: x=1 or u=x
      expect:
          references:
              - { ref: $mi, value: x=1 or u=x }
    - do: typeMath
      name: mj
      value: AandBorC
      expect:
          references:
              - { ref: $mj, value: A a n d B o r C }
```

```yaml case
name: unicode symbols are read as the symbols they are
doenetML: <mathInput name="a"/><mathInput name="b"/><mathInput name="c"/><mathInput name="d"/><mathInput name="e"/><mathInput name="f"/>
expect: { shows: "[] [] [] [] [] []" }
steps:
    - do: typeMath
      name: a
      value: "α"
      expect:
          references:
              - { ref: $a, value: alpha }
    - do: typeMath
      name: b
      value: "y−z"
      expect:
          references:
              - { ref: $b, value: y-z }
    - do: typeMath
      name: c
      value: "u×v·w⋅t"
      expect:
          references:
              - { ref: $c, value: u v w t }
    - do: typeMath
      name: d
      value: "A∪B"
      expect:
          references:
              - { ref: $d, value: A union B }
    - do: typeMath
      name: e
      value: "∞"
      expect:
          references:
              - { ref: $e, value: infinity }
    - do: typeMath
      name: f
      value: "f′"
      expect:
          references:
              - { ref: $f, value: "f'" }
```

```yaml case
name: an intersection, the micro sign and mu are read as their symbols
doenetML: <mathInput name="a"/><mathInput name="b"/><mathInput name="c"/><p name="p">$a|$b|$c</p>
expect: { shows: "[] [] [] ＿|＿|＿" }
steps:
    - do: typeMath
      name: a
      value: "A∩B"
      expect:
          showsOf:
              - { name: p, shows: 'A \cap B|＿|＿' }
    - do: typeMath
      name: b
      value: "µ"
      expect:
          showsOf:
              - { name: p, shows: 'A \cap B|\mu|＿' }
    - do: typeMath
      name: c
      value: "μ"
      expect:
          showsOf:
              - { name: p, shows: 'A \cap B|\mu|\mu' }
```

```yaml case
name: Greek letters, an integral as a factor, and LaTeX's space
doenetML: <mathInput name="mi"/><mathInput name="mj" prefillLatex="hello\ there (a)(b)"/><p name="p">$mi|$mj</p>
expect: { showsOf: [{ name: p, shows: "＿|h e l l o t h e r e a b" }] }
steps:
    - { do: typeMath, name: mi, value: '\alpha\beta', expect: { showsOf: [{ name: p, shows: '\alpha \beta|h e l l o t h e r e a b' }] } }
    - { do: typeMath, name: mi, value: '\frac{a}{b} \int_a^b f(x) dx', expect: { showsOf: [{ name: p, shows: '\frac{a}{b} (\int_{a}^{b} f(x) dx)|h e l l o t h e r e a b' }] } }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "prefillLatex is an unsupported attribute"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<mathInput name=\"mj\"'
            - "after step 1 (typeMath): p shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<mathInput name=\"mj\"'
            - "after step 2 (typeMath): p shows"
            - 'after step 2 (typeMath): unexpected error cells-unsupported-attribute at "<mathInput name=\"mj\"'
```

```yaml case
name: and beside brackets is the logical operator, and binds tighter than or
doenetML: <mathInput name="mi"/>
expect: { shows: "[]" }
steps:
    - { do: typeMath, name: mi, value: 'x>3 and x \le 5', expect: { references: [{ ref: $mi, value: "x>3 and x<=5" }] } }
    - { do: typeMath, name: mi, value: "(A)and B or(C)", expect: { references: [{ ref: $mi, value: "(A and B) or C" }] } }
    - { do: typeMath, name: mi, value: "(A)or B and(C)", expect: { references: [{ ref: $mi, value: "A or (B and C)" }] } }
```

### mathInput.invalid: an entry that can't be read is a blank, and the box keeps it

**Statement.** An entry that can't be read as a math (`a@`, `x~`, an unknown command such as
`\bad{h}`) is a blank, `＿`: the value is a blank, while the box keeps what was typed until the reader
changes it. There is no diagnostic: the reader's entry decided it. A bound input writes the blank to
what it is bound to, as any entry, unless that value refuses a blank (a `<number>`,
INTERACTION-1.1). An entry with a comma outside brackets, in a plain input, is a blank the same way,
with an info (LISTS-1.7).

```yaml case
name: an entry that can't be read is a blank; the box keeps it
doenetML: <mathInput name="mi"/><p name="p">$mi</p>
expect: { shows: "[] ＿" }
steps:
    - do: typeMath
      name: mi
      value: a
      expect: { shows: "[a] a" }
    - do: typeMath
      name: mi
      value: a@
      expect: { shows: "[a@] ＿" }
    - do: typeMath
      name: mi
      value: ab+c
      expect: { shows: "[ab+c] a b + c" }
    - do: typeMath
      name: mi
      value: x~
      expect: { shows: "[x~] ＿" }
    - do: typeMath
      name: mi
      value: '\bad{h}'
      expect: { shows: '[\bad{h}] ＿' }
expectedFailures:
    cells:
        ref: "#3630"
        reason: "the value is the blank, but the box shows it, not what was typed"
        fails:
            - "after step 2 (typeMath): shows"
            - "after step 4 (typeMath): shows"
            - "after step 5 (typeMath): shows"
```

```yaml case
name: a bound input writes the blank to what it is bound to
doenetML: <math name="m">x</math><mathInput name="mi">$m</mathInput>
expect: { shows: "x [x]" }
steps:
    - do: typeMath
      name: mi
      value: a@
      expect: { shows: "＿ [a@]" }
    - do: typeMath
      name: mi
      value: y
      expect: { shows: "y [y]" }
expectedFailures:
    cells:
        ref: "#3630"
        reason: "the blank is written, but the box shows it, not what was typed"
        fails:
            - "after step 1 (typeMath): shows"
```

```yaml case
name: an edit that can't be read is a blank as an immediate value only, in an extend's box too
principle: SAVING-2.2
doenetML: <mathInput name="mi" prefill="x-y"/><mathInput name="mi2" extend="$mi"/><p name="p">$mi|$mi.immediateValue|$mi2.immediateValue</p>
expect: { showsOf: [{ name: p, shows: "x - y|x - y|x - y" }] }
steps:
    - { do: editMath, name: mi2, value: "x-y@", expect: { showsOf: [{ name: mi, shows: "[x-y@]" }, { name: mi2, shows: "[x-y@]" }, { name: p, shows: "x - y|＿|＿" }] } }
    - { do: typeMath, name: mi2, value: "x-y@", expect: { showsOf: [{ name: mi, shows: "[x-y@]" }, { name: mi2, shows: "[x-y@]" }, { name: p, shows: "＿|＿|＿" }] } }
    - { do: editMath, name: mi, value: "x-yz", expect: { showsOf: [{ name: mi2, shows: "[x-yz]" }, { name: p, shows: "＿|x - y z|x - y z" }] } }
expectedFailures:
    cells:
        ref: "#3630, #3627"
        reason: "the box doesn't hold an edit, or an entry that can't be read"
        fails:
            - "after step 1 (editMath): mi shows"
            - "after step 1 (editMath): mi2 shows"
            - "after step 2 (typeMath): mi shows"
            - "after step 2 (typeMath): mi2 shows"
            - "after step 3 (editMath): mi2 shows"
```

### mathInput.reading-settings: `splitSymbols`, `functionSymbols` and `parseScientificNotation` read the entry

**Statement.** An entry is read with the input's `splitSymbols` (math.split-symbols),
`functionSymbols` (math.function-symbols) and `parseScientificNotation`
(math.scientific-notation), each with a math's default: a word is the product of its letters
unless `splitSymbols="false"`, and one with a digit after its first letter is one symbol (`xy0`);
`f` and `g` are functions unless `functionSymbols` lists the letters that are; and `E` is a letter
unless `parseScientificNotation`. They are written literally, as a math's are: written with a
reference, each is an error at the attribute, and the input is read without it (TYPES-2.5).
`unionFromU` is the same (mathInput.union-from-u). A reload reads what was entered with them again. They read a
`prefill` written as text too (mathInput.prefill).

```yaml case
name: words split unless splitSymbols is false
doenetML: <mathInput name="mis"/><mathInput name="mins" splitSymbols="false"/><p name="p">$mis|$mins</p>
expect: { shows: "[] [] ＿|＿" }
steps:
    - do: typeMath
      name: mis
      value: xy
      expect:
          showsOf:
              - { name: p, shows: "x y|＿" }
    - do: typeMath
      name: mins
      value: xy
      expect:
          showsOf:
              - { name: p, shows: 'x y|\operatorname{xy}' }
    - do: typeMath
      name: mis
      value: xy0
      expect:
          showsOf:
              - { name: p, shows: '\operatorname{xy0}|\operatorname{xy}' }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: '\operatorname{xy0}|\operatorname{xy}' }
expectedFailures:
    cells:
        ref: "#3598"
        reason: "after a reload, the unsplit entry is read split"
        fails:
            - "after step 4 (reload): p shows"
```

```yaml case
name: f and g are functions unless functionSymbols says which letters are
doenetML: <mathInput name="a"/><mathInput name="b" functionSymbols="h q"/><p name="p">$a|$b</p>
expect: { shows: "[] [] ＿|＿" }
steps:
    - do: typeMath
      name: a
      value: f(x)
      expect:
          references:
              - { ref: $a, value: f(x) }
    - do: typeMath
      name: b
      value: f(x)
      expect:
          references:
              - { ref: $b, value: f x }
    - do: typeMath
      name: a
      value: h(q)
      expect:
          showsOf:
              - { name: p, shows: "h q|f x" }
    - do: typeMath
      name: b
      value: h(q)
      expect:
          showsOf:
              - { name: p, shows: "h q|h(q)" }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "functionSymbols is an unsupported attribute on <mathInput>, and a math read with it is read without it after a reload"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"b\" functionSymbols'
            - "after a save and reload: <document> (the document's child 1)'s child 2 is"
            - "after a save and reload: it saves"
```

```yaml case
name: E is a letter unless parseScientificNotation
doenetML: <mathInput name="mi1" prefill="5E+1"/><mathInput name="mi2" prefill="5E+1" parseScientificNotation/>
expect:
    shows: "[5 E + 1] [50]"
    references:
        - { ref: $mi1, value: 5 E + 1 }
        - { ref: $mi2, value: 50 }
steps:
    - do: typeMath
      name: mi1
      value: 2x-3E+2
      expect:
          references:
              - { ref: $mi1, value: 2 x - 3 E + 2 }
    - do: typeMath
      name: mi2
      value: 2x-3E+2
      expect:
          references:
              - { ref: $mi2, value: 2x-300 }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "parseScientificNotation is an unsupported attribute on <mathInput>"
        fails:
            - "after the load: shows"
            - "after the load: $mi2 is"
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"mi2\" prefill=\"5E+1\" parseScientificNotation'
```

```yaml case
principle: TYPES-2.5
name: a reading setting written with a reference is an error at the attribute
doenetML: <booleanInput name="b"/><mathInput name="mi" unionFromU="$b"/><mathInput name="mj" splitSymbols="$b"/>
expect:
    diagnostics:
        - { level: error, marks: unionFromU="$b", code: doenet-e0090 }
        - { level: error, marks: splitSymbols="$b", code: doenet-e0090 }
expectedFailures:
    js:
        ref: "#3629"
        reason: "no error: each setting follows the boolean input"
        fails:
            - 'after the load: no error at "unionFromU=\"$b\""'
            - 'after the load: no error at "splitSymbols=\"$b\""'
    cells:
        ref: "#3625"
        reason: "splitSymbols written with a reference is an error at the whole input, and unionFromU is unsupported (#2996)"
        fails:
            - 'after the load: no error at "unionFromU=\"$b\""'
            - 'after the load: no error at "splitSymbols=\"$b\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "<mathInput name=\"mi\" unionFromU'
            - 'after the load: unexpected error cells-unsupported at "<mathInput name=\"mj\" splitSymbols'
```

```yaml case
principle: TYPES-2.5
name: a reading setting written with a reference is read without it
doenetML: <boolean name="t">true</boolean><mathInput name="mi" unionFromU="$t"/><p name="p">$mi</p>
expect:
    shows: "true [] ＿"
    diagnostics:
        - { level: error, marks: unionFromU="$t", code: doenet-e0090 }
steps:
    - do: typeMath
      name: mi
      value: A U B
      expect:
          showsOf:
              - { name: p, shows: "A U B" }
          diagnostics:
              - { level: error, marks: unionFromU="$t", code: doenet-e0090 }
expectedFailures:
    js:
        ref: "#3629"
        reason: "no error: unionFromU follows the boolean, and A U B is a union"
        fails:
            - 'after the load: no error at "unionFromU=\"$t\""'
            - "after step 1 (typeMath): p shows"
            - 'after step 1 (typeMath): no error at "unionFromU=\"$t\""'
    cells:
        ref: "#2996"
        reason: "unionFromU is unsupported on <mathInput>: an error at the whole input"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "unionFromU=\"$t\""'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"mi\" unionFromU'
            - 'after step 1 (typeMath): no error at "unionFromU=\"$t\""'
```

```yaml case
name: g is a function by default, and a word in braces is a subscript split or whole
doenetML: <mathInput name="a"/><mathInput name="b" splitSymbols="false"/><p name="p">$a|$b</p>
expect: { showsOf: [{ name: p, shows: "＿|＿" }] }
steps:
    - { do: typeMath, name: a, value: "g(x)", expect: { showsOf: [{ name: p, shows: "g(x)|＿" }] } }
    - { do: typeMath, name: a, value: "xy_{uv}", expect: { showsOf: [{ name: p, shows: "x y_{u v}|＿" }] } }
    - { do: typeMath, name: b, value: "xy_{uv}", expect: { showsOf: [{ name: p, shows: 'x y_{u v}|\operatorname{xy}_{\operatorname{uv}}' }] } }
expectedFailures:
    cells:
        ref: "#3598"
        reason: "an entry in an input with splitSymbols off is read split after a reload"
        fails:
            - "after a save and reload: <document>"
            - "after a save and reload: it saves"
```

```yaml case
name: the box keeps scientific notation as typed
principle: mathInput.box
doenetML: <mathInput name="mi" parseScientificNotation/><p name="p">$mi</p>
expect: { showsOf: [{ name: p, shows: "＿" }] }
steps:
    - { do: typeMath, name: mi, value: "2x-3E+2", expect: { showsOf: [{ name: mi, shows: "[2x-3E+2]" }, { name: p, shows: "2 x - 300" }] } }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "parseScientificNotation is an unsupported attribute"
        fails:
            - 'after the load: unexpected error cells-unsupported-attribute at "<mathInput name=\"mi\"'
            - "after step 1 (typeMath): mi shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<mathInput name=\"mi\"'
```

### mathInput.union-from-u: `unionFromU` reads a `U` standing apart as a union

**Statement.** With `unionFromU`, a capital `U` standing apart (a space before it, and a space or a
bracket after it) is a union: `A U B` and `A U(B)` are `A ∪ B`, while `A UB` is a product. Without
it, `U` is a letter. `∪` is a union either way (mathInput.entry).

```yaml case
name: a U standing apart is a union with unionFromU
doenetML: <mathInput name="mi"/><mathInput name="mu" unionFromU/>
expect: { shows: "[] []" }
steps:
    - do: typeMath
      name: mi
      value: A U C
      expect:
          references:
              - { ref: $mi, value: A U C }
    - do: typeMath
      name: mu
      value: A U B
      expect:
          references:
              - { ref: $mu, value: A union B }
    - do: typeMath
      name: mu
      value: A UB
      expect:
          references:
              - { ref: $mu, value: A U B }
    - do: typeMath
      name: mu
      value: A U(B)
      expect:
          references:
              - { ref: $mu, value: A union B }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "unionFromU is an unsupported attribute on <mathInput>"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"mu\" unionFromU/>"'
```

### mathInput.remove-strings: `removeStrings` takes text out of an entry before it is read

**Statement.** `removeStrings` lists, separated by spaces, text taken out of an entry before it is
read: `removeStrings="$ %"` reads `$45.23` as `45.23` and `78%` as `78`, and a `$` or `%` is taken
out whether it is written as is or escaped (`\$`, `\%`). A string may be several characters (`dx`),
or a comma (`removeStrings=","` reads `12,345` as `12345`). Without it, `$` and `%` are units, and
a comma left in makes a list, which a plain input takes as a blank (LISTS-1.7). It applies to a
`prefillLatex` too, and to a `prefill`, as the box shows it: where a removed string appears in the
LaTeX the box shows for the prefill, the value until the reader enters one is that LaTeX read as an
entry is, strings removed, so `prefill="$10" removeStrings="$"` is `10`. Where none appears, the
value is the prefill's math as it is. Either way the box still shows the prefill as written
(mathInput.prefill), so entering it unchanged doesn't change the value.

```yaml case
name: removeStrings takes text out before the entry is read
doenetML: <mathInput name="mi1" removeStrings=","/><mathInput name="mi2" removeStrings="$ %"/><mathInput name="mi3" removeStrings=", $ % dx"/><p name="p">$mi2</p><p name="q">$mi3</p>
expect: { shows: "[] [] [] ＿ ＿" }
steps:
    - do: typeMath
      name: mi1
      value: 12,345
      expect:
          references:
              - { ref: $mi1, value: 12345 }
    - do: typeMath
      name: mi2
      value: '\$45.23'
      expect:
          showsOf:
              - { name: p, shows: "45.23" }
    - do: typeMath
      name: mi2
      value: 78%
      expect:
          references:
              - { ref: $mi2, value: 78 }
    - do: typeMath
      name: mi3
      value: '\$34,000\%dx'
      expect:
          showsOf:
              - { name: q, shows: "34000" }
    - do: typeMath
      name: mi2
      value: "$5"
      expect:
          showsOf:
              - { name: p, shows: "5" }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "removeStrings is an unsupported attribute on <mathInput>"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"mi1\" removeStrings'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"mi2\" removeStrings'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"mi3\" removeStrings'
```

```yaml case
name: without removeStrings, $ and % are units
doenetML: <mathInput name="mi"/><mathInput name="mj"/><p name="p">$mi|$mj</p>
expect: { shows: "[] [] ＿|＿" }
steps:
    - do: typeMath
      name: mi
      value: '\$45.23'
      expect:
          showsOf:
              - { name: p, shows: '\$ 45.23|＿' }
    - do: typeMath
      name: mj
      value: '78\%'
      expect:
          showsOf:
              - { name: p, shows: '\$ 45.23|78 \%' }
```

```yaml case
name: removeStrings applies to a prefillLatex, which is shown as written
doenetML: <mathInput name="mi1" prefillLatex="\$10,000" removeStrings="$ ,"/><mathInput name="mi3" prefillLatex="12\%" removeStrings="%"/><p name="p">$mi1|$mi3</p>
expect:
    shows: '[$ 10,000] [12\%] 10000|12'
    references:
        - { ref: $mi1, value: 10000 }
        - { ref: $mi3, value: 12 }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "prefillLatex and removeStrings are unsupported attributes on <mathInput>"
        fails:
            - "after the load: shows"
            - "after the load: $mi1 is"
            - "after the load: $mi3 is"
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"mi1\" prefillLatex'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"mi3\" prefillLatex'
```

```yaml case
name: "with removeStrings, a prefill with a removed string in the LaTeX it shows starts as that LaTeX read as an entry"
doenetML: <mathInput name="mi" prefill="$10" removeStrings="$"/><mathInput name="mj" prefill="10%" removeStrings="%"/><p name="p">$mi|$mj</p>
expect:
    shows: '[\$ 10] [10 \%] 10|10'
    showsOf:
        - { name: p, shows: "10|10" }
expectedFailures:
    js:
        ref: "#3648"
        reason: "removeStrings isn't applied to a prefill: the values are the units $10 and 10%"
        fails:
            - "after the load: shows"
            - "after the load: p shows"
    cells:
        ref: "#2996"
        reason: "removeStrings is an unsupported attribute on <mathInput>; a unit in a prefill is read, with a warning (#3639)"
        fails:
            - "after the load: shows"
            - "after the load: p shows"
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"mi\" prefill=\"$10\" removeStrings'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"mj\" prefill=\"10%\" removeStrings'
            - 'unexpected warning cells-bad-math at "<mathInput name=\"mi\" prefill=\"$10\"'
            - 'unexpected warning cells-bad-math at "<mathInput name=\"mj\" prefill=\"10%\"'
```

```yaml case
name: "with removeStrings, a prefill naming another input is read as an entry while it is followed; one with no removed string keeps its math"
principle: INTERACTION-1.1
doenetML: |
    <mathInput name="pf">$100</mathInput><mathInput name="mi" removeStrings="$" prefill="$pf"/>
    <math name="h" functionSymbols="h">h(x)</math><mathInput name="mh" removeStrings="$" prefill="$h"/>
    <p name="p">$mi|$mh</p>
expect:
    shows: '[\$ 100] [\$ 100] h(x) [h(x)] 100|h(x)'
    showsOf:
        - { name: p, shows: "100|h(x)" }
steps:
    - do: typeMath
      name: pf
      value: '\$250'
      expect:
          shows: '[\$250] [\$ 250] h(x) [h(x)] 250|h(x)'
          showsOf:
              - { name: p, shows: "250|h(x)" }
    - do: typeMath
      name: mi
      value: '\$300'
      expect:
          shows: '[\$250] [\$300] h(x) [h(x)] 300|h(x)'
          showsOf:
              - { name: p, shows: "300|h(x)" }
    - do: typeMath
      name: pf
      value: '\$400'
      expect:
          shows: '[\$400] [\$300] h(x) [h(x)] 300|h(x)'
          showsOf:
              - { name: p, shows: "300|h(x)" }
expectedFailures:
    js:
        ref: "#3648"
        reason: "removeStrings isn't applied to a prefill: mi is the unit $100, then $250, until the reader enters a value"
        fails:
            - "after the load: shows"
            - "after the load: p shows"
            - "after step 1 (typeMath): shows"
            - "after step 1 (typeMath): p shows"
    cells:
        ref: "#3602"
        reason: "a prefill naming another input or a computed math is unsupported: errors, and no inputs; a unit in a math input's content is a warning (#3639)"
        fails:
            - "after the load: shows"
            - "after the load: p shows"
            - 'unexpected warning cells-bad-math at "<mathInput name=\"pf\">$100</mathInput>"'
            - 'unexpected error cells-unsupported at "<mathInput name=\"mi\" removeStrings=\"$\" prefill=\"$pf\"/>"'
            - 'unexpected error cells-unsupported at "<mathInput name=\"mh\" removeStrings=\"$\" prefill=\"$h\"/>"'
            - "after step 1 (typeMath): shows"
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): Error"
```

```yaml case
name: an unescaped dollar sign in a prefillLatex is removed too
principle: mathInput.prefill
doenetML: <mathInput name="mi" prefillLatex="$10,000" removeStrings="$ ,"/>
expect: { references: [{ ref: $mi, value: 10000 }] }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "prefillLatex and removeStrings are unsupported attributes"
        fails:
            - "after the load: $mi is"
            - 'after the load: unexpected error cells-unsupported-attribute at "<mathInput name=\"mi\"'
```

## What it holds

### mathInput.value: its value is the last entry; `immediateValue` follows the typing

**Statement.** A math input's value, `$mi` or `$mi.value`, is what the reader last entered (Enter,
or leaving the input), or what it is bound to (INTERACTION-1.1); `immediateValue` is what is typed
now, entered or not, and is the value again once it is entered; a change to the value from
elsewhere replaces an edit not entered (INTERACTION-1.8). A bound input
writes what is entered, not what is typed (INTERACTION-1.1), and an action triggered with the input
(`triggerWith="$mi"`) runs on an entry, not on a keystroke (ACTIONS-1.1). An index reaches an entry of the value
(`$mi[2]`, NAMES-1.3), and the value's properties are a math's (`numDimensions`, `x`, `y`,
`vector`, `matrix`, `list`; math.entries). An empty entry makes the value a blank,
and an entry may be a tuple of another size than the last. An input bound to another input's value
takes what is entered there; one bound to its `immediateValue` takes what is typed there as it is
typed, and an entry in it is written back to that input's value (INTERACTION-1.8).

```yaml case
name: the value is the last entry; an empty entry is a blank
doenetML: <mathInput name="mi" prefill="x+1"/><p name="p">$mi</p>
expect:
    shows: "[x + 1] x + 1"
    references:
        - { ref: $mi.value, value: x+1 }
        - { ref: $mi.immediateValue, value: x+1 }
steps:
    - do: typeMath
      name: mi
      value: x+13
      expect:
          shows: "[x + 13] x + 13"
          references:
              - { ref: $mi.value, value: x+13 }
              - { ref: $mi.immediateValue, value: x+13 }
    - do: typeMath
      name: mi
      value: ""
      expect:
          shows: "[] ＿"
expectedFailures:
    cells:
        ref: "#3474"
        reason: "a reference check of $mi.value or $mi.immediateValue reads no value"
        fails:
            - "after the load: $mi.value is"
            - "after the load: $mi.immediateValue is"
            - "after step 1 (typeMath): $mi.value is"
            - "after step 1 (typeMath): $mi.immediateValue is"
```

```yaml case
name: what is typed and not entered is the immediate value, not the value
doenetML: <mathInput name="mi" prefill="x+1"/><p name="p">$mi|$mi.immediateValue</p>
expect: { shows: "[x + 1] x + 1|x + 1" }
steps:
    - do: editMath
      name: mi
      value: x+12
      expect: { shows: "[x + 12] x + 1|x + 12" }
    - do: typeMath
      name: mi
      value: x+12
      expect: { shows: "[x + 12] x + 12|x + 12" }
expectedFailures:
    cells:
        ref: "#3627"
        reason: "the box shows the value while an edit is typed"
        fails:
            - "after step 1 (editMath): shows"
```

```yaml case
name: an input bound to another's value or immediate value
doenetML: |
    <mathInput name="mi1" prefill="x+1"/>
    <mathInput name="mi2" bindValueTo="$mi1"/>
    <mathInput name="mi3" bindValueTo="$mi1.immediateValue"/>
expect: { shows: "[x + 1] [x + 1] [x + 1]" }
steps:
    - do: editMath
      name: mi1
      value: x+5
      expect: { shows: "[x + 5] [x + 1] [x + 5]" }
    - do: typeMath
      name: mi2
      value: z
      expect: { shows: "[z] [z] [z]" }
    - do: typeMath
      name: mi1
      value: x+12
      expect: { shows: "[x + 12] [x + 12] [x + 12]" }
    - do: typeMath
      name: mi3
      value: x+123
      expect: { shows: "[x + 123] [x + 123] [x + 123]" }
    - do: typeMath
      name: mi2
      value: y
      expect: { shows: "[y] [y] [y]" }
expectedFailures:
    cells:
        ref: "#3627"
        reason: "the box shows the value while an edit is typed"
        fails:
            - "after step 1 (editMath): shows"
```

```yaml case
name: a bound input writes what is entered, not what is typed
doenetML: <math name="m">1+2x</math><mathInput name="mi" bindValueTo="$m"/><mathInput name="mc">$m</mathInput>
expect: { shows: "1 + 2 x [1 + 2 x] [1 + 2 x]" }
steps:
    - do: editMath
      name: mi
      value: xy
      expect: { shows: "1 + 2 x [x y] [1 + 2 x]" }
    - do: typeMath
      name: mi
      value: xy
      expect: { shows: "x y [x y] [x y]" }
    - do: editMath
      name: mc
      value: qr
      expect: { shows: "x y [x y] [q r]" }
    - do: typeMath
      name: mc
      value: qr
      expect: { shows: "q r [q r] [q r]" }
expectedFailures:
    cells:
        ref: "#3627"
        reason: "the box shows the value while an edit is typed"
        fails:
            - "after step 1 (editMath): shows"
            - "after step 3 (editMath): shows"
```

```yaml case
name: a math read from the value follows a tuple of another size
doenetML: <mathInput name="a"/><p name="p"><math extend="$a.value"/></p>
expect: { shows: "[] ＿" }
steps:
    - do: typeMath
      name: a
      value: (1,2,3)
      expect: { shows: "[(1, 2, 3)] (1, 2, 3)" }
    - do: typeMath
      name: a
      value: (2,3)
      expect: { shows: "[(2, 3)] (2, 3)" }
```

```yaml case
principle: NAMES-1.3
name: an index reaches an entry of the value
doenetML: <mathInput name="mi" prefill="(1,2)"/><p name="p">$mi[2]</p>
expect: { shows: "[(1, 2)] 2" }
steps:
    - do: typeMath
      name: mi
      value: (a,b,c)
      expect: { shows: "[(a, b, c)] b" }
```

```yaml case
name: the value has a math's properties
doenetML: <mathInput name="mi" prefill="(1,2)"/><p name="p">$mi.numDimensions; $mi.x; $mi.y; $mi.vector; $mi.list</p>
expect: { shows: "[(1, 2)] 2; 1; 2; (1, 2); 1, 2" }
steps:
    - do: typeMath
      name: mi
      value: (a,b,c)
      expect: { shows: "[(a, b, c)] 3; a; b; (a, b, c); a, b, c" }
    - do: typeMath
      name: mi
      value: xyz
      expect: { shows: "[xyz] 1; x y z; ＿; x y z; x y z" }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "a math input has no props vector and list; the box shows xyz in text notation (#3630)"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$mi.vector"'
            - 'unexpected error cells-unknown-prop at "$mi.list"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
```

```yaml case
name: a tuple's z, vector entries and column matrix
doenetML: <mathInput name="mi" prefill="(1,2)"/><mathInput name="i" prefill="2"/><p name="p">$mi.z; $mi.vector[$i]; $mi.matrix; $mi.matrixSize; $mi.numRows; $mi.numColumns; $mi.matrix[$i]</p>
expect:
    showsOf:
        - {
              name: p,
              shows: '＿; 2; \begin{bmatrix} 1 \ 2 \end{bmatrix}; 2, 1; 2; 1; \begin{bmatrix} 2 \end{bmatrix}',
          }
steps:
    - do: typeMath
      name: mi
      value: '\langle 5,4,3\rangle'
      expect:
          showsOf:
              - {
                    name: p,
                    shows: '3; 4; \begin{bmatrix} 5 \ 4 \ 3 \end{bmatrix}; 3, 1; 3; 1; \begin{bmatrix} 4 \end{bmatrix}',
                }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "a math input has no props vector, matrix, matrixSize, numRows, numColumns"
        fails:
            - "after the load: p shows"
            - 'unexpected error cells-unknown-prop at "$mi.vector[$i]"'
            - 'unexpected error cells-unknown-prop at "$mi.matrix"'
            - 'unexpected error cells-unknown-prop at "$mi.matrixSize"'
            - 'unexpected error cells-unknown-prop at "$mi.numRows"'
            - 'unexpected error cells-unknown-prop at "$mi.numColumns"'
            - 'unexpected error cells-unknown-prop at "$mi.matrix[$i]"'
            - "after step 1 (typeMath): p shows"
```

```yaml case
name: an action triggered with the input runs on an entry, not on a keystroke
doenetML: <mathInput name="mi"/><number name="n">0</number><updateValue triggerWith="$mi" target="$n" newValue="$n+1"/>
expect: { shows: "[] 0" }
steps:
    - do: editMath
      name: mi
      value: y
      expect: { shows: "[y] 0" }
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[x] 1" }
    - do: typeMath
      name: mi
      value: y+x
      expect: { shows: "[y + x] 2" }
expectedFailures:
    cells:
        ref: "#3014, #3627"
        reason: "it fires once per action of the input: once for a keystroke, three times for a typed entry (#3014); the box shows the value while an edit is typed (#3627)"
        fails:
            - "after step 1 (editMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
```

```yaml case
name: an extend of an input bound to a formula shares its box and its value, and an entry in it lands on what the formula reads
principle: [INTERACTION-1.1, SAVING-2.2]
doenetML: |
    <math name="m" simplify>1+<math name="k">3x</math></math><mathInput name="mi" bindValueTo="$m" prefill="x^2"/><mathInput name="mi2" extend="$mi"/><mathInput name="mc" prefill="x^2">$m</mathInput><mathInput name="mc2" extend="$mc"/>
    <p name="p">$m|$k|$mi|$mi2|$mc2</p>
expect: { showsOf: [{ name: p, shows: "3 x + 1|3 x|3 x + 1|3 x + 1|3 x + 1" }, { name: mi, shows: "[3x + 1]" }, { name: mi2, shows: "[3x + 1]" }, { name: mc2, shows: "[3x + 1]" }] }
steps:
    - { do: editMath, name: mi, value: "xy", expect: { showsOf: [{ name: mi, shows: "[xy]" }, { name: mi2, shows: "[xy]" }, { name: mc, shows: "[3x + 1]" }, { name: p, shows: "3 x + 1|3 x|3 x + 1|3 x + 1|3 x + 1" }] } }
    - { do: typeMath, name: mi2, value: "qr", expect: { showsOf: [{ name: mi, shows: "[q r]" }, { name: mi2, shows: "[q r]" }, { name: mc, shows: "[q r]" }, { name: p, shows: "q r|q r - 1|q r|q r|q r" }] } }
    - { do: typeMath, name: mc2, value: "xy", expect: { showsOf: [{ name: mi, shows: "[x y]" }, { name: mc, shows: "[x y]" }, { name: p, shows: "x y|x y - 1|x y|x y|x y" }] } }
expectedFailures:
    cells:
        ref: "#3821, #3627"
        reason: "an entry doesn't reach a math nested in the bound one, and the box doesn't hold an edit"
        fails:
            - "after step 1 (editMath): mi shows"
            - "after step 1 (editMath): mi2 shows"
            - "after step 2 (typeMath): mi shows"
            - "after step 2 (typeMath): mi2 shows"
            - "after step 2 (typeMath): mc shows"
            - "after step 2 (typeMath): p shows"
            - "after step 3 (typeMath): mi shows"
            - "after step 3 (typeMath): mc shows"
            - "after step 3 (typeMath): p shows"
```

```yaml case
name: an edit in an input bound to another's immediate value isn't written until it is entered
principle: INTERACTION-1.8
doenetML: <mathInput name="mi1" prefill="x+1"/><mathInput name="mi2">$mi1.immediateValue</mathInput><p name="p">$mi1|$mi1.immediateValue|$mi2|$mi2.immediateValue</p>
expect: { showsOf: [{ name: p, shows: "x + 1|x + 1|x + 1|x + 1" }] }
steps:
    - { do: editMath, name: mi1, value: "x+12", expect: { showsOf: [{ name: p, shows: "x + 1|x + 12|x + 12|x + 12" }] } }
    - { do: typeMath, name: mi1, value: "x+12", expect: { showsOf: [{ name: p, shows: "x + 12|x + 12|x + 12|x + 12" }] } }
    - { do: editMath, name: mi2, value: "x+123", expect: { showsOf: [{ name: mi1, shows: "[x+12]" }, { name: p, shows: "x + 12|x + 12|x + 12|x + 123" }] } }
    - { do: typeMath, name: mi2, value: "x+123", expect: { showsOf: [{ name: p, shows: "x + 123|x + 123|x + 123|x + 123" }] } }
```

```yaml case
name: an input bound to a fixed math holds what is typed until it is entered, and then snaps back, an emptied one too
principle: [INTERACTION-1.1, INTERACTION-1.8]
doenetML: |
    <math name="f" fixed>1</math><mathInput name="mf">$f</mathInput><mathInput name="mg" bindValueTo="$f"/><mathInput name="mx" extend="$mf"/><p name="p">$mf|$mf.immediateValue|$mg.immediateValue</p>
expect:
    showsOf: [{ name: p, shows: "1|1|1" }]
    diagnostics:
        - { level: warning, marks: '<mathInput name="mf">$f</mathInput>', quotes: ["$f"] }
        - { level: warning, marks: '<mathInput name="mg" bindValueTo="$f"/>', quotes: ["$f"] }
steps:
    - do: editMath
      name: mf
      value: ""
      expect:
          showsOf: [{ name: mf, shows: "[]" }, { name: mx, shows: "[]" }, { name: p, shows: "1|＿|1" }]
          diagnostics:
              - { level: warning, marks: '<mathInput name="mf">$f</mathInput>', quotes: ["$f"] }
              - { level: warning, marks: '<mathInput name="mg" bindValueTo="$f"/>', quotes: ["$f"] }
    - do: typeMath
      name: mf
      value: ""
      expect:
          showsOf: [{ name: mf, shows: "[1]" }, { name: mx, shows: "[1]" }, { name: p, shows: "1|1|1" }]
          diagnostics:
              - { level: warning, marks: '<mathInput name="mf">$f</mathInput>', quotes: ["$f"] }
              - { level: warning, marks: '<mathInput name="mg" bindValueTo="$f"/>', quotes: ["$f"] }
    - do: editMath
      name: mx
      value: "12"
      expect:
          showsOf: [{ name: mf, shows: "[12]" }, { name: mx, shows: "[12]" }, { name: p, shows: "1|12|1" }]
          diagnostics:
              - { level: warning, marks: '<mathInput name="mf">$f</mathInput>', quotes: ["$f"] }
              - { level: warning, marks: '<mathInput name="mg" bindValueTo="$f"/>', quotes: ["$f"] }
    - do: typeMath
      name: mx
      value: "12"
      expect:
          showsOf: [{ name: mf, shows: "[1]" }, { name: mx, shows: "[1]" }, { name: p, shows: "1|1|1" }]
          diagnostics:
              - { level: warning, marks: '<mathInput name="mf">$f</mathInput>', quotes: ["$f"] }
              - { level: warning, marks: '<mathInput name="mg" bindValueTo="$f"/>', quotes: ["$f"] }
    - do: editMath
      name: mg
      value: ""
      expect:
          showsOf: [{ name: mg, shows: "[]" }, { name: p, shows: "1|1|＿" }]
          diagnostics:
              - { level: warning, marks: '<mathInput name="mf">$f</mathInput>', quotes: ["$f"] }
              - { level: warning, marks: '<mathInput name="mg" bindValueTo="$f"/>', quotes: ["$f"] }
    - do: typeMath
      name: mg
      value: ""
      expect:
          showsOf: [{ name: mg, shows: "[1]" }, { name: p, shows: "1|1|1" }]
          diagnostics:
              - { level: warning, marks: '<mathInput name="mf">$f</mathInput>', quotes: ["$f"] }
              - { level: warning, marks: '<mathInput name="mg" bindValueTo="$f"/>', quotes: ["$f"] }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the bindings"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mf\">$f</mathInput>" quoting ["$f"]'
            - 'after the load: no warning at "<mathInput name=\"mg\" bindValueTo=\"$f\"/>" quoting ["$f"]'
            - 'after step 1 (editMath): no warning at "<mathInput name=\"mf\">$f</mathInput>" quoting ["$f"]'
            - 'after step 1 (editMath): no warning at "<mathInput name=\"mg\" bindValueTo=\"$f\"/>" quoting ["$f"]'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mf\">$f</mathInput>" quoting ["$f"]'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mg\" bindValueTo=\"$f\"/>" quoting ["$f"]'
            - 'after step 3 (editMath): no warning at "<mathInput name=\"mf\">$f</mathInput>" quoting ["$f"]'
            - 'after step 3 (editMath): no warning at "<mathInput name=\"mg\" bindValueTo=\"$f\"/>" quoting ["$f"]'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mf\">$f</mathInput>" quoting ["$f"]'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mg\" bindValueTo=\"$f\"/>" quoting ["$f"]'
            - 'after step 5 (editMath): no warning at "<mathInput name=\"mf\">$f</mathInput>" quoting ["$f"]'
            - 'after step 5 (editMath): no warning at "<mathInput name=\"mg\" bindValueTo=\"$f\"/>" quoting ["$f"]'
            - 'after step 6 (typeMath): no warning at "<mathInput name=\"mf\">$f</mathInput>" quoting ["$f"]'
            - 'after step 6 (typeMath): no warning at "<mathInput name=\"mg\" bindValueTo=\"$f\"/>" quoting ["$f"]'
    cells:
        ref: "#3178, #4329, #3627"
        reason: "no warning at the bindValueTo; the immediate value is a blank, and the box doesn't hold an edit"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "<mathInput name=\"mg\" bindValueTo=\"$f\"/>" quoting ["$f"]'
            - "after step 1 (editMath): mf shows"
            - "after step 1 (editMath): mx shows"
            - "after step 1 (editMath): p shows"
            - 'after step 1 (editMath): no warning at "<mathInput name=\"mg\" bindValueTo=\"$f\"/>" quoting ["$f"]'
            - "after step 2 (typeMath): p shows"
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mg\" bindValueTo=\"$f\"/>" quoting ["$f"]'
            - "after step 3 (editMath): mf shows"
            - "after step 3 (editMath): mx shows"
            - "after step 3 (editMath): p shows"
            - 'after step 3 (editMath): no warning at "<mathInput name=\"mg\" bindValueTo=\"$f\"/>" quoting ["$f"]'
            - "after step 4 (typeMath): p shows"
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mg\" bindValueTo=\"$f\"/>" quoting ["$f"]'
            - "after step 5 (editMath): mg shows"
            - "after step 5 (editMath): p shows"
            - 'after step 5 (editMath): no warning at "<mathInput name=\"mg\" bindValueTo=\"$f\"/>" quoting ["$f"]'
            - "after step 6 (typeMath): p shows"
            - 'after step 6 (typeMath): no warning at "<mathInput name=\"mg\" bindValueTo=\"$f\"/>" quoting ["$f"]'
```

```yaml case
name: an input bound to a formula of two changeable maths holds what is typed until it is entered, and then snaps back
principle: [INTERACTION-2.2, INTERACTION-1.8]
doenetML: |
    <math name="m">1+<math>2x</math><math>z</math></math><mathInput name="mi" bindValueTo="$m"/><mathInput name="mi2" extend="$mi"/><p name="p">$m|$mi.immediateValue</p>
expect:
    showsOf: [{ name: p, shows: "1 + 2 x z|1 + 2 x z" }]
    diagnostics:
        - { level: warning, marks: '<mathInput name="mi" bindValueTo="$m"/>', quotes: ["$m"] }
steps:
    - do: editMath
      name: mi
      value: "xy"
      expect:
          showsOf: [{ name: mi, shows: "[xy]" }, { name: mi2, shows: "[xy]" }, { name: p, shows: "1 + 2 x z|x y" }]
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" bindValueTo="$m"/>', quotes: ["$m"] }
    - do: typeMath
      name: mi
      value: "xy"
      expect:
          showsOf: [{ name: mi, shows: "[1 + 2 x z]" }, { name: mi2, shows: "[1 + 2 x z]" }, { name: p, shows: "1 + 2 x z|1 + 2 x z" }]
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" bindValueTo="$m"/>', quotes: ["$m"] }
    - do: typeMath
      name: mi2
      value: "q"
      expect:
          showsOf: [{ name: mi, shows: "[1 + 2 x z]" }, { name: mi2, shows: "[1 + 2 x z]" }, { name: p, shows: "1 + 2 x z|1 + 2 x z" }]
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" bindValueTo="$m"/>', quotes: ["$m"] }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\" bindValueTo=\"$m\"/>" quoting ["$m"]'
            - 'after step 1 (editMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$m\"/>" quoting ["$m"]'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$m\"/>" quoting ["$m"]'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$m\"/>" quoting ["$m"]'
    cells:
        ref: "#3178, #3627"
        reason: "no warning at the binding, and the box doesn't hold an edit"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\" bindValueTo=\"$m\"/>" quoting ["$m"]'
            - "after step 1 (editMath): mi shows"
            - "after step 1 (editMath): mi2 shows"
            - "after step 1 (editMath): p shows"
            - 'after step 1 (editMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$m\"/>" quoting ["$m"]'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$m\"/>" quoting ["$m"]'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$m\"/>" quoting ["$m"]'
```

```yaml case
name: an input bound to a math of one word holds it as one symbol, and writes one
principle: INTERACTION-1.1
doenetML: <math name="w">x2</math><math name="m" splitSymbols="false">xyz</math><mathInput name="a" bindValueTo="$w"/><mathInput name="b" splitSymbols="false" bindValueTo="$m"/><p name="p">$w|$a|$m|$b</p>
expect: { showsOf: [{ name: p, shows: '\operatorname{x2}|\operatorname{x2}|\operatorname{xyz}|\operatorname{xyz}' }] }
steps:
    - { do: typeMath, name: a, value: "xu9j", expect: { showsOf: [{ name: p, shows: '\operatorname{xu9j}|\operatorname{xu9j}|\operatorname{xyz}|\operatorname{xyz}' }] } }
    - { do: typeMath, name: b, value: "xyuv", expect: { showsOf: [{ name: p, shows: '\operatorname{xu9j}|\operatorname{xu9j}|\operatorname{xyuv}|\operatorname{xyuv}' }] } }
expectedFailures:
    cells:
        ref: "#3598"
        reason: "the entry is read split after a reload"
        fails:
            - "after a save and reload: <document>"
            - "after a save and reload: it saves"
```

```yaml case
name: an action an entry triggers reads the math entered
principle: ACTIONS-1.1
doenetML: <mathInput name="mi"/><p name="p"><math simplify name="x">x</math></p><updateValue triggerWith="$mi" target="$x" newValue="$x+$mi"/>
expect: { showsOf: [{ name: p, shows: "x" }] }
steps:
    - { do: editMath, name: mi, value: "x", expect: { showsOf: [{ name: p, shows: "x" }] } }
    - { do: typeMath, name: mi, value: "x", expect: { showsOf: [{ name: p, shows: "2 x" }] } }
    - { do: typeMath, name: mi, value: "y+x", expect: { showsOf: [{ name: p, shows: "3 x + y" }] } }
expectedFailures:
    cells:
        ref: "#4325"
        reason: "the action runs at each edit, and three times at an entry"
        fails:
            - "after step 1 (editMath): p shows"
            - "after step 2 (typeMath): p shows"
            - "after step 3 (typeMath): p shows"
```

```yaml case
name: a mathList and a numberList made from a math input's list follow the entry
principle: list.typed-tags
doenetML: <mathInput name="mi" prefill="(x,4)"/><p name="p"><mathList>$mi.list</mathList>|<numberList>$mi.list</numberList></p>
expect:
    showsOf: [{ name: p, shows: "x, 4|NaN, 4" }]
    diagnostics: [{ level: warning, marks: <mathList>$mi.list</mathList> }, { level: warning, marks: <numberList>$mi.list</numberList> }]
steps:
    - do: typeMath
      name: mi
      value: "(5,y,7)"
      expect:
          showsOf: [{ name: p, shows: "5, y, 7|5, NaN, 7" }]
          diagnostics: [{ level: warning, marks: <mathList>$mi.list</mathList> }, { level: warning, marks: <numberList>$mi.list</numberList> }]
expectedFailures:
    cells:
        ref: "#2996"
        reason: "a math input has no list property"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unknown-prop at "$mi.list"'
            - "after step 1 (typeMath): p shows"
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$mi.list"'
```

```yaml case
principle: SAVING-2.4
name: an edit whose value changes from elsewhere is gone, and doesn't come back when its case, withheld, is shown again
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <mathInput name="x" prefill="1"/>
    <conditionalContent name="cc"><case condition="$b"><mathInput name="w" bindValueTo="$x"/></case></conditionalContent>
    <p>$x</p>
expect: { shows: "[true] [1] [1] 1" }
steps:
    # an edit, withheld, whose value changes while the case is withheld
    - { do: editMath, name: cc.w, value: "4", expect: { shows: "[true] [1] [4] 1" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [«a»] «a»" } }
    - { do: typeMath, name: x, value: "8", expect: { shows: "[false] [8] 8" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [8] [8] 8" } }
    # an edit whose value changes while it is shown, then comes back while the case is withheld
    - { do: typeMath, name: cc.w, value: "4", expect: { shows: "[true] [4] [4] 4" } }
    - { do: editMath, name: cc.w, value: "6", expect: { shows: "[true] [4] [6] 4" } }
    - { do: typeMath, name: x, value: "8", expect: { shows: "[true] [8] [8] 8" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [8] 8" } }
    - { do: typeMath, name: x, value: "4", expect: { shows: "[false] [4] 4" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [4] [4] 4" } }
    # the value changes to the edit itself, and the edit is the value
    - { do: editMath, name: cc.w, value: "6", expect: { shows: "[true] [4] [6] 4" } }
    - { do: typeMath, name: x, value: "6", expect: { shows: "[true] [6] [6] 6" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [6] 6" } }
    - { do: typeMath, name: x, value: "4", expect: { shows: "[false] [4] 4" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [4] [4] 4" } }
    # the same through a reload while the case is withheld
    - { do: editMath, name: cc.w, value: "6", expect: { shows: "[true] [4] [6] 4" } }
    - { do: typeMath, name: x, value: "8", expect: { shows: "[true] [8] [8] 8" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [8] 8" } }
    - { do: typeMath, name: x, value: "4", expect: { shows: "[false] [4] 4" } }
    - { do: reload, expect: { shows: "[false] [4] 4" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [4] [4] 4" } }
    - { do: editMath, name: cc.w, value: "6", expect: { shows: "[true] [4] [6] 4" } }
    - { do: typeMath, name: x, value: "6", expect: { shows: "[true] [6] [6] 6" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [6] 6" } }
    - { do: typeMath, name: x, value: "4", expect: { shows: "[false] [4] 4" } }
    - { do: reload, expect: { shows: "[false] [4] 4" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [4] [4] 4" } }
    # with an else
    - do: load
      doenetML: |
          <booleanInput name="b" prefill="true"/>
          <mathInput name="x" prefill="1"/>
          <conditionalContent name="cc"><case condition="$b"><mathInput name="w" bindValueTo="$x"/></case><else>no</else></conditionalContent>
          <p>$x</p>
      expect: { shows: "[true] [1] [1] 1" }
    - { do: editMath, name: cc.w, value: "4", expect: { shows: "[true] [1] [4] 1" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [«b»] no «b»" } }
    - { do: typeMath, name: x, value: "8", expect: { shows: "[false] [8] no 8" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [8] [8] 8" } }
    - { do: editMath, name: cc.w, value: "6", expect: { shows: "[true] [8] [6] 8" } }
    - { do: typeMath, name: x, value: "6", expect: { shows: "[true] [6] [6] 6" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [6] no 6" } }
    - { do: typeMath, name: x, value: "4", expect: { shows: "[false] [4] no 4" } }
    - { do: reload, expect: { shows: "[false] [4] no 4" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [4] [4] 4" } }
    # with an else, without a reload: the value changes to the edit itself
    - { do: editMath, name: cc.w, value: "6", expect: { shows: "[true] [4] [6] 4" } }
    - { do: typeMath, name: x, value: "6", expect: { shows: "[true] [6] [6] 6" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [6] no 6" } }
    - { do: typeMath, name: x, value: "4", expect: { shows: "[false] [4] no 4" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [4] [4] 4" } }
    # with an else: the value changes while shown, then comes back while the case is withheld
    - { do: editMath, name: cc.w, value: "6", expect: { shows: "[true] [4] [6] 4" } }
    - { do: typeMath, name: x, value: "8", expect: { shows: "[true] [8] [8] 8" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [8] no 8" } }
    - { do: typeMath, name: x, value: "4", expect: { shows: "[false] [4] no 4" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [4] [4] 4" } }
    - { do: editMath, name: cc.w, value: "6", expect: { shows: "[true] [4] [6] 4" } }
    - { do: typeMath, name: x, value: "8", expect: { shows: "[true] [8] [8] 8" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [8] no 8" } }
    - { do: typeMath, name: x, value: "4", expect: { shows: "[false] [4] no 4" } }
    - { do: reload, expect: { shows: "[false] [4] no 4" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [4] [4] 4" } }
    # the value comes back while the input is shown, and through a reload
    - { do: typeMath, name: cc.w, value: "1", expect: { shows: "[true] [1] [1] 1" } }
    - { do: editMath, name: cc.w, value: "6", expect: { shows: "[true] [1] [6] 1" } }
    - { do: typeMath, name: x, value: "8", expect: { shows: "[true] [8] [8] 8" } }
    - { do: typeMath, name: x, value: "1", expect: { shows: "[true] [1] [1] 1" } }
    - { do: reload, expect: { shows: "[true] [1] [1] 1" } }
expectedFailures:
    cells:
        ref: "#3460, #4434"
        reason: "a bound math input's box shows its value while an edit is typed; the edit comes back when the value returns to what it was typed over, and is entered while the case is withheld or at a reload"
        fails:
            - "after step 1 (editMath): shows"
            - "after step 6 (editMath): shows"
            - "after step 9 (typeMath): shows"
            - "after step 10 (setBoolean): shows"
            - "after step 11 (editMath): shows"
            - "after step 16 (editMath): shows"
            - "after step 19 (typeMath): shows"
            - "after step 20 (reload): shows"
            - "after step 21 (setBoolean): shows"
            - "after step 22 (editMath): shows"
            - "after step 26 (reload): shows"
            - "after step 27 (setBoolean): shows"
            - "after step 29 (editMath): shows"
            - "after step 33 (editMath): shows"
            - "after step 39 (editMath): shows"
            - "after step 42 (typeMath): shows"
            - "after step 43 (setBoolean): shows"
            - "after step 44 (editMath): shows"
            - "after step 49 (editMath): shows"
            - "after step 52 (typeMath): shows"
            - "after step 53 (reload): shows"
            - "after step 54 (setBoolean): shows"
            - "after step 56 (editMath): shows"
            - "after step 59 (reload): shows"
```

### mathInput.display: 10 significant digits by default; its display settings pass to its value, which keeps every digit

**Statement.** A math input has a math's display settings (`displayDigits`, `displayDecimals`,
`displaySmallAsZero`, `padZeros`, `avoidScientificNotation`; math.rounding), with its own defaults:
10 significant digits, and `displaySmallAsZero` off. They pass to `$mi`, `$mi.value` and
`$mi.immediateValue` unless a math that reads them writes its own (VALUES-2.1, PROPERTIES-1.1); the
value keeps every digit, whatever is shown.

```yaml case
principle: PROPERTIES-1.1
name: an input's display settings pass to its value, which keeps every digit
doenetML: |
    <mathInput name="b" displayDigits="3" prefill="2.4295639461593"/>
    <mathInput name="c" displaySmallAsZero prefill="sin(2x)"/>
    <p name="p">$b|$b.value|<math extend="$b" displayDigits="5"/>|$c.immediateValue</p>
expect:
    showsOf:
        - { name: p, shows: '2.43|2.43|2.4296|\sin(2 x)' }
    references:
        - { ref: $b, value: 2.4295639461593 }
steps:
    - do: typeMath
      name: c
      value: "0.0000000000000004x"
      expect:
          showsOf:
              - { name: p, shows: "2.43|2.43|2.4296|0 x" }
          references:
              - { ref: $c, value: 0.0000000000000004x }
expectedFailures:
    cells:
        ref: "#3603"
        reason: "value and immediateValue drop the input's display settings"
        fails:
            - "after the load: p shows"
            - "after step 1 (typeMath): p shows"
```

```yaml case
name: a math input shows 10 significant digits by default, and doesn't show a small number as zero
doenetML: |
    <mathInput name="a" prefill="123.4567891234"/>
    <p name="p">$a|<math extend="$a" displayDigits="4" displayDecimals="2"/>|<math extend="$a" displaySmallAsZero/></p>
expect:
    shows: "[123.4567891] 123.4567891|123.46|123.4567891"
steps:
    - do: typeMath
      name: a
      value: "98765.4321876"
      expect: { shows: "[98765.43219] 98765.43219|98765.43|98765.43219" }
    - do: typeMath
      name: a
      value: "0.00000000000000004736286523434185"
      expect:
          showsOf:
              - { name: p, shows: "4.736286523 10^{-17}|4.736 10^{-17}|0" }
expectedFailures:
    cells:
        ref: "#3630"
        reason: "a math's default rounding, and displaySmallAsZero on; the box isn't rounded; after a reload the small number shows 4.74 · 10^-17, not 0"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): p shows"
            - "after a save and reload: <p>"
```

```yaml case
name: an input bound to a math rounds by its own settings, and writes every digit of an entry
principle: INTERACTION-1.1
doenetML: |
    <p name="q"><math name="b" displayDigits="10">5</math></p><mathInput name="b2" bindValueTo="$b" displayDigits="3"/><mathInput name="b3" bindValueTo="$b" displayDecimals="4"/><p name="p">$b2|$b3</p><graph><point name="P">($b2, 1)</point></graph>
    <math name="s" displaySmallAsZero="false">x</math><mathInput name="s2" bindValueTo="$s" displaySmallAsZero displayDigits="3"/><p name="r">$s|$s2</p>
expect: { showsOf: [{ name: q, shows: "5" }, { name: p, shows: "5|5" }] }
steps:
    - do: typeMath
      name: b2
      value: "9.3935596792746"
      expect:
          showsOf: [{ name: q, shows: "9.393559679" }, { name: b2, shows: "[9.39]" }, { name: b3, shows: "[9.3936]" }, { name: p, shows: "9.39|9.3936" }]
          references: [{ ref: $b, value: 9.3935596792746 }]
          renders: { P: { coords: [9.3935596792746, 1] } }
    - do: drag
      name: P
      to: [2.142218345836, 1]
      expect:
          showsOf: [{ name: q, shows: "2.142218346" }, { name: b2, shows: "[2.14]" }, { name: b3, shows: "[2.1422]" }, { name: p, shows: "2.14|2.1422" }]
          references: [{ ref: $b, value: 2.142218345836 }]
    - do: typeMath
      name: s2
      value: "0.0000000000000004x+2"
      expect: { showsOf: [{ name: s2, shows: "[0 x + 2]" }, { name: r, shows: '4 10^{-16} x + 2|0 x + 2' }] }
expectedFailures:
    cells:
        ref: "#3630"
        reason: "the box isn't rounded"
        fails:
            - "after step 1 (typeMath): b2 shows"
            - "after step 1 (typeMath): b3 shows"
            - "after step 2 (drag): b2 shows"
            - "after step 2 (drag): b3 shows"
            - "after step 3 (typeMath): s2 shows"
            - "after a save and reload: <p>"
```

```yaml case
name: displayDecimals on an input rounds its box and its value, which keeps every digit
doenetML: <mathInput name="a" displayDecimals="2" prefill="3"/><p name="p">$a|$a.immediateValue</p><graph><point name="P">($a, 1)</point></graph>
expect: { showsOf: [{ name: p, shows: "3|3" }] }
steps:
    - { do: typeMath, name: a, value: "345.15389319", expect: { showsOf: [{ name: a, shows: "[345.15]" }, { name: p, shows: "345.15|345.15" }], references: [{ ref: $a, value: 345.15389319 }] } }
    - { do: drag, name: P, to: [7.936497798143, 1], expect: { showsOf: [{ name: a, shows: "[7.94]" }, { name: p, shows: "7.94|7.94" }], references: [{ ref: $a, value: 7.936497798143 }] } }
expectedFailures:
    cells:
        ref: "#3630, #3603"
        reason: "the box and the immediate value aren't rounded"
        fails:
            - "after step 1 (typeMath): a shows"
            - "after step 1 (typeMath): p shows"
            - "after step 2 (drag): a shows"
            - "after step 2 (drag): p shows"
```

```yaml case
name: the box shows a rounded small number in scientific notation
principle: mathInput.box
doenetML: <mathInput name="a" displayDigits="5" displaySmallAsZero="false"/>
expect: { shows: "[]" }
steps:
    - { do: typeMath, name: a, value: "0.00000000000000047295382519x", expect: { shows: '[4.7295 10^{-16} x]' } }
expectedFailures:
    cells:
        ref: "#3630"
        reason: "the box isn't rounded"
        fails:
            - "after step 1 (typeMath): shows"
```

### mathInput.box: the box keeps what was typed, its numbers rounded, and shows a value that changes from elsewhere

**Statement.** The box shows what the reader types, as typed, while they type. After an entry, it
keeps what was typed, in the reader's notation, except that a number the input's display settings
round is shown rounded (`345.15389319x` with `displayDigits="5"` is shown `345.15 x`;
`0.0000000007` stays as typed). When the value changes from elsewhere (a drag, another input, a
constraint that adjusts what was entered), the box shows the new value, rounded by the input's
display settings (mathInput.display). `rawRendererValue` is the LaTeX the box holds, as typed;
`text` and `latex` are the value as text and as LaTeX, rounded by the input's display settings.

```yaml case
name: when the value changes from elsewhere, the box shows it
doenetML: |
    <graph><point x="1" y="2" name="A"><constrainToGrid/></point></graph>
    <mathInput name="mi" bindValueTo="$A.x"/>
expect: { shows: "[graph] [1]" }
steps:
    - do: typeMath
      name: mi
      value: "-7.4"
      expect: { shows: "[graph] [-7]" }
    - do: drag
      name: A
      to: [3.9, -8.4]
      expect: { shows: "[graph] [4]" }
```

```yaml case
name: after an entry the box keeps what was typed, with a number its settings round shown rounded
doenetML: |
    <mathInput name="a" displayDigits="5"/>
    <mathInput name="b"/>
    <p name="p">$a|$b</p>
    <mathInput name="c" displaySmallAsZero/>
expect: { shows: "[] [] ＿|＿ []" }
steps:
    - do: typeMath
      name: a
      value: 345.15389319x
      expect: { shows: "[345.15 x] [] 345.15 x|＿ []" }
    - do: typeMath
      name: b
      value: "0.0000000007"
      expect: { shows: "[345.15 x] [0.0000000007] 345.15 x|7 10^{-10} []" }
    - do: typeMath
      name: a
      value: 345.14x
      expect: { shows: "[345.14x] [0.0000000007] 345.14 x|7 10^{-10} []" }
    - do: typeMath
      name: c
      value: "0.0000000000000004x"
      expect:
          showsOf:
              - { name: c, shows: "[0 x]" }
expectedFailures:
    cells:
        ref: "#3630"
        reason: "the box shows the value in text notation, unrounded, and a small number not as 0"
        fails:
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
            - "after step 4 (typeMath): c shows"
```

```yaml case
name: rawRendererValue is the LaTeX the box holds; text is the value, rounded
doenetML: <mathInput name="mi"/><mathInput name="mj" padZeros avoidScientificNotation/><p name="p">$mi.rawRendererValue|$mi|$mi.text|$mj.text</p>
expect: { shows: "[] [] |＿|＿|＿" }
steps:
    - do: editMath
      name: mi
      value: "a^{bc+}"
      expect:
          showsOf:
              - { name: p, shows: "a^{bc+}|＿|＿|＿" }
    - do: typeMath
      name: mi
      value: "a@"
      expect:
          showsOf:
              - { name: p, shows: "a@|＿|＿|＿" }
    - do: typeMath
      name: mj
      value: "0.0000000007"
      expect:
          showsOf:
              - { name: p, shows: "a@|＿|＿|0.0000000007000000000" }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "a math input has no props rawRendererValue and text"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$mi.rawRendererValue"'
            - 'unexpected error cells-unknown-prop at "$mi.text"'
            - 'unexpected error cells-unknown-prop at "$mj.text"'
            - "after step 1 (editMath): p shows"
            - "after step 2 (typeMath): p shows"
            - "after step 3 (typeMath): p shows"
```

```yaml case
name: latex and text are the value, rounded by the input's settings
doenetML: <mathInput name="mi" displayDigits="3" prefill="2.4295639461593x"/><p name="p">$mi.latex|$mi.text</p>
expect:
    showsOf:
        - { name: p, shows: "2.43 x|2.43 x" }
steps:
    - do: typeMath
      name: mi
      value: '\frac{1}{3}+1.23456y'
      expect:
          showsOf:
              - { name: p, shows: '\frac{1}{3} + 1.23 y|1/3 + 1.23 y' }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "a math input has no props latex and text"
        fails:
            - "after the load: p shows"
            - 'unexpected error cells-unknown-prop at "$mi.latex"'
            - 'unexpected error cells-unknown-prop at "$mi.text"'
            - "after step 1 (typeMath): p shows"
```

```yaml case
name: a value written from elsewhere is shown rounded by the input's settings
doenetML: |
    <mathInput name="a" displayDigits="5" prefill="3"/>
    <graph><point name="P">($a, 1)</point></graph>
expect: { shows: "[3] [graph]" }
steps:
    - do: drag
      name: P
      to: [7.936497798143, 1]
      expect:
          shows: "[7.9365] [graph]"
          references:
              - { ref: $a, value: 7.936497798143 }
expectedFailures:
    cells:
        ref: "#3630"
        reason: "the box isn't rounded by the input's display settings"
        fails:
            - "after step 1 (drag): shows"
```

```yaml case
name: the box is not rounded while the reader types; the immediate value is shown rounded
principle: mathInput.display
doenetML: <mathInput name="a" displayDigits="5" prefill="2x"/><p name="p">$a|$a.immediateValue|<math extend="$a.immediateValue" displayDigits="16"/></p>
expect: { showsOf: [{ name: p, shows: "2 x|2 x|2 x" }] }
steps:
    - { do: editMath, name: a, value: "345.15389319x", expect: { showsOf: [{ name: a, shows: "[345.15389319x]" }, { name: p, shows: "2 x|345.15 x|345.15389319 x" }] } }
    - { do: typeMath, name: a, value: "345.15389319x", expect: { showsOf: [{ name: a, shows: "[345.15x]" }, { name: p, shows: "345.15 x|345.15 x|345.15389319 x" }] } }
expectedFailures:
    cells:
        ref: "#3603, #3630, #3627"
        reason: "the immediate value isn't rounded, the box doesn't hold an edit, and it isn't rounded after an entry"
        fails:
            - "after step 1 (editMath): a shows"
            - "after step 1 (editMath): p shows"
            - "after step 2 (typeMath): a shows"
            - "after step 2 (typeMath): p shows"
```

```yaml case
name: padZeros and avoidScientificNotation reach the value and the immediate value, not the box, and a small number's text is in scientific notation
principle: mathInput.display
doenetML: <mathInput name="mi"/><mathInput name="mj" padZeros avoidScientificNotation/><p name="p">$mj|$mj.value|$mj.immediateValue|$mi.text</p>
expect: { showsOf: [{ name: p, shows: "＿|＿|＿|＿" }] }
steps:
    - { do: typeMath, name: mj, value: "0.0000000007", expect: { showsOf: [{ name: mj, shows: "[0.0000000007]" }, { name: p, shows: "0.0000000007000000000|0.0000000007000000000|0.0000000007000000000|＿" }] } }
    - { do: typeMath, name: mi, value: "0.0000000007", expect: { showsOf: [{ name: mi, shows: "[0.0000000007]" }, { name: p, shows: "0.0000000007000000000|0.0000000007000000000|0.0000000007000000000|7 * 10^(-10)" }] } }
expectedFailures:
    cells:
        ref: "#3603, #3630, #2996"
        reason: "value and immediateValue drop the settings, the box shows scientific notation, and the input has no text property"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unknown-prop at "$mi.text"'
            - "after step 1 (typeMath): mj shows"
            - "after step 1 (typeMath): p shows"
            - 'after step 1 (typeMath): unexpected error cells-unknown-prop at "$mi.text"'
            - "after step 2 (typeMath): mi shows"
            - "after step 2 (typeMath): p shows"
            - 'after step 2 (typeMath): unexpected error cells-unknown-prop at "$mi.text"'
            - "after a save and reload: <p>"
```

### mathInput.hide-nan: a value that is `NaN` shows an empty box, unless `hideNaN="false"`

**Statement.** A value that is `NaN`, from a number the input is bound to, shows an empty box,
unless `hideNaN="false"`, which shows `NaN`.

```yaml case
name: NaN shows an empty box unless hideNaN is false
doenetML: <number name="n">0/0</number><mathInput name="mi1">$n</mathInput><mathInput name="mi2" hideNaN="false">$n</mathInput>
expect: { shows: "NaN [] [NaN]" }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "hideNaN is an unsupported attribute on <mathInput>"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<mathInput name=\"mi2\" hideNaN'
```

## Prefill

### mathInput.prefill: an input bound to nothing starts from its `prefill`

**Statement.** An input bound to nothing starts from its `prefill`, a math: written as text, it is
read with the input's `format`, `splitSymbols`, `functionSymbols` and `parseScientificNotation`;
written as a reference (`prefill="$m"`), it is the value of that math, as that math reads it.
`format` is `text`, the default, or `latex`. `prefillLatex` gives the start as LaTeX instead, written as text or as a reference to a math or
an `<m>`, read
as an entry is (mathInput.entry, mathInput.remove-strings), and the box shows it as written, even
where it can't be read, which is then a blank. With `removeStrings`, a `prefill` with a removed
string in the LaTeX the box shows is read that way too (mathInput.remove-strings). A blank in a
prefill, `prefill=" / "`, is a starting entry with blanks to fill, with no diagnostic
(math.display-blanks). The input follows its prefill until the reader enters a value, and a bound
input's prefill isn't used (INTERACTION-1.1). `$mi.prefill` is the prefill, and a change to it
changes the prefill (PROPERTIES-1.2), which the input follows the same way.

```yaml case
name: prefill is read with the input's settings, as text unless format is latex
doenetML: |
    <math name="u" format="latex">A \cup B</math>
    <mathInput name="u1" prefill="$u"/>
    <mathInput name="u3" prefill="A union B"/>
    <mathInput name="u4" prefill="A \cup B" format="latex"/>
    <mathInput name="u5" prefillLatex="A \cup B"/>
expect:
    references:
        - { ref: $u1, value: A union B }
        - { ref: $u3, value: A union B }
        - { ref: $u4, value: A union B }
        - { ref: $u5, value: A union B }
expectedFailures:
    cells:
        ref: "#3602"
        reason: "a prefill naming a computed math is unsupported; format and prefillLatex are unsupported (#2996)"
        fails:
            - "after the load: $u1 is"
            - "after the load: $u4 is"
            - "after the load: $u5 is"
            - 'unexpected error cells-unsupported at "<mathInput name=\"u1\" prefill=\"$u\"/>"'
            - 'unexpected error cells-bad-math at "<mathInput name=\"u4\"'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"u5\" prefillLatex'
```

```yaml case
name: a prefill reference keeps its math's reading; text is read with the input's
doenetML: |
    <math name="h" functionSymbols="h">h(x)</math>
    <mathInput name="a" prefill="$h"/>
    <mathInput name="b" prefill="h(x)"/>
    <mathInput name="c" prefill="h(x)" functionSymbols="h"/>
    <mathInput name="d" prefill="xy" splitSymbols="false"/>
    <p name="p">$a|$b|$c|$d</p>
expect:
    showsOf:
        - { name: p, shows: 'h(x)|h x|h(x)|\operatorname{xy}' }
steps:
    - do: typeMath
      name: a
      value: h(y)
      expect:
          showsOf:
              - { name: p, shows: 'h y|h x|h(x)|\operatorname{xy}' }
expectedFailures:
    cells:
        ref: "#3602"
        reason: "a prefill naming a computed math is unsupported, so `a` is an error that takes no entry; functionSymbols is unsupported (#2996); a text prefill is split whatever splitSymbols says (#3598)"
        fails:
            - "after the load: p shows"
            - 'unexpected error cells-unsupported at "<mathInput name=\"a\" prefill=\"$h\"/>"'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"c\" prefill=\"h(x)\" functionSymbols'
            - "after step 1 (typeMath): Error: the cells bridge has no renderer action _error.updateRawValue"
```

```yaml case
name: a blank in a prefill is a starting entry, with no diagnostic
doenetML: <mathInput name="mi" prefill=" / "/><p name="p">$mi</p>
expect:
    showsOf:
        - { name: p, shows: '\frac{＿}{＿}' }
expectedFailures:
    cells:
        ref: "#3557"
        reason: "a blank in a prefill is a warning"
        fails:
            - 'after the load: unexpected warning cells-bad-math at "<mathInput name=\"mi\" prefill=\" / \"/>"'
```

```yaml case
name: prefillLatex is shown as written and read as an entry
doenetML: <mathInput name="mi" prefillLatex="x^{^{2}}"/><mathInput name="bad" prefillLatex="\bad{hello} (a)(b)"/><p name="p">$mi|$bad</p>
expect:
    shows: '[x^{^{2}}] [\bad{hello} (a)(b)] x^{2}|＿'
    references:
        - { ref: $mi, value: x^2 }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "prefillLatex is an unsupported attribute on <mathInput>"
        fails:
            - "after the load: shows"
            - "after the load: $mi is"
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"mi\" prefillLatex'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"bad\" prefillLatex'
```

```yaml case
name: prefillLatex may be a reference to a math or an <m>
doenetML: <math name="u" format="latex" hide>A \cup B</math><m name="um" hide>A \cup B</m><mathInput name="a" prefillLatex="$u"/><mathInput name="b" prefillLatex="$um"/><p name="p">$a|$b</p>
expect: { shows: '[A \cup B] [A \cup B] A \cup B|A \cup B' }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "prefillLatex is an unsupported attribute on <mathInput>"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"a\" prefillLatex'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"b\" prefillLatex'
```

```yaml case
name: a change to $mi.prefill changes the value until the reader enters one
principle: INTERACTION-1.1
doenetML: |
    <mathInput name="mi" prefill="(1,2)"/>
    <mathInput name="mipf" bindValueTo="$mi.prefill"/>
expect: { shows: "[(1, 2)] [(1, 2)]" }
steps:
    - do: typeMath
      name: mipf
      value: (1,5)
      expect: { shows: "[(1, 5)] [(1, 5)]" }
    - do: typeMath
      name: mi
      value: (1,9)
      expect: { shows: "[(1, 9)] [(1, 5)]" }
    - do: typeMath
      name: mipf
      value: (1,7)
      expect: { shows: "[(1, 9)] [(1, 7)]" }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "a math input has no prop prefill"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$mi.prefill"'
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (typeMath): shows"
```

```yaml case
name: prefillLatex is read with the input's splitSymbols and functionSymbols, and a reference as its math reads it
principle: mathInput.reading-settings
doenetML: |
    <setup><math name="n" splitSymbols="false">xy</math><math name="t">A union B</math></setup>
    <mathInput name="a" prefillLatex="xy"/><mathInput name="b" prefillLatex="xy" splitSymbols="false"/><mathInput name="c" prefillLatex="h(x)"/><mathInput name="d" prefillLatex="h(x)" functionSymbols="h"/><mathInput name="e" prefill="$n"/><mathInput name="f" prefill="$t" format="latex"/>
    <p name="p">$a|$b|$c|$d|$e|$f</p>
expect: { showsOf: [{ name: c, shows: "[h(x)]" }, { name: p, shows: 'x y|\operatorname{xy}|h x|h(x)|\operatorname{xy}|A \cup B' }] }
expectedFailures:
    cells:
        ref: "#2996, #3602"
        reason: "prefillLatex and functionSymbols are unsupported attributes, and a prefill can't name a computed math"
        fails:
            - "after the load: c shows"
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<mathInput name=\"a\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<mathInput name=\"b\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<mathInput name=\"c\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<mathInput name=\"d\"'
            - 'after the load: unexpected error cells-unsupported at "<mathInput name=\"e\" prefill=\"$n\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<mathInput name=\"f\"'
```

```yaml case
name: doubled subscripts in a prefillLatex are one, and the box keeps them
doenetML: <mathInput name="mj" prefillLatex="y_{_{3}}"/><p name="p">$mj</p>
expect: { showsOf: [{ name: mj, shows: "[y_{_{3}}]" }, { name: p, shows: "y_{3}" }] }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "prefillLatex is an unsupported attribute"
        fails:
            - "after the load: mj shows"
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<mathInput name=\"mj\"'
```

```yaml case
name: a prefillLatex that is an <m> that can't be read is a blank, and the box shows its LaTeX
doenetML: <setup><m name="h">\frac{a}{b} \hat{f}(x)</m></setup><mathInput name="mi" prefillLatex="$h"/><p name="p">$mi</p>
expect: { showsOf: [{ name: mi, shows: '[\frac{a}{b} \hat{f}(x)]' }, { name: p, shows: ＿ }] }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "prefillLatex is an unsupported attribute"
        fails:
            - "after the load: mi shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<mathInput name=\"mi\"'
```

## Bound to a value

### mathInput.bound-number: bound to a number, an entry is the number it evaluates to

**Statement.** An input bound to a `<number>` writes the number its entry evaluates to: `2/3` is
0.666…, and `\pi` is 3.14159…. An entry that isn't a number is refused (INTERACTION-1.1), and so is
a blank. Bound to an `<integer>`, the number is rounded to an integer (INTERACTION-1.1). A
`<number>` written as the input's content, `<mathInput><number>1</number></mathInput>`, is a number
written in place that the input is bound to.

```yaml case
name: bound to a number, an entry is evaluated
doenetML: <number name="n">5</number><mathInput name="mi">$n</mathInput><p name="p">$n</p>
expect: { shows: "5 [5] 5" }
steps:
    - do: typeMath
      name: mi
      value: 2/3
      expect:
          showsOf:
              - { name: p, shows: "0.667" }
          references:
              - { ref: $n, value: 0.6666666666666666 }
    - do: typeMath
      name: mi
      value: '\pi'
      expect:
          showsOf:
              - { name: p, shows: "3.14" }
          references:
              - { ref: $n, value: 3.141592653589793 }
expectedFailures:
    cells:
        ref: "#3600"
        reason: "an entry that is a formula, or \\pi, is refused"
        fails:
            - "after step 1 (typeMath): p shows"
            - "after step 1 (typeMath): $n is"
            - "after step 2 (typeMath): p shows"
            - "after step 2 (typeMath): $n is"
```

```yaml case
name: a number written as the content is what the input is bound to
doenetML: <mathInput name="mi"><number>1</number></mathInput><p name="p">$mi</p>
expect: { shows: "[1] 1" }
steps:
    - do: typeMath
      name: mi
      value: 2/3
      expect:
          references:
              - { ref: $mi, value: 0.6666666666666666 }
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[5] 5" }
    - do: reload
      expect: { shows: "[5] 5" }
expectedFailures:
    cells:
        ref: "#3600"
        reason: "an entry that is a formula is refused"
        fails:
            - "after step 1 (typeMath): $mi is"
```

```yaml case
name: a clamped integer written as the content takes an entry rounded and clamped, and refuses one that isn't a number
principle: [INTERACTION-1.1, INTERACTION-2.3]
doenetML: <mathInput name="mi"><clampNumber lowerValue="1" upperValue="Infinity"><integer/></clampNumber></mathInput><p name="p">$mi</p>
expect: { showsOf: [{ name: mi, shows: "[]" }] }
steps:
    - { do: typeMath, name: mi, value: '\pi', expect: { showsOf: [{ name: mi, shows: "[3]" }, { name: p, shows: "3" }] } }
    - { do: typeMath, name: mi, value: "-4", expect: { showsOf: [{ name: mi, shows: "[1]" }, { name: p, shows: "1" }] } }
    - { do: typeMath, name: mi, value: "x", expect: { showsOf: [{ name: mi, shows: "[1]" }, { name: p, shows: "1" }] } }
expectedFailures:
    js:
        ref: "#3202"
        reason: "the entry isn't refused: the integer is NaN"
        fails:
            - "after step 3 (typeMath): mi shows"
            - "after step 3 (typeMath): p shows"
    cells:
        ref: "#3600"
        reason: "an entry that is a formula, or pi, is refused"
        fails:
            - "after step 1 (typeMath): mi shows"
            - "after step 1 (typeMath): p shows"
```

```yaml case
name: an empty number written as the content takes an entry evaluated, and refuses one that isn't a number
principle: [INTERACTION-1.1, mathInput.hide-nan, number.value-on-nan]
doenetML: <mathInput name="a"><number/></mathInput><mathInput name="b" hideNaN="false"><number/></mathInput><mathInput name="c"><number valueOnNaN="0"/></mathInput><p name="p">$a</p>
expect: { showsOf: [{ name: a, shows: "[]" }, { name: b, shows: "[NaN]" }, { name: c, shows: "[0]" }] }
steps:
    - { do: typeMath, name: a, value: "2/4", expect: { showsOf: [{ name: a, shows: "[0.5]" }, { name: p, shows: "0.5" }] } }
    - { do: typeMath, name: b, value: "2/4", expect: { showsOf: [{ name: b, shows: "[0.5]" }] } }
    - { do: typeMath, name: c, value: "2/4", expect: { showsOf: [{ name: c, shows: "[0.5]" }] } }
    - { do: typeMath, name: a, value: "x", expect: { showsOf: [{ name: a, shows: "[0.5]" }, { name: p, shows: "0.5" }] } }
    - { do: typeMath, name: b, value: "x", expect: { showsOf: [{ name: b, shows: "[0.5]" }] } }
    - { do: typeMath, name: c, value: "x", expect: { showsOf: [{ name: c, shows: "[0.5]" }] } }
expectedFailures:
    js:
        ref: "#3202"
        reason: "the entry isn't refused: the number is NaN"
        fails:
            - "after step 4 (typeMath): a shows"
            - "after step 4 (typeMath): p shows"
            - "after step 5 (typeMath): b shows"
            - "after step 6 (typeMath): c shows"
    cells:
        ref: "#3600, #2996, #2987"
        reason: "an entry that is a formula is refused, and hideNaN and valueOnNaN are unsupported attributes"
        fails:
            - "after the load: b shows"
            - "after the load: c shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<mathInput name=\"b\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<number valueOnNaN=\"0\"/>"'
            - "after step 1 (typeMath): a shows"
            - "after step 1 (typeMath): p shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<mathInput name=\"b\"'
            - 'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<number valueOnNaN=\"0\"/>"'
            - "after step 2 (typeMath): b shows"
            - 'after step 2 (typeMath): unexpected error cells-unsupported-attribute at "<mathInput name=\"b\"'
            - 'after step 2 (typeMath): unexpected error cells-unsupported-attribute at "<number valueOnNaN=\"0\"/>"'
            - "after step 3 (typeMath): c shows"
            - 'after step 3 (typeMath): unexpected error cells-unsupported-attribute at "<mathInput name=\"b\"'
            - 'after step 3 (typeMath): unexpected error cells-unsupported-attribute at "<number valueOnNaN=\"0\"/>"'
            - "after step 4 (typeMath): a shows"
            - "after step 4 (typeMath): p shows"
            - 'after step 4 (typeMath): unexpected error cells-unsupported-attribute at "<mathInput name=\"b\"'
            - 'after step 4 (typeMath): unexpected error cells-unsupported-attribute at "<number valueOnNaN=\"0\"/>"'
            - "after step 5 (typeMath): b shows"
            - 'after step 5 (typeMath): unexpected error cells-unsupported-attribute at "<mathInput name=\"b\"'
            - 'after step 5 (typeMath): unexpected error cells-unsupported-attribute at "<number valueOnNaN=\"0\"/>"'
            - "after step 6 (typeMath): c shows"
            - 'after step 6 (typeMath): unexpected error cells-unsupported-attribute at "<mathInput name=\"b\"'
            - 'after step 6 (typeMath): unexpected error cells-unsupported-attribute at "<number valueOnNaN=\"0\"/>"'
```

### mathInput.child-formula: content mixing text and references is a formula the input is bound to

**Statement.** The content of a math input other than its label and descriptions is read as a
math's content is, and the input is bound to it: content that mixes text with a reference,
`<mathInput>2$m+1</mathInput>`, is a formula, and an entry is written back through it
(INTERACTION-1.3); content of text alone, `<mathInput>y</mathInput>`, is a math written in place,
which takes an entry, and a reload keeps it.

```yaml case
name: an entry is written back through a formula
doenetML: <math name="m">x</math><mathInput name="mi">2$m+1</mathInput>
expect: { shows: "x [2 x + 1]" }
steps:
    - do: typeMath
      name: mi
      value: 2y+1
      expect: { shows: "y [2 y + 1]" }
expectedFailures:
    cells:
        ref: "#3601"
        reason: "the input shows an empty box, and an entry does nothing"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
```

```yaml case
name: content of text alone takes an entry, and a reload keeps it
doenetML: <mathInput name="mk">y</mathInput>
expect: { shows: "[y]" }
steps:
    - do: typeMath
      name: mk
      value: 3z
      expect: { shows: "[3 z]" }
    - do: reload
      expect: { shows: "[3 z]" }
```

```yaml case
name: a label and a description aren't part of the content
doenetML: <mathInput name="mi"><label>Enter</label>y</mathInput><mathInput name="mj"><shortDescription>Enter</shortDescription>z</mathInput><p name="p">$mi|$mj</p>
expect:
    showsOf:
        - { name: p, shows: "y|z" }
steps:
    - do: typeMath
      name: mi
      value: 3q
      expect:
          showsOf:
              - { name: p, shows: "3 q|z" }
```

```yaml case
name: content of text alone comes before bindValueTo
doenetML: <math name="m">x</math><mathInput name="mi" bindValueTo="$m">y</mathInput>
expect: { shows: "x [y]" }
steps:
    - do: typeMath
      name: mi
      value: 2z
      expect: { shows: "x [2 z]" }
expectedFailures:
    cells:
        ref: "#3607"
        reason: "bindValueTo is used: the input shows x, and an entry writes m"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
```

## `<mathInput list>`

### mathInput.list: `<mathInput list>` takes a list of maths, separated by commas

**Statement.** `<mathInput list>` takes a list: what is typed is split at commas outside brackets,
each item read as an entry is, and the value is a list of maths (LISTS-1.7): `$mi[2]` is its second
item, `$mi.numItems` counts them, `$mi.list` is the list itself, and an empty input is a list of
no items. A leading or trailing
ellipsis, `...` (spaces between the dots allowed) or `\ldots`, with or without a comma beside it, is an item `…`. `list` is written
literally: written with a reference, it is an error at the attribute (TYPES-2.5). Bound to a list, it sets the list as a whole (INTERACTION-1.7). A plain input bound to
a list is bound to a blank, with a warning at the reference that suggests `list` (LISTS-1.7).

```yaml case
name: a list input splits an entry at commas outside brackets
doenetML: <mathInput name="mi" list/><p name="p">$mi.numItems; $mi[1] | $mi[2]</p>
expect: { shows: "[] 0; ＿ | ＿" }
steps:
    - do: typeMath
      name: mi
      value: (1,2),x+1
      expect: { shows: "[(1, 2), x + 1] 2; (1, 2) | x + 1" }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "a math input has no prop numItems"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$mi.numItems"'
            - "after step 1 (typeMath): shows"
```

```yaml case
name: list of a list input is its list
doenetML: <mathInput name="mi" list prefill="1,2"/><p name="p">$mi.list|$mi</p>
expect: { shows: "[1, 2] 1, 2|1, 2" }
steps:
    - do: typeMath
      name: mi
      value: x,y,z
      expect: { shows: "[x, y, z] x, y, z|x, y, z" }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "a math input has no prop list"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$mi.list"'
            - "after step 1 (typeMath): shows"
```

```yaml case
name: an ellipsis at either end is an item
doenetML: <mathInput name="mi" list/>
expect: { shows: "[]" }
steps:
    - do: typeMath
      name: mi
      value: "...x,y,z..."
      expect:
          references:
              - { ref: "$mi[1]", value: "..." }
              - { ref: "$mi[2]", value: x }
              - { ref: "$mi[5]", value: "..." }
    - do: typeMath
      name: mi
      value: '\ldots,a,b'
      expect:
          references:
              - { ref: "$mi[1]", value: "..." }
              - { ref: "$mi[2]", value: a }
    - do: typeMath
      name: mi
      value: "a,b,..."
      expect:
          references:
              - { ref: "$mi[3]", value: "..." }
expectedFailures:
    cells:
        ref: "#3474"
        reason: "a reference check of an item of a list input reads no value"
        fails:
            - "after step 1 (typeMath): $mi[1] is"
            - "after step 1 (typeMath): $mi[2] is"
            - "after step 1 (typeMath): $mi[5] is"
            - "after step 2 (typeMath): $mi[1] is"
            - "after step 2 (typeMath): $mi[2] is"
            - "after step 3 (typeMath): $mi[3] is"
```

```yaml case
name: an ellipsis written as \ldots or as spaced dots is an item
doenetML: <mathInput name="mi" list/><p name="p">$mi.numItems</p>
expect: { shows: "[] 0" }
steps:
    - do: typeMath
      name: mi
      value: '\ldots,a,b\ldots'
      expect:
          showsOf:
              - { name: p, shows: "4" }
    - do: typeMath
      name: mi
      value: '\ .\ .\ .x,y\ .\ .\ .'
      expect:
          showsOf:
              - { name: p, shows: "4" }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "a math input has no prop numItems"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unknown-prop at "$mi.numItems"'
            - "after step 1 (typeMath): p shows"
            - "after step 2 (typeMath): p shows"
```

```yaml case
principle: TYPES-2.5
name: list written with a reference is an error at the attribute
doenetML: <booleanInput name="b"/><mathInput name="mi" list="$b"/>
expect:
    diagnostics:
        - { level: error, marks: list="$b", code: doenet-e0090 }
expectedFailures:
    cells:
        ref: "#3625"
        reason: "no error: the input is made a plain one"
        fails:
            - 'after the load: no error at "list=\"$b\""'
```

```yaml case
principle: LISTS-1.7
name: a plain input bound to a list is bound to a blank, with a warning that suggests list
doenetML: <list name="l" type="math">1 2</list><mathInput name="mi">$l</mathInput><p>$mi</p>
expect:
    shows: "1, 2 [] ＿"
    diagnostics:
        - { level: warning, marks: $l, code: doenet-w0203 }
expectedFailures:
    cells:
        ref: "#3610"
        reason: "an arity error at the input"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$l"'
            - 'after the load: unexpected error cells-arity-mismatch at "<mathInput name=\"mi\">$l</mathInput>"'
```

## Properties

### mathInput.changed: `valueChanged` and `immediateValueChanged` say whether the reader changed it

**Statement.** As for every input typed into (INTERACTION-1.8), `valueChanged` is `true` once the
reader has entered a value in the input, `immediateValueChanged` once they have typed in it; both
start `false`, and a prefill isn't a change, nor is an entry the same as the value, which for a math
input is the same expression as written: an input holding `x+1` entered `x+1` again isn't changed,
while `1+x` is a change, and the value becomes `1+x` (INTERACTION-1.8). Only the input the reader
entered a value in is changed (INTERACTION-1.8): an input whose value changes because what it is
bound to changed isn't, nor is the input an entry is written back to through a binding, nor an
input an `<updateValue>` sets. A reload
keeps them. An untouched prefill is the value an answer grades (ANSWERS-1.2).

```yaml case
name: valueChanged and immediateValueChanged follow the reader
doenetML: |
    <mathInput name="mi1" prefill="x"/>
    <mathInput name="mi3" bindValueTo="$mi1"/>
    <p name="p">$mi1.valueChanged $mi3.valueChanged $mi3.immediateValueChanged</p>
expect: { shows: "[x] [x] false false false" }
steps:
    - do: typeMath
      name: mi1
      value: y
      expect: { shows: "[y] [y] true false false" }
    - do: reload
      expect: { shows: "[y] [y] true false false" }
    - do: typeMath
      name: mi3
      value: a
      expect: { shows: "[a] [a] true true true" }
expectedFailures:
    cells:
        ref: "#3599"
        reason: "valueChanged and immediateValueChanged are 0, and never change"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (reload): shows"
            - "after step 3 (typeMath): shows"
```

```yaml case
name: typing changes immediateValueChanged alone; an input written back to, or set by an updateValue, isn't changed
doenetML: |
    <mathInput name="a" prefill="x"/><mathInput name="b" bindValueTo="$a"/>
    <updateValue name="u" target="$a" newValue="q"/>
    <p name="p">$a.valueChanged $a.immediateValueChanged $b.valueChanged $b.immediateValueChanged</p>
expect: { shows: "[x] [x] false false false false" }
steps:
    - do: editMath
      name: b
      value: y
      expect: { shows: "[x] [y] false false false true" }
    - do: typeMath
      name: b
      value: z
      expect: { shows: "[z] [z] false false true true" }
    - do: click
      name: u
      expect: { shows: "[q] [q] false false true true" }
expectedFailures:
    js:
        ref: "#3631"
        reason: "the input an entry is written back to, and the one an <updateValue> sets, become valueChanged and immediateValueChanged"
        fails:
            - "after step 2 (typeMath): shows"
            - "after step 3 (click): shows"
    cells:
        ref: "#3599"
        reason: "valueChanged and immediateValueChanged are 0, and never change"
        fails:
            - "after the load: shows"
            - "after step 1 (editMath): shows"
            - "after step 2 (typeMath): shows"
            - "after step 3 (click): shows"
```

```yaml case
name: an entry is a change unless it is the same expression as written
principle: INTERACTION-1.8
doenetML: <mathInput name="mi" prefill="x+1"/><p name="p">$mi.valueChanged $mi</p>
expect: { shows: "[x + 1] false x + 1" }
steps:
    - do: typeMath
      name: mi
      value: x+1
      expect: { shows: "[x+1] false x + 1" }
    - do: typeMath
      name: mi
      value: 1+x
      expect: { shows: "[1+x] true 1 + x" }
expectedFailures:
    cells:
        ref: "#3599"
        reason: "valueChanged is 0, and never changes; the box shows the value in text notation (#3630)"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
            - "after step 2 (typeMath): shows"
```

```yaml case
name: a prefill earns credit as entered, and entering it again isn't a change
doenetML: |
    <answer name="ans"><mathInput name="mi" prefillLatex="\$10" removeStrings="$"/><award>10</award></answer>
    <p name="p">$mi.valueChanged $mi</p>
expect:
    showsOf:
        - { name: p, shows: "false 10" }
steps:
    - do: submit
      name: ans
      expect:
          references:
              - { ref: $ans.creditAchieved, value: 1 }
    - do: typeMath
      name: mi
      value: '\$10'
      expect:
          showsOf:
              - { name: p, shows: "false 10" }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "prefillLatex and removeStrings are unsupported attributes on <mathInput>; valueChanged is 0 (#3599)"
        fails:
            - "after the load: p shows"
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"mi\" prefillLatex'
            - "after step 1 (submit): $ans.creditAchieved is"
            - "after step 2 (typeMath): p shows"
```

```yaml case
name: a prefill entered again with a LaTeX space before it is no change
doenetML: <mathInput name="mi" prefillLatex="\$10" removeStrings="$"/><p name="p">$mi.valueChanged $mi</p>
expect: { showsOf: [{ name: p, shows: "false 10" }] }
steps:
    - { do: typeMath, name: mi, value: '\ \$10', expect: { showsOf: [{ name: p, shows: "false 10" }] } }
    - { do: typeMath, name: mi, value: '\$11', expect: { showsOf: [{ name: p, shows: "true 11" }] } }
expectedFailures:
    cells:
        ref: "#2996, #3599"
        reason: "prefillLatex and removeStrings are unsupported attributes, and valueChanged is 0 or 1"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<mathInput name=\"mi\"'
            - "after step 1 (typeMath): p shows"
            - 'after step 1 (typeMath): unexpected error cells-unsupported-attribute at "<mathInput name=\"mi\"'
            - "after step 2 (typeMath): p shows"
            - 'after step 2 (typeMath): unexpected error cells-unsupported-attribute at "<mathInput name=\"mi\"'
```

```yaml case
name: an entry in an input bound to another's immediate value changes that input alone
principle: INTERACTION-1.8
doenetML: <mathInput name="a" prefill="x"/><mathInput name="b">$a.immediateValue</mathInput><p name="p">$b.valueChanged $b.immediateValueChanged|$a.valueChanged $a.immediateValueChanged</p>
expect: { showsOf: [{ name: p, shows: "false false|false false" }] }
steps:
    - { do: editMath, name: b, value: "c", expect: { showsOf: [{ name: p, shows: "false true|false false" }] } }
    - { do: typeMath, name: b, value: "c", expect: { showsOf: [{ name: p, shows: "true true|false false" }] } }
expectedFailures:
    js:
        ref: "#3631"
        reason: "the input an entry is written back to becomes changed"
        fails:
            - "after step 2 (typeMath): p shows"
    cells:
        ref: "#3599"
        reason: "valueChanged and immediateValueChanged are 0 or 1"
        fails:
            - "after the load: p shows"
            - "after step 1 (editMath): p shows"
            - "after step 2 (typeMath): p shows"
```

```yaml case
name: an edit in an input leaves one bound to its immediate value unchanged
principle: INTERACTION-1.8
doenetML: <mathInput name="a" prefill="x"/><mathInput name="b">$a.immediateValue</mathInput><p name="p">$b.valueChanged $b.immediateValueChanged|$a.valueChanged $a.immediateValueChanged</p>
expect: { showsOf: [{ name: p, shows: "false false|false false" }] }
steps:
    - { do: editMath, name: a, value: "z", expect: { showsOf: [{ name: p, shows: "false false|false true" }] } }
    - { do: typeMath, name: a, value: "z", expect: { showsOf: [{ name: p, shows: "false false|true true" }] } }
expectedFailures:
    cells:
        ref: "#3599"
        reason: "valueChanged and immediateValueChanged are 0 or 1"
        fails:
            - "after the load: p shows"
            - "after step 1 (editMath): p shows"
            - "after step 2 (typeMath): p shows"
```

### mathInput.function-names: the editor's function names, with a warning at an entry that isn't one

**Statement.** `additionalFunctionNames` adds words the editor formats as function names as they
are typed (`erf`), `removedFunctionNames` removes built-in ones (`min`), and `resetFunctionNames`
replaces the whole list, the other two then unused. A name is two or more letters: an entry that
isn't one is left out, with a warning at the attribute that quotes it; an attribute that isn't used
gives none. They change how the editor formats what is typed, not how an entry is read: `erf(x)`
is read the same with or without `erf` as a name. How the editor formats it isn't checked here: the
input sends the names to its editor, which a case doesn't read.

```yaml case
name: an entry that isn't a function name is a warning at its attribute
doenetML: <mathInput name="mi" additionalFunctionNames="erf e f1"/><mathInput resetFunctionNames="abc a x1" additionalFunctionNames="b"/><mathInput additionalFunctionNames="erf" removedFunctionNames="min"/>
expect:
    shows: "[] [] []"
    diagnostics:
        - {
              level: warning,
              marks: additionalFunctionNames="erf e f1",
              quotes: [e, f1],
          }
        - {
              level: warning,
              marks: resetFunctionNames="abc a x1",
              quotes: [a, x1],
          }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "the function-name attributes are unsupported on <mathInput>"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "additionalFunctionNames=\"erf e f1\""'
            - 'after the load: no warning at "resetFunctionNames=\"abc a x1\""'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"mi\" additionalFunctionNames'
            - 'unexpected error cells-unsupported-attribute at "<mathInput resetFunctionNames'
            - 'unexpected error cells-unsupported-attribute at "<mathInput additionalFunctionNames=\"erf\" removedFunctionNames'
```

```yaml case
name: function names don't change how an entry is read
doenetML: <mathInput name="a" additionalFunctionNames="erf"/><mathInput name="b"/><mathInput name="c" removedFunctionNames="sin"/><p name="p">$a|$b|$c</p>
expect: { shows: "[] [] [] ＿|＿|＿" }
steps:
    - do: typeMath
      name: a
      value: erf(x)
      expect:
          showsOf:
              - { name: p, shows: "e r f(x)|＿|＿" }
    - do: typeMath
      name: b
      value: erf(x)
      expect:
          showsOf:
              - { name: p, shows: "e r f(x)|e r f(x)|＿" }
    - do: typeMath
      name: c
      value: '\sin(x)'
      expect:
          showsOf:
              - { name: p, shows: 'e r f(x)|e r f(x)|\sin(x)' }
expectedFailures:
    cells:
        ref: "#2996"
        reason: "the function-name attributes are unsupported on <mathInput>"
        fails:
            - "after the load: shows"
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"a\" additionalFunctionNames'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"c\" removedFunctionNames'
```

## Presentation

### mathInput.min-width: `minWidth` is the least width of the box, a size

**Statement.** `minWidth` is the least width a math input's box is drawn at: the box is never
narrower, and grows wider as what is typed needs. As decided on #2995, `minWidth` is a size, read
as a text input's `width` is (`textInput.size`): a number of pixels, written `120px` or `120`, or
a length in `in`, `cm`, `mm`, `pt` or `em`; where none is written, it is 50px; and a value it can't
read, a negative one or one that isn't a size, is an error at the attribute, and the input is made
as if it weren't written (ATTRIBUTES-1.1, DIAGNOSTICS-2.8). How it is drawn is read through what
it `renders` ([README](README.md)), `minWidth` as the length it is drawn at (`120px`).
`$mi.minWidth` shows the size in its normal form (`120px`), and its value is that text
(PROPERTIES-2.1). An extend or a copy has its source's `minWidth`, and one written on it replaces
it (REFERENCES-1.5, COPIES-1.9).

```yaml case
name: the box is drawn at least as wide as minWidth, shown in pixels, and an extend or a copy has its source's
doenetML: |
    <mathInput name="mi" minWidth="120"/><mathInput name="w" minWidth="300"/>
    <mathInput name="x" extend="$mi"/><mathInput name="y" copy="$mi"/><mathInput name="z" extend="$mi" minWidth="30"/>
    <p name="p">$mi.minWidth $w.minWidth $z.minWidth</p>
expect:
    shows: "[] [] [] [] [] 120px 300px 30px"
    renders:
        mi: { minWidth: "120px" }
        w: { minWidth: "300px" }
        x: { minWidth: "120px" }
        y: { minWidth: "120px" }
        z: { minWidth: "30px" }
expectedFailures:
    js:
        ref: "#4005"
        reason: "minWidth is an integer, which shows as a number, not as a size"
        fails:
            - "after the load: shows"
    cells:
        ref: "#2996"
        reason: "minWidth is cells-unsupported-attribute, and not a property: no width is sent"
        fails:
            - "after the load: shows"
            - "after the load: renders mi: minWidth is not sent"
            - "after the load: renders w: minWidth is not sent"
            - "after the load: renders x: minWidth is not sent"
            - "after the load: renders y: minWidth is not sent"
            - "after the load: renders z: minWidth is not sent"
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"mi\" minWidth=\"120\"/>"'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"w\" minWidth=\"300\"/>"'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"z\" extend=\"$mi\" minWidth=\"30\"/>"'
            - 'unexpected error cells-unknown-prop at "$mi.minWidth"'
            - 'unexpected error cells-unknown-prop at "$w.minWidth"'
            - 'unexpected error cells-unknown-prop at "$z.minWidth"'
```

```yaml case
name: where no minWidth is written, it is 50px
doenetML: <mathInput name="m"/><p name="p">$m.minWidth</p>
expect:
    shows: "[] 50px"
    renders:
        m: { minWidth: "50px" }
expectedFailures:
    js:
        ref: "#4005"
        reason: "minWidth is an integer, which shows as 50, not as a size"
        fails:
            - "after the load: shows"
    cells:
        ref: "#2996"
        reason: "minWidth is not a property, and no width is sent"
        fails:
            - "after the load: shows"
            - "after the load: renders m: minWidth is not sent"
            - 'unexpected error cells-unknown-prop at "$m.minWidth"'
```

```yaml case
name: minWidth is read as a size, with a unit or a fraction of a pixel
doenetML: <mathInput name="a" minWidth="100px"/><mathInput name="b" minWidth="12.7"/><mathInput name="c" minWidth="2in"/>
expect:
    shows: "[] [] []"
    renders:
        a: { minWidth: "100px" }
        b: { minWidth: "12.7px" }
        c: { minWidth: "192px" }
expectedFailures:
    js:
        ref: "#4005"
        reason: "minWidth is an integer: 100px and 2in are silently the default, 50, and 12.7 is rounded to 13"
        fails:
            - "after the load: renders a: minWidth"
            - "after the load: renders b: minWidth"
            - "after the load: renders c: minWidth"
    cells:
        ref: "#2996"
        reason: "minWidth is cells-unsupported-attribute: no width is sent"
        fails:
            - "after the load: shows"
            - "after the load: renders a: minWidth is not sent"
            - "after the load: renders b: minWidth is not sent"
            - "after the load: renders c: minWidth is not sent"
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"a\"'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"b\"'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"c\"'
```

```yaml case
name: a minWidth that can't be read is an error at the attribute, and the box is drawn as if it weren't written
doenetML: <mathInput name="a" minWidth="abc"/><mathInput name="b" minWidth="-5"/>
expect:
    shows: "[] []"
    renders:
        a: { minWidth: "50px" }
        b: { minWidth: "50px" }
    diagnostics:
        - { level: error, marks: minWidth="abc" }
        - { level: error, marks: minWidth="-5" }
expectedFailures:
    js:
        ref: "#3072, #4005"
        reason: "minWidth is an integer: abc is silently the default (#3072), and -5 silently clamped to 0 (#4005)"
        fails:
            - "after the load: renders b: minWidth"
            - 'after the load: no error at "minWidth=\"abc\""'
            - 'after the load: no error at "minWidth=\"-5\""'
    cells:
        ref: "#2996"
        reason: "minWidth is cells-unsupported-attribute: no width is sent, and an error at the tag, not the attribute"
        fails:
            - "after the load: shows"
            - "after the load: renders a: minWidth is not sent"
            - "after the load: renders b: minWidth is not sent"
            - 'after the load: no error at "minWidth=\"abc\""'
            - 'after the load: no error at "minWidth=\"-5\""'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"a\"'
            - 'unexpected error cells-unsupported-attribute at "<mathInput name=\"b\"'
```

### mathInput.label-position: `labelPosition` places the label before or after the box, before it by default

**Statement.** `labelPosition` says which side of its box a math input's label is on: `start` (the
default), before it, or `end`, after it, read in any letter case (ATTRIBUTES-1.1). Before is to its
left in a left-to-right document, and to its right in a right-to-left one. A value from a reference
is followed as it changes (ATTRIBUTES-1.2). Another value is an error at `labelPosition`, which is
read as not written, and one that a value that can change gives is read as not written with an info
while it is (DIAGNOSTICS-2.8). `$mi.labelPosition` is the position used (PROPERTIES-2.1).

```yaml case
name: the label is before the box unless labelPosition places it, in any letter case
doenetML: |
    <mathInput name="mi"><label>Side <m>x</m></label></mathInput>
    <mathInput name="miS" labelPosition="start"><label>L</label></mathInput>
    <mathInput name="miE" labelPosition="End"><label>L</label></mathInput>
    <p name="p">$mi.labelPosition $miS.labelPosition $miE.labelPosition</p>
expect:
    showsOf:
        - { name: p, shows: "start start end" }
    renders:
        mi: { label: 'Side \(x\)', labelHasLatex: true, labelPosition: start }
        miS: { label: L, labelHasLatex: false, labelPosition: start }
        miE: { label: L, labelPosition: end }
```

```yaml case
principle: ATTRIBUTES-1.2
name: a labelPosition read from a text input follows it
doenetML: |
    <textInput name="ti" prefill="end"/>
    <mathInput name="mi" labelPosition="$ti"><label>L</label></mathInput>
expect:
    renders:
        mi: { label: L, labelPosition: end }
    diagnostics: []
steps:
    - do: typeText
      name: ti
      value: start
      expect:
          renders:
              mi: { labelPosition: start }
          diagnostics: []
    - do: typeText
      name: ti
      value: end
      expect:
          renders:
              mi: { labelPosition: end }
          diagnostics: []
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a labelPosition that isn't one is an error at it, and is read as not written
doenetML: <mathInput name="mi" labelPosition="middle"><label>L</label></mathInput>
expect:
    shows: "[] ⟦⟧"
    renders:
        mi: { label: L, labelPosition: start }
    diagnostics:
        - { level: error, marks: labelPosition="middle" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the whole tag, not an error at the attribute"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "labelPosition=\"middle\""'
            - 'after the load: unexpected info doenet-i0048 at "<mathInput name=\"mi\"'
    cells:
        ref: "#3075"
        reason: "a warning at the whole tag, not an error at the attribute"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "labelPosition=\"middle\""'
            - 'after the load: unexpected warning cells-invalid-attribute-value at "<mathInput name=\"mi\"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a labelPosition read from a text input that isn't one is read as not written, with an info while it isn't
doenetML: |
    <textInput name="ti" prefill="end"/>
    <mathInput name="mi" labelPosition="$ti"><label>L</label></mathInput>
expect:
    renders:
        mi: { label: L, labelPosition: end }
    diagnostics: []
steps:
    - do: typeText
      name: ti
      value: middle
      expect:
          renders:
              mi: { labelPosition: start }
          diagnostics: [ { level: info, marks: 'labelPosition="$ti"' } ]
    - do: typeText
      name: ti
      value: end
      expect:
          renders:
              mi: { labelPosition: end }
          diagnostics: []
expectedFailures:
    js:
        ref: "#4210"
        reason: "the info is at the whole tag, and stays once the value is a position"
        fails:
            - 'after step 1 (typeText): no info at "labelPosition=\"$ti\""'
            - 'after step 1 (typeText): unexpected info doenet-i0048 at "<mathInput name=\"mi\"'
            - 'after step 2 (typeText): unexpected info doenet-i0048 at "<mathInput name=\"mi\"'
    cells:
        ref: "#4210"
        reason: "no info"
        fails:
            - 'after step 1 (typeText): no info at "labelPosition=\"$ti\""'
```
