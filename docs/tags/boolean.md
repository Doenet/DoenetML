# `<boolean>`

What a `<boolean>` does: how its content becomes `true` or `false`, how it compares maths, texts,
booleans and lists, what its comparison settings do, what its properties are, and how it takes a
change. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`boolean.compare`, and under it the cases that check it, run on the JavaScript core and the cells
core. What every value shares is stated by the principles, and checked there, with booleans among
their cases; a statement here names the principle:

- a boolean is `true` or `false`, never blank; a comparison with a blank operand is `false`, each
  negated relation the negation of its relation, and a blank operand of `not`, `and` or `or` isn't
  true (VALUES-1.3); `isblank()` (VALUES-2.5);
- a number, a math, a text, a point or a vector is not a boolean, nor a boolean a number: where one
  is read as the other it is a type mix, an error, with a blank there, so the boolean is `false`; a
  word or a symbol written as its content that isn't `true` or `false` (`hello`, `x`, `ture`) is
  `false` too, with an error (VALUES-1.4); `true`, `false`, the operator words and the tests
  `isblank()`, `isnumber()` and `isinteger()` are keywords, in any case (VALUES-1.4, VALUES-1.6);
  `isnumber()` reads the expression as written (VALUES-2.9);
- a reference read in its content acts as its value written there (VALUES-1.1), and what is written
  inside it is part of its value (VALUES-1.5);
- membership and containment, and sets compared as sets, with a lone value never a set
  (ANSWERS-1.6): a list is the set of its entries (boolean.lists), an interval is the set of the
  reals in it (boolean.intervals), and `∈` with a text on the right asks whether it occurs in the
  text (boolean.compare-text);
- a text is compared without the spaces at its ends, its runs of spaces one space (VALUES-2.10); an empty
  text is the empty string, which equals itself (VALUES-2.4);
- an extend of a boolean is the same boolean, and an attribute written on it replaces the source's
  (REFERENCES-1.2, REFERENCES-1.5); a boolean made from a number or a text by `extend` is an error,
  and a text made from a boolean is its word (REFERENCES-2.2);
- a property with an attribute's name is the attribute's value (PROPERTIES-2.1);
- an input bound to a boolean shows it and changes it (INTERACTION-1.1), a condition runs backward
  only as INTERACTION-2.2 says, and an `<updateValue>` sets it as an input would (ACTIONS-1.2,
  ACTIONS-1.3); a reload keeps the change (SAVING-2.1); an entry it can't hold, a text that isn't
  one of its words among them, is refused with no diagnostic (INTERACTION-1.1, boolean.change);
- a diagnostic's level follows where its condition comes from: what the author wrote, or a value
  that can change (DIAGNOSTICS-2.2).

A `<when>` is a `<boolean>` (ANSWERS-1.10), so each statement here but boolean.change holds of a `<when>`
too, and its cases are run with a `<when>` as well.

Open, and stated nowhere here: what a number is beyond the clear cases, and so what a comparison of
complex numbers gives (#3501). `NaN` equals nothing (boolean.compare).

A result reads as the principle cases do: `shows` is what the document shows, where a boolean is the
word `true` or `false`, and a reference check is a reference's exact `value`.

## The value

### boolean.content: `true` or `false` in any case, a condition, or nothing, which is `false`

**Statement.** The content of a `<boolean>` is `true` or `false`, written in any case and with any
spaces around it (VALUES-1.4: they are keywords), or a condition: a comparison (boolean.compare) or
logic over booleans (boolean.logic). A `<boolean>` with no content, or only spaces, is `false`. A
`<boolean>` written as its whole content is its value, and so is a reference to one (VALUES-1.1). A
`<group>` written in it is read as its content, and a reference to a group of several is an error (REFERENCES-1.3).
Content that doesn't parse (`x = `, `and true`, `(true`, `true or`) is `false`, with a warning at
the `<boolean>`, as a math written that doesn't parse is (VALUES-1.3); it isn't an error. A word or
a symbol that isn't `true` or `false` (`hello`, `x`, `ture`) is `false`, with an error
(VALUES-1.4). Two booleans with nothing between them, written in place
(`<boolean>true</boolean><boolean>false</boolean>`) or by reference (`$a$b`), are read as a product,
and each boolean as an operand is a type mix, so the `<boolean>` is `false`, with an error at each
of them (VALUES-1.4). Such a pair compared with a value (`$a$b = true`) is no value, so the
comparison is `false` (VALUES-1.3), with the same errors.

```yaml case
name: true and false in any case, with spaces around them
doenetML: |
    <p><boolean name="a">true</boolean>|<boolean name="b">trUe</boolean>|<boolean>  true    </boolean>|<boolean name="d">FALSE</boolean>|<boolean>false</boolean></p>
expect:
    shows: "true|true|true|false|false"
    references:
        - { ref: $a, value: true }
        - { ref: $b, value: true }
        - { ref: $d, value: false }
```

```yaml case
name: a boolean with no content is false, and one written as the whole content is its value
doenetML: |
    <p><boolean name="e"/>|<boolean></boolean>|<boolean> </boolean>|<boolean name="w"><boolean>true</boolean></boolean>|<boolean><boolean>false</boolean></boolean></p>
expect:
    shows: "false|false|false|true|false"
    references:
        - { ref: $e, value: false }
        - { ref: $w, value: true }
```

```yaml case
name: content that doesn't parse is false, with a warning at the boolean
doenetML: <p><boolean>x = </boolean>|<boolean>and true</boolean>|<boolean>(true</boolean>|<boolean>true or</boolean>|<boolean>true</boolean>|<boolean>x = y</boolean></p>
expect:
    shows: "false|false|false|false|true|false"
    diagnostics:
        - { level: warning, marks: "<boolean>x = </boolean>" }
        - { level: warning, marks: <boolean>and true</boolean> }
        - { level: warning, marks: <boolean>(true</boolean> }
        - { level: warning, marks: <boolean>true or</boolean> }
expectedFailures:
    js:
        ref: "#3540"
        reason: "no warning, and `true or` is true"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<boolean>x = </boolean>"'
            - 'after the load: no warning at "<boolean>and true</boolean>"'
            - 'after the load: no warning at "<boolean>(true</boolean>"'
            - 'after the load: no warning at "<boolean>true or</boolean>"'
```

```yaml case
name: two booleans with nothing between them are a type mix, false with an error at each
doenetML: |
    <boolean name="a">true</boolean><boolean name="b">false</boolean>
    <p><boolean><boolean>true</boolean><boolean>false</boolean></boolean>|<boolean><boolean>true</boolean><boolean>true</boolean></boolean>|<boolean>$a$b</boolean></p>
expect:
    shows: "true false false ⟦⟧ ⟦⟧|false ⟦⟧ ⟦⟧|false ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: <boolean>true</boolean> }
        - { level: error, marks: <boolean>false</boolean> }
        - { level: error, marks: <boolean>true</boolean> }
        - { level: error, marks: <boolean>true</boolean> }
        - { level: error, marks: $a }
        - { level: error, marks: $b }
expectedFailures:
    js:
        ref: "#3311, #2854"
        reason: "no error, and no error box; false, with no warning"
        fails:
            - 'after the load: shows'
            - 'no error at "<boolean>true</boolean>"'
            - 'no error at "<boolean>false</boolean>"'
            - 'no error at "$a"'
            - 'no error at "$b"'
```

```yaml case
name: two booleans with nothing between them compared with a value make the comparison false, with the same errors
doenetML: |
    <boolean name="a">true</boolean><boolean name="b">false</boolean><boolean name="f">false</boolean>
    <p><boolean>$a$b = true</boolean>|<boolean>$a$b = false</boolean>|<boolean>$f$f = false</boolean>|<boolean>$a$a = true</boolean></p>
expect:
    shows: "true false false false ⟦⟧ ⟦⟧|false ⟦⟧ ⟦⟧|false ⟦⟧ ⟦⟧|false ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: $a }
        - { level: error, marks: $b }
        - { level: error, marks: $a }
        - { level: error, marks: $b }
        - { level: error, marks: $f }
        - { level: error, marks: $f }
        - { level: error, marks: $a }
        - { level: error, marks: $a }
expectedFailures:
    js:
        ref: "#3311, #4393, #2854"
        reason: "no error, and no error box; true, with no warning"
        fails:
            - 'after the load: shows'
            - 'no error at "$a"'
            - 'no error at "$b"'
            - 'no error at "$f"'
```

### boolean.logic: `not`, `and` and `or`, with brackets; a comparison groups first, then `not`, then `and`, then `or`

**Statement.** A condition combines booleans with `not`, `and` and `or`, which mean what they mean in
logic, and brackets group them. Without brackets, `not` applies to what follows it first, then
`and` joins, then `or`: `not true or true` is `(not true) or true`, `true`, and
`false and false or true` is `(false and false) or true`, `true`. A comparison groups before `not`,
`and` and `or`, so `not 1 = 2` is `not (1 = 2)`, `true`, `false and false = false` is
`false and (false = false)`, `false`, and `true or true = false` is `true or (true = false)`,
`true`; the order of `not`, `and` and `or` among themselves stays the same. The words are
keywords, in any case (VALUES-1.6); a blank operand isn't true (VALUES-1.3).

```yaml case
name: not, and, or and brackets
doenetML: |
    <p><boolean>not false</boolean>|<boolean>true and not false</boolean>|<boolean>not true or not false</boolean>|<boolean>not not true</boolean>|<boolean>not(true and false)</boolean>|<boolean>not(not true and not false)</boolean>|<boolean>true and false</boolean>|<boolean>not true or false</boolean></p>
expect: { shows: "true|true|true|true|true|true|false|false" }
```

```yaml case
name: not binds first, then and, then or
doenetML: |
    <p><boolean>not true or true</boolean>|<boolean>not (true or true)</boolean>|<boolean>true or false and false</boolean>|<boolean>(true or false) and false</boolean>|<boolean>false and false or true</boolean>|<boolean>false and (false or true)</boolean></p>
expect: { shows: "true|false|true|false|true|false" }
```

```yaml case
name: a comparison groups before not, and and or
doenetML: |
    <p><boolean>not 1 = 2</boolean>|<boolean>not 1 = 1</boolean>|<boolean>false and false = false</boolean>|<boolean>true or true = false</boolean>|<boolean>1 = 2 or 1 = 1</boolean>|<boolean>not false and false</boolean>|<boolean>false and false or true</boolean></p>
expect: { shows: "true|false|false|true|true|false|true" }
```

## Comparisons

### boolean.compare: a comparison compares maths as maths, and booleans as booleans

**Statement.** `=`, `!=`, `<`, `>`, `<=` and `>=` between maths compare them as mathematical
expressions: `=` holds when they are equal as expressions, whatever the form they are written in
(`xy = x*y`, `x+x = 2x`, `(x+1)^2 = x^2+2x+1`, a relation and an equivalent one), and `!=` when `=`
doesn't. Functions in them are evaluated (`mod`, `floor`, `abs`, `cos`), and a symbol written with
arguments is a function of them, so `(f(a)-g(b))(x)` equals `(g(b)-f(a))(-x)`. `sin^(-1)(x)`
is `arcsin(x)`, not `1/sin(x)`, and `sin^2(x)` is `sin(x)^2`, but with a letter for the function
`f^2(x)` isn't `f(x)^2`. A vector with an arrow, `vec(x)`, isn't `x`. A percent and a
number of degrees are the numbers they stand for (`50% = 0.5`, `90 deg = pi/2`), and an amount of
dollars is no plain number (`$5 = $3+$2`, but `$5` isn't 5). A math or a number
written in the content, or read by reference, is an operand (VALUES-1.5, VALUES-1.1), and a number
compares with a math by its value: `<number>5</number> = <math>5</math>` holds. A comparison follows
the values it reads as they change. `NaN`, a number with no value (VALUES-1.1), equals nothing,
another `NaN` and itself included, so `$n = $n` is `false` and `$n != $n` is `true` for a `NaN` `n`
(decided on #3250). Infinities are equal when their signs are (`1/0 = 2/0`), by the signs written, a zero's included: `3/-0`
is -∞ (math.simplify), so `3/-0 = 3/0` doesn't hold. Booleans compare as booleans: `<boolean>false</boolean> != true` holds. Sets: ANSWERS-1.6; texts: boolean.compare-text; lists:
boolean.lists.

```yaml case
name: maths are equal when they are equal as expressions
doenetML: |
    <p><boolean>3+1 > 1</boolean>|<boolean>xy = x*y</boolean>|<boolean><math>xy</math> = xy</boolean>|<boolean>x+x = 2x</boolean>|<boolean>(x+1)^2 = x^2+2x+1</boolean>|<boolean>x = y</boolean>|<boolean>x != y</boolean>|<boolean><math>1</math> &lt; <math>3</math></boolean>|<boolean>1 &lt;= 1</boolean>|<boolean>2 >= 3</boolean>|<boolean><math>1 > 2</math> = <math>2 &lt; 1</math></boolean></p>
    <p><boolean><number>5</number> = <math>5</math></boolean>|<boolean><number>3</number> != 1 and <boolean>true</boolean></boolean>|<boolean><number>3</number> != 1 and <boolean>true</boolean> and <number>4</number> = <math>4</math></boolean></p>
expect: { shows: "true|true|true|true|true|false|true|true|true|false|true true|true|true" }
```

```yaml case
name: infinities are equal when their signs are, a zero's sign counting
doenetML: |
    <p name="p"><boolean>1/0 = infinity</boolean> <boolean>1/0 = 2/0</boolean> <boolean>-1/0 = -infinity</boolean> <boolean>1/0 = -infinity</boolean></p>
    <p name="q"><boolean>3/-0 = 3/0</boolean> <boolean>3/-0 = -infinity</boolean> <boolean><math>3/-0</math> = <math>3/0</math></boolean> <boolean><number>3/-0</number> = <number>3/0</number></boolean></p>
expect: { showsOf: [{ name: p, shows: true true true false }, { name: q, shows: false true false false }] }
expectedFailures:
    cells:
        ref: "#6002"
        reason: "maths of opposite infinities are equal"
        fails:
            - 'after the load: q shows'
    js:
        ref: "#6002"
        reason: "infinities are equal whatever a zero's sign"
        fails:
            - 'after the load: q shows'
```

```yaml case
name: NaN equals nothing, another NaN and itself included
doenetML: |
    <setup><number name="n">x</number><number name="z">0/0</number></setup>
    <p name="p"><boolean>$n = $n</boolean> <boolean>$n != $n</boolean> <boolean>$n = $z</boolean> <boolean><number>0/0</number> = <number>0/0</number></boolean> <boolean><number>-0/0</number> = <number>0/0</number></boolean> <boolean><number>0/0</number> = <math simplify>0/0</math></boolean></p>
expect: { showsOf: [{ name: p, shows: "false true false false false false" }] }
expectedFailures:
    js:
        ref: "#5124"
        reason: "NaN equals NaN"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a comparison follows the values it reads
doenetML: |
    <mathInput prefill="1" name="i"/><p><boolean>mod($i,2) = 1</boolean>|<boolean>abs(cos(pi*$i/2)) &lt; 10^(-12)</boolean>|<boolean>(-1)^$i = 1</boolean>|<boolean>floor(($i+1)/2) = ceil(($i-1)/2)</boolean></p>
expect: { shows: "[1] true|true|false|false" }
steps:
    - do: typeMath
      name: i
      value: "4"
      expect: { shows: "[4] false|false|true|true" }
    - do: typeMath
      name: i
      value: "-7"
      expect: { shows: "[-7] true|true|false|false" }
    - do: typeMath
      name: i
      value: "0"
      expect: { shows: "[0] false|false|true|true" }
```

```yaml case
name: a symbol written with arguments is a function
doenetML: |
    <p><boolean><math>(f(a)-g(b))(x)</math> = <math>(g(b)-f(a))(-x)</math></boolean>|<boolean><math>(f(a)-g(f))(x)</math> = <math>(g(f)-f(a))(-x)</math></boolean>|<boolean><math>(f_3(a)-g_2(b))(x)</math> = <math>(g_2(b)-f_3(a))(-x)</math></boolean>|<boolean><math>(f^3(a)-g^2(b))(x)</math> = <math>(g^2(b)-f^3(a))(-x)</math></boolean></p>
    <p><boolean><math>(f(a)-g(b))(x)</math> = <math>(f(b)-g(a))(-x)</math></boolean>|<boolean><math>(f(a)-g(f))(x)</math> = <math>(f(g)-g(a))(-x)</math></boolean>|<boolean><math>(f_3(a)-g_2(b))(x)</math> = <math>(g_3(b)-f_2(a))(-x)</math></boolean>|<boolean><math>(f^3(a)-g^2(b))(x)</math> = <math>(g^3(b)-f^2(a))(-x)</math></boolean></p>
expect: { shows: "true|true|true|true false|false|false|false" }
```

```yaml case
name: booleans compare as booleans
doenetML: |
    <p><boolean><boolean>true</boolean> = true</boolean>|<boolean><boolean>false</boolean> != true</boolean>|<boolean>true = false</boolean>|<boolean>true = true</boolean>|<boolean><boolean>false</boolean> = false</boolean></p>
expect: { shows: "true|true|false|true|true" }
```

```yaml case
name: a reference past the end of a list is a blank, which equals nothing, itself included
principle: [VALUES-1.3, DIAGNOSTICS-2.7]
doenetML: |
    <list name="l">1</list><mathInput name="i" prefill="5"/>
    <p><boolean>$l[$i] = $l[$i]</boolean>|<boolean>$l[$i] != $l[$i]</boolean>|<boolean>$l[$i] = $l[6]</boolean>|<boolean>$l[$i] != $l[6]</boolean></p>
expect:
    shows: "1 [5] false|true|false⟦⟧|true⟦⟧"
    diagnostics:
        - { level: info, marks: "$l[$i]" }
        - { level: info, marks: "$l[$i]" }
        - { level: info, marks: "$l[$i]" }
        - { level: info, marks: "$l[$i]" }
        - { level: info, marks: "$l[$i]" }
        - { level: info, marks: "$l[$i]" }
        - { level: error, marks: "$l[6]" }
        - { level: error, marks: "$l[6]" }
steps:
    - do: typeMath
      name: i
      value: "1"
      expect:
          shows: "1 [1] true|false|false⟦⟧|true⟦⟧"
expectedFailures:
    js:
        ref: "#1499, #2674"
        reason: "no info at an index past an end that can change, and no error, so no box, at a literal index past a fixed end"
        fails:
            - 'after the load: shows'
            - 'after step 1 (typeMath): shows'
            - 'no info at "$l[$i]"'
            - 'no error at "$l[6]"'
```

### boolean.chain: a chain of comparisons holds when each adjacent pair does

**Statement.** Comparisons may be written in a chain, `a < b <= c` or `a = b = c`: each sign compares
the two operands beside it, and the chain holds when every one of those comparisons holds, whatever
the signs and their directions (`1 < 3 > 2` holds, `3 > 1 > 2` doesn't, `1 != 2 != 1` holds and
`1 != 2 != 2` doesn't). A blank operand gives each comparison beside it what VALUES-1.3 says, and
the chain follows them. A condition of an award may be a chain (`answer.conditions`).

```yaml case
name: a chain holds when each adjacent pair does, whatever the signs
doenetML: |
    <mathInput name="m" prefill="2"/>
    <p name="p"><boolean>3 > 2 > 1</boolean>|<boolean>3 > 1 > 2</boolean>|<boolean>1 = 1 = 1</boolean>|<boolean>1 = 1 = 2</boolean>|<boolean>1 != 2 != 1</boolean>|<boolean>1 != 2 != 2</boolean>|<boolean>1 != 1 = 1</boolean>|<boolean>0 &lt; $m &lt;= 2</boolean>|<boolean>1 &lt; 3 > 2</boolean>|<boolean>1 &lt;= $m = 2</boolean>|<boolean>0 &lt; <math/> &lt; 3</boolean></p>
expect: { showsOf: [{ name: p, shows: "true|false|true|false|true|false|false|true|true|true|false" }] }
steps:
    - do: typeMath
      name: m
      value: "3"
      expect: { showsOf: [{ name: p, shows: "true|false|true|false|true|false|false|false|true|false|false" }] }
expectedFailures:
    js:
        ref: "#4564"
        reason: "a chain that mixes the directions of its signs, or an inequality with =, is false, and 1 != 2 != 2 is true"
        fails:
            - "after the load: p shows"
            - "after step 1 (typeMath): p shows"
```

### boolean.compare-text: a text compares as text, exactly

**Statement.** In a comparison by `=`, `!=` or a membership with a text on one side, the other side
is read as a text too: plain text written there is a text of its characters as written, even where it reads as an expression, so
`$t = 1` holds when the text `t` is `1`, `<text>true</text> = true` and `<text>2x</text> = 2x`
hold, and `<text>2 x</text> = 2x` and `<text>x+1</text> = x + 1` don't. Two texts are equal when they are the same characters, letter
case included, compared without the spaces at their ends, each run of spaces one space (VALUES-2.10); `!=`
holds exactly when `=` doesn't, whatever the two sides are, a text and a math or a number among
them. In an ordering, plain text on the other side is a math (`$t > 2`), and a text against a
number or a math never holds, an error (VALUES-1.4). Texts written side
by side on one side of a comparison are one text, joined as written, as a `<text>`'s content is:
`<text>hello</text> <text>there</text>` is `hello there`, and `<text>hello</text><text>there</text>`
is `hellothere`. A text is one value, never split at commas: it equals a list of texts only when the
list has exactly one entry, that text, so `<text>a, b</text>` doesn't equal a list of `a` and `b`.
Plain text beside a list of texts is one text in the same way, never split at its spaces or commas:
`<list type="text">hello</list> = hello` holds, and `<list type="text">hello there</list> = hello
there` and `<list type="text">hello there</list> = hello, there` don't.
`∈` with a text on the right holds when what is on the left occurs in the text, as a run of its
characters, and `∉` when it doesn't: with `abc` a text, `b ∈ abc` and `ab ∈ abc` hold, and `ac ∈ abc`
and `d ∈ abc` don't; plain text on the left is its characters as written, so `2x ∈ <text>a2xb</text>`
holds and `2x ∈ <text>a2 xb</text>` doesn't. Letter case counts unless `caseInsensitiveMatch` (boolean.case-insensitive):
`B ∈ abc` holds only with it. This stands in for a way to ask whether a text holds a word, until
there is one (#3555). With `⊂` or `⊃`, a text stays one entry, never split into its characters or
words: `<text>b</text> ⊂ <text>abc</text>` and `<text>abc</text> ⊃ <text>b</text>` don't hold,
`<text>hello</text> ⊂` a list of `there`, `hello` and `bye` holds, and `<text>hello there</text> ⊂`
it doesn't.

Plain text wholly in single or double quotes, compared with a text by `=` or `!=` (`$u = "ab"`), is
a text with its quotes, as any plain text is: with `u` the text `ab`, `$u = "ab"` doesn't hold and
`$u != "ab"` does. The comparison has an info at the `<boolean>` that says the quotes are compared
too, which isn't a warning, since a text can hold quotes. There is no info where the text it is
compared with is written with the same quotes, as in `<text>"ab"</text> = "ab"`, which holds.

```yaml case
name: a text compares as text, and plain text beside it is a text
doenetML: |
    <textInput name="ti" prefill="1"/><p name="p"><boolean>$ti = 1</boolean>|<boolean>$ti = <text>1</text></boolean>|<boolean>$ti != 1</boolean>|<boolean>1 = $ti</boolean></p>
    <p><boolean><text>hello</text> = hello</boolean>|<boolean><text>hello there</text> = hellothere</boolean>|<boolean><text>one Word</text> = <text>One word</text></boolean>|<boolean><text>hello</text> != hello</boolean>|<boolean><text>true</text> = true</boolean></p>
expect: { shows: "[1] true|true|false|true true|false|false|false|true" }
steps:
    - do: typeText
      name: ti
      value: three
      expect:
          showsOf:
              - { name: p, shows: "false|false|true|false" }
```

```yaml case
name: plain text beside a text is a text of its characters as written, even where it reads as an expression
doenetML: |
    <textInput name="ti" prefill="2x"/><p name="p"><boolean>$ti = 2x</boolean>|<boolean>2x = $ti</boolean></p>
    <p><boolean><text>2x</text> = 2x</boolean>|<boolean><text>2 x</text> = 2x</boolean>|<boolean>2x = <text>2x</text></boolean>|<boolean><text>x+1</text> = x+1</boolean>|<boolean><text>x+1</text> = x + 1</boolean>|<boolean><text>1/2</text> = 1/2</boolean>|<boolean><text>2x</text> != 2x</boolean>|<boolean><text>2x</text> = 2y</boolean></p>
expect: { shows: "[2x] true|true true|false|true|true|false|true|false|false" }
steps:
    - do: typeText
      name: ti
      value: "2 x"
      expect:
          showsOf:
              - { name: p, shows: "false|false" }
expectedFailures:
    js:
        ref: "#3560"
        reason: "plain text that reads as an expression is a math turned into text, 2 x: false|false false|true|false|false|false|false|true|false, and true|true once 2 x is typed"
        fails:
            - "after the load: shows"
            - "after step 1 (typeText): p shows"
```

```yaml case
name: plain text on the left of a membership in a text is its characters as written
doenetML: |
    <p><boolean>2x elementof <text>a2xb</text></boolean>|<boolean>2x elementof <text>a2 xb</text></boolean>|<boolean>2x notelementof <text>a2xb</text></boolean>|<boolean>x+1 elementof <text>(x+1)^2</text></boolean>|<boolean>2 x elementof <text>a2 xb</text></boolean></p>
expect: { shows: "true|false|false|true|true" }
expectedFailures:
    js:
        ref: "#3560"
        reason: "plain text that reads as an expression is a math turned into text: false|true|true|false|true"
        fails:
            - "after the load: shows"
```

```yaml case
name: texts written side by side are one text, joined as written
doenetML: |
    <p><boolean><text>hello</text> <text>there</text> = hello there</boolean>|<boolean><text>hello</text><text>there</text> = hellothere</boolean>|<boolean>hello there = <text>hello</text> <text>there</text></boolean>|<boolean><text>hello</text> <text>there</text> = <text>hello there</text></boolean>|<boolean><text>hello</text><text>there</text> = hello there</boolean>|<boolean><text>hello</text> <text>there</text> = hellothere</boolean></p>
expect: { shows: "true|true|true|true|false|false" }
expectedFailures:
    js:
        ref: "#3541"
        reason: "texts side by side don't equal the text they join into: false|false|false|true|false|false"
        fails:
            - "after the load: shows"
```

```yaml case
name: runs of spaces in a text or in plain text beside it are one space, and a text holding texts side by side is them joined
doenetML: |
    <p><boolean><text>hello there</text> = hello  there</boolean>|<boolean><text>hello  there</text> = hello there</boolean>|<boolean><text>hello  there</text> = hello  there</boolean>|<boolean><text>hellothere</text> = <text><text>hello</text><text>there</text></text></boolean>|<boolean><text>hello there</text> = <text><text>hello</text><text>there</text></text></boolean></p>
expect: { shows: "true|true|true|true|false" }
```

```yaml case
name: a text is never split at commas, so it equals a list only of that one text
doenetML: |
    <p><boolean><text>a</text> = <list type="text">a</list></boolean>|<boolean><list type="text">a</list> = <text>a</text></boolean>|<boolean><text>a, b</text> = <list type="text">a b</list></boolean>|<boolean><text>a,b</text> = <list type="text">a b</list></boolean>|<boolean><text>a b</text> = <list type="text">a b</list></boolean>|<boolean><text>a</text> = <list type="text">a b</list></boolean></p>
expect: { shows: "true|true|false|false|false|false" }
expectedFailures:
    js:
        ref: "#3541"
        reason: "a text is split at its commas: true|true|true|true|false|false"
        fails:
            - "after the load: shows"
```

```yaml case
name: plain text beside a list of texts is one text, never split
doenetML: |
    <p><boolean><list type="text">hello</list> = hello</boolean>|<boolean>hello = <list type="text">hello</list></boolean>|<boolean><list type="text">hello there</list> = hello there</boolean>|<boolean>hello there = <list type="text">hello there</list></boolean>|<boolean><list type="text">hello there</list> = hello, there</boolean>|<boolean><text>hello there</text> = hello there</boolean></p>
expect: { shows: "true|true|false|false|false|true" }
```

```yaml case
name: membership in a text asks whether it occurs in the text, following caseInsensitiveMatch
doenetML: |
    <p><boolean>b elementof <text>abc</text></boolean>|<boolean>ab elementof <text>abc</text></boolean>|<boolean><text>b</text> elementof <text>abc</text></boolean>|<boolean><text>b</text> elementof abc</boolean>|<boolean>abc elementof <text>abc</text></boolean>|<boolean>ac elementof <text>abc</text></boolean>|<boolean>d elementof <text>abc</text></boolean>|<boolean>b notelementof <text>abc</text></boolean>|<boolean>d notelementof <text>abc</text></boolean></p>
    <p><boolean>B elementof <text>abc</text></boolean>|<boolean caseInsensitiveMatch>B elementof <text>abc</text></boolean>|<boolean caseInsensitiveMatch>B notelementof <text>abc</text></boolean>|<boolean caseInsensitiveMatch>D elementof <text>abc</text></boolean>|<boolean><text>b</text> subset <text>abc</text></boolean>|<boolean><text>abc</text> superset <text>b</text></boolean>|<boolean><text>b</text> notsubset <text>abc</text></boolean></p>
expect: { shows: "true|true|true|true|true|false|false|false|true false|true|false|false|false|false|true" }
```

```yaml case
name: with subset and superset a text is one entry
doenetML: |
    <p><boolean><text>hello</text> subset <list type="text">there hello bye</list></boolean>|<boolean><text>hello there</text> subset <list type="text">there hello bye</list></boolean>|<boolean><list type="text">there hello bye</list> superset <text>hello there</text></boolean>|<boolean><list type="text">there hello bye</list> superset <text>hello</text></boolean></p>
expect: { shows: "true|false|false|true" }
```

```yaml case
name: a choice input's text compared with a number written beside it and with a text
doenetML: |
    <choiceInput name="c"><choice>1</choice><choice>2</choice><choice>three</choice><choice>four</choice></choiceInput>
    <p><boolean>$c = 1</boolean> <boolean>$c = <text>2</text></boolean> <boolean>$c = three</boolean> <boolean>$c = <text>four</text></boolean></p>
expect: { shows: "[] false false false false" }
steps:
    - do: choose
      name: c
      text: "1"
      expect: { shows: "[1] true false false false" }
    - do: choose
      name: c
      text: "2"
      expect: { shows: "[2] false true false false" }
    - do: choose
      name: c
      text: three
      expect: { shows: "[three] false false true false" }
    - do: choose
      name: c
      text: four
      expect: { shows: "[four] false false false true" }
```

```yaml case
name: plain text that isn't an expression is its characters as written, with = and with !=
doenetML: |
    <setup><text name="u">ab</text></setup>
    <p><boolean>$u != "x"</boolean> <boolean><text>"ab"</text> = "ab"</boolean> <boolean><text>a#b</text> = a#b</boolean> <boolean><text>it's</text> = it's</boolean> <boolean><text>hi?</text> = hi?</boolean> <boolean>$u = "ab"</boolean> <boolean><text>'ab'</text> = 'ab'</boolean></p>
expect:
    shows: "true true true true true false true"
    diagnostics:
        - { level: info, marks: <boolean>$u != "x"</boolean> }
        - { level: info, marks: <boolean>$u = "ab"</boolean> }
expectedFailures:
    js:
        ref: "#4345"
        reason: "a comparison of a text with plain text that isn't an expression is false, with = and with !=; and no info at a quoted text compared with a text (#4369)"
        fails:
            - "after the load: shows"
            - 'after the load: no info at "<boolean>$u != \"x\"</boolean>"'
            - 'after the load: no info at "<boolean>$u = \"ab\"</boolean>"'
```

```yaml case
name: a quoted text compared with a text keeps its quotes, with an info that says so
doenetML: |
    <setup><text name="u">ab</text></setup>
    <p><boolean>$u = 'ab'</boolean> <boolean>"ab" = $u</boolean> <boolean>'ab' = $u</boolean></p>
expect:
    shows: "false false false"
    diagnostics:
        - { level: info, marks: <boolean>$u = 'ab'</boolean> }
        - { level: info, marks: <boolean>"ab" = $u</boolean> }
        - { level: info, marks: <boolean>'ab' = $u</boolean> }
expectedFailures:
    js:
        ref: "#4369"
        reason: "no info"
        fails:
            - 'after the load: no info at "<boolean>$u = ''ab''</boolean>"'
            - 'after the load: no info at "<boolean>\"ab\" = $u</boolean>"'
            - 'after the load: no info at "<boolean>''ab'' = $u</boolean>"'
```

```yaml case
name: a text and a math or a number are unequal exactly when they aren't equal
doenetML: |
    <setup><text name="t">hi</text><number name="n">3</number></setup><mathInput name="mi"/>
    <p name="p"><boolean>$t = $n</boolean> <boolean>$t != $n</boolean>|<boolean>$mi = $t</boolean> <boolean>$mi != $t</boolean></p>
expect: { showsOf: [{ name: p, shows: "false true|false true" }] }
steps:
    - { do: typeMath, name: mi, value: x, expect: { showsOf: [{ name: p, shows: "false true|false true" }] } }
expectedFailures:
    js:
        ref: "#5153"
        reason: "`!=` between a text and a number or a math is false, as `=` is"
        fails:
            - "after the load: p shows"
            - "after step 1 (typeMath): p shows"
```

### boolean.written-blanks: a blank written in a comparison follows the `<math>` rule

**Statement.** The sides of a comparison of maths are maths, so a blank written in one follows
math.display-blanks. An operator written within a side with nothing beside it (`2+ = 3`, `/a = /a`)
is likely a typo (a comparison sign, an `and` or an `or` with nothing beside it doesn't parse:
boolean.content): a warning, at the `<boolean>` when it is written there, or at the `<math>` it is
written in. A leading subscript or superscript, as in the isotope `_6^14C`, is not such an operator: it gets no
warning, though the side holds a blank before it. An
empty pair of brackets (`() = 1`, `() = ()`) is a blank written on purpose, with no diagnostic:
`matchBlanks` gives it a meaning (boolean.match-blanks). Either way the side holds a blank, so the
comparison is `false` and its negation `true` (VALUES-1.3). Where the blank comes from a value that
can change, such as a `<math>` written in place that an input writes to, the condition is an info
instead (DIAGNOSTICS-2.2).

```yaml case
name: an operator written with nothing on one side is a warning; empty brackets are a blank on purpose, and a leading subscript is not an operator
doenetML: <p><boolean>2+ = 3</boolean>|<boolean>/a = /a</boolean>|<boolean>2+ != 3</boolean>|<boolean>() = 1</boolean>|<boolean>() = ()</boolean>|<boolean>() != 1</boolean>|<boolean>2+() = 2+()</boolean>|<boolean>2+1 = 3</boolean>|<boolean>_6^14C = _6^14C</boolean>|<boolean matchBlanks>_6^14C = _6^14C</boolean></p>
expect:
    shows: "false|false|true|false|false|true|false|true|false|true"
    diagnostics:
        - { level: warning, marks: <boolean>2+ = 3</boolean> }
        - { level: warning, marks: <boolean>/a = /a</boolean> }
        - { level: warning, marks: <boolean>2+ != 3</boolean> }
expectedFailures:
    js:
        ref: "#3509"
        reason: "no warning at a missing operand"
        fails:
            - 'after the load: no warning at "<boolean>2+ = 3</boolean>"'
            - 'after the load: no warning at "<boolean>/a = /a</boolean>"'
            - 'after the load: no warning at "<boolean>2+ != 3</boolean>"'
```

```yaml case
principle: DIAGNOSTICS-2.2
name: a missing operand in a math an input writes to is an info, and in one written alone a warning
doenetML: <p><boolean><math name="m">2+</math> = 3</boolean>|<boolean><math>1+</math> = 3</boolean></p><mathInput name="mi">$m</mathInput>
expect:
    shows: "false|false [2+]"
    diagnostics:
        - { level: info, marks: <math name="m">2+</math> }
        - { level: warning, marks: <math>1+</math> }
steps:
    - do: typeMath
      name: mi
      value: "3"
      expect:
          shows: "true|false [3]"
expectedFailures:
    js:
        ref: "#3509"
        reason: "no diagnostic at a missing operand"
        fails:
            - 'no info at "<math name=\"m\">2+</math>"'
            - 'no warning at "<math>1+</math>"'
```

### boolean.symbolic-equality: `symbolicEquality` compares as written, and `simplifyOnCompare` and `expandOnCompare` say what is done first

**Statement.** With `symbolicEquality`, two maths are equal only when they are written the same, so
`x+x = 2x` and `y+x = x+y` don't hold. Some ways to write one thing count as the same, such as
`sin^(-1)(x)` and `arcsin(x)`, `sin^2(x)` and `sin(x)^2`, `nCr(m,n)` and `binom(m,n)`, a difference and the sum with
the negative (`7-5` and `7+(-5)`), `angle ABC` and `angle(A,B,C)`, an angle or a line segment named from
either end, an integral with `dx` before or after its integrand, and a tuple
and the vector or the interval it may be (math.simplify). A reference read in one is its value written there
(VALUES-1.1), so `-$n` where `n` is `-5` is `-(-5)`, not `5`. `simplifyOnCompare` says what is
simplified on both sides first: `full` (also written as the attribute alone, or `true`) simplifies
them, `numbers` combines their numbers and puts their terms in order, `numbersPreserveOrder`
combines numbers and keeps the order, `normalizeOrder` only puts their terms in order, and `none`
(or `false`, the default) does nothing. Under `symbolicEquality`, `expandOnCompare` expands both
sides first, so `(x+1)^2 = x^2+2x+1` holds. Without `symbolicEquality`, neither
`simplifyOnCompare` nor `expandOnCompare` changes anything, with a warning at each
(DIAGNOSTICS-2.8). An attribute written on an extend replaces the source's (REFERENCES-1.5),
and `$b.simplifyOnCompare` is the level, as text (PROPERTIES-2.1, boolean.properties).

```yaml case
name: symbolicEquality compares as written, and simplifyOnCompare simplifies first
doenetML: |
    <p><boolean symbolicEquality>x+x = 2x</boolean>|<boolean symbolicEquality simplifyOnCompare>x+x = 2x</boolean>|<boolean symbolicEquality simplifyOnCompare="full">x+x = 2x</boolean>|<boolean symbolicEquality simplifyOnCompare="true">x+x = 2x</boolean>|<boolean symbolicEquality simplifyOnCompare="false">x+x = 2x</boolean>|<boolean symbolicEquality simplifyOnCompare="none">x+x = 2x</boolean>|<boolean>x+x = 2x</boolean></p>
expect: { shows: "false|true|true|true|false|false|true" }
```

```yaml case
name: the levels of simplifyOnCompare
doenetML: |
    <p><boolean symbolicEquality>x+1+2 = x+3</boolean>|<boolean symbolicEquality simplifyOnCompare="numbers">x+1+2 = x+3</boolean>|<boolean symbolicEquality simplifyOnCompare="numbersPreserveOrder">x+1+2 = x+3</boolean>|<boolean symbolicEquality simplifyOnCompare="normalizeOrder">x+1+2 = x+3</boolean>|<boolean symbolicEquality simplifyOnCompare="numbers">x+x = 2x</boolean></p>
    <p><boolean symbolicEquality>y+x = x+y</boolean>|<boolean symbolicEquality simplifyOnCompare="normalizeOrder">y+x = x+y</boolean>|<boolean symbolicEquality simplifyOnCompare="numbers">y+x = x+y</boolean>|<boolean symbolicEquality simplifyOnCompare="numbersPreserveOrder">y+x = x+y</boolean>|<boolean symbolicEquality simplifyOnCompare="normalizeOrder">x+x = 2x</boolean></p>
expect: { shows: "false|true|true|false|false false|true|true|false|false" }
```

```yaml case
name: expandOnCompare expands first
doenetML: |
    <p><boolean symbolicEquality>(x+1)^2 = x^2+2x+1</boolean>|<boolean symbolicEquality simplifyOnCompare>(x+1)^2 = x^2+2x+1</boolean>|<boolean symbolicEquality expandOnCompare>(x+1)^2 = x^2+2x+1</boolean>|<boolean symbolicEquality expandOnCompare>(x+1)(x+2) = x^2+3x+2</boolean>|<boolean symbolicEquality expandOnCompare>(x+1)^2 = x^2+2x+2</boolean>|<boolean symbolicEquality simplifyOnCompare>x^2+x+x+1 = x^2+2x+1</boolean></p>
expect: { shows: "false|false|true|true|false|true" }
```

```yaml case
name: integrals are equal with dx before or after the integrand, and not with another integrand or other limits
principle: boolean.compare
doenetML: |
    <p name="p78"><boolean>int f(x) dx = int dx f(x)</boolean> <boolean symbolicEquality>int f(x) dx = int dx f(x)</boolean> <boolean symbolicEquality simplifyOnCompare>int f(x) dx = int dx f(x)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>int f(x) dx = int dx f(x)</boolean></p>
    <p name="p79"><boolean><math>int f(x) dx</math> = <math>int dx f(x)</math></boolean> <boolean symbolicEquality><math>int f(x) dx</math> = <math>int dx f(x)</math></boolean> <boolean symbolicEquality simplifyOnCompare><math>int f(x) dx</math> = <math>int dx f(x)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>int f(x) dx</math> = <math>int dx f(x)</math></boolean></p>
    <p name="p80"><boolean>int f(x) dx = <math>int dx f(x)</math></boolean> <boolean symbolicEquality>int f(x) dx = <math>int dx f(x)</math></boolean> <boolean symbolicEquality simplifyOnCompare>int f(x) dx = <math>int dx f(x)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>int f(x) dx = <math>int dx f(x)</math></boolean></p>
    <p name="p81"><boolean><math>int f(x) dx</math> = int dx f(x)</boolean> <boolean symbolicEquality><math>int f(x) dx</math> = int dx f(x)</boolean> <boolean symbolicEquality simplifyOnCompare><math>int f(x) dx</math> = int dx f(x)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>int f(x) dx</math> = int dx f(x)</boolean></p>
    <p name="p82"><boolean>int f(x,y) dxdy = int dxdy f(x,y)</boolean> <boolean symbolicEquality>int f(x,y) dxdy = int dxdy f(x,y)</boolean> <boolean symbolicEquality simplifyOnCompare>int f(x,y) dxdy = int dxdy f(x,y)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>int f(x,y) dxdy = int dxdy f(x,y)</boolean></p>
    <p name="p83"><boolean><math>int f(x,y) dxdy</math> = <math>int dxdy f(x,y)</math></boolean> <boolean symbolicEquality><math>int f(x,y) dxdy</math> = <math>int dxdy f(x,y)</math></boolean> <boolean symbolicEquality simplifyOnCompare><math>int f(x,y) dxdy</math> = <math>int dxdy f(x,y)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>int f(x,y) dxdy</math> = <math>int dxdy f(x,y)</math></boolean></p>
    <p name="p84"><boolean>int f(x,y) dxdy = <math>int dxdy f(x,y)</math></boolean> <boolean symbolicEquality>int f(x,y) dxdy = <math>int dxdy f(x,y)</math></boolean> <boolean symbolicEquality simplifyOnCompare>int f(x,y) dxdy = <math>int dxdy f(x,y)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>int f(x,y) dxdy = <math>int dxdy f(x,y)</math></boolean></p>
    <p name="p85"><boolean><math>int f(x,y) dxdy</math> = int dxdy f(x,y)</boolean> <boolean symbolicEquality><math>int f(x,y) dxdy</math> = int dxdy f(x,y)</boolean> <boolean symbolicEquality simplifyOnCompare><math>int f(x,y) dxdy</math> = int dxdy f(x,y)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>int f(x,y) dxdy</math> = int dxdy f(x,y)</boolean></p>
    <p name="p86"><boolean>int (x*x + x + x - x^2/3) dx = int (2x^2/3 + 2x) dx</boolean> <boolean symbolicEquality>int (x*x + x + x - x^2/3) dx = int (2x^2/3 + 2x) dx</boolean> <boolean symbolicEquality simplifyOnCompare>int (x*x + x + x - x^2/3) dx = int (2x^2/3 + 2x) dx</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>int (x*x + x + x - x^2/3) dx = int (2x^2/3 + 2x) dx</boolean></p>
    <p name="p87"><boolean>int_a^b f(x) dx = int_a^b dx f(x)</boolean> <boolean symbolicEquality>int_a^b f(x) dx = int_a^b dx f(x)</boolean> <boolean symbolicEquality simplifyOnCompare>int_a^b f(x) dx = int_a^b dx f(x)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>int_a^b f(x) dx = int_a^b dx f(x)</boolean></p>
    <p name="p88"><boolean><math>int_a^b f(x) dx</math> = <math>int_a^b dx f(x)</math></boolean> <boolean symbolicEquality><math>int_a^b f(x) dx</math> = <math>int_a^b dx f(x)</math></boolean> <boolean symbolicEquality simplifyOnCompare><math>int_a^b f(x) dx</math> = <math>int_a^b dx f(x)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>int_a^b f(x) dx</math> = <math>int_a^b dx f(x)</math></boolean></p>
    <p name="p89"><boolean>int_a^b f(x) dx = <math>int_a^b dx f(x)</math></boolean> <boolean symbolicEquality>int_a^b f(x) dx = <math>int_a^b dx f(x)</math></boolean> <boolean symbolicEquality simplifyOnCompare>int_a^b f(x) dx = <math>int_a^b dx f(x)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>int_a^b f(x) dx = <math>int_a^b dx f(x)</math></boolean></p>
    <p name="p90"><boolean><math>int_a^b f(x) dx</math> = int_a^b dx f(x)</boolean> <boolean symbolicEquality><math>int_a^b f(x) dx</math> = int_a^b dx f(x)</boolean> <boolean symbolicEquality simplifyOnCompare><math>int_a^b f(x) dx</math> = int_a^b dx f(x)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>int_a^b f(x) dx</math> = int_a^b dx f(x)</boolean></p>
    <p name="p91"><boolean>int_a f(x) dx = int_a dx f(x)</boolean> <boolean symbolicEquality>int_a f(x) dx = int_a dx f(x)</boolean> <boolean symbolicEquality simplifyOnCompare>int_a f(x) dx = int_a dx f(x)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>int_a f(x) dx = int_a dx f(x)</boolean></p>
    <p name="p92"><boolean><math>int_a f(x) dx</math> = <math>int_a dx f(x)</math></boolean> <boolean symbolicEquality><math>int_a f(x) dx</math> = <math>int_a dx f(x)</math></boolean> <boolean symbolicEquality simplifyOnCompare><math>int_a f(x) dx</math> = <math>int_a dx f(x)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>int_a f(x) dx</math> = <math>int_a dx f(x)</math></boolean></p>
    <p name="p93"><boolean>int_a f(x) dx = <math>int_a dx f(x)</math></boolean> <boolean symbolicEquality>int_a f(x) dx = <math>int_a dx f(x)</math></boolean> <boolean symbolicEquality simplifyOnCompare>int_a f(x) dx = <math>int_a dx f(x)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>int_a f(x) dx = <math>int_a dx f(x)</math></boolean></p>
    <p name="p94"><boolean><math>int_a f(x) dx</math> = int_a dx f(x)</boolean> <boolean symbolicEquality><math>int_a f(x) dx</math> = int_a dx f(x)</boolean> <boolean symbolicEquality simplifyOnCompare><math>int_a f(x) dx</math> = int_a dx f(x)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>int_a f(x) dx</math> = int_a dx f(x)</boolean></p>
    <p name="p95"><boolean>int_(a+a)^(b*b) x*x*x dx = int_(2a)^(b^2) x^3dx</boolean> <boolean symbolicEquality>int_(a+a)^(b*b) x*x*x dx = int_(2a)^(b^2) x^3dx</boolean> <boolean symbolicEquality simplifyOnCompare>int_(a+a)^(b*b) x*x*x dx = int_(2a)^(b^2) x^3dx</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>int_(a+a)^(b*b) x*x*x dx = int_(2a)^(b^2) x^3dx</boolean></p>
    <p name="p96"><boolean>int f(x) dx = int_a^b f(x) dx</boolean> <boolean symbolicEquality>int f(x) dx = int_a^b f(x) dx</boolean> <boolean symbolicEquality simplifyOnCompare>int f(x) dx = int_a^b f(x) dx</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>int f(x) dx = int_a^b f(x) dx</boolean></p>
    <p name="p97"><boolean>int x^2 dx = int x^3 dx</boolean> <boolean symbolicEquality>int x^2 dx = int x^3 dx</boolean> <boolean symbolicEquality simplifyOnCompare>int x^2 dx = int x^3 dx</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>int x^2 dx = int x^3 dx</boolean></p>
    <p name="p98"><boolean>int_a^b f(x) dx = int_c^d f(x) dx</boolean> <boolean symbolicEquality>int_a^b f(x) dx = int_c^d f(x) dx</boolean> <boolean symbolicEquality simplifyOnCompare>int_a^b f(x) dx = int_c^d f(x) dx</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>int_a^b f(x) dx = int_c^d f(x) dx</boolean></p>
    <p name="p99"><boolean>int_a^b x^2 dx = int_a^b x^3 dx</boolean> <boolean symbolicEquality>int_a^b x^2 dx = int_a^b x^3 dx</boolean> <boolean symbolicEquality simplifyOnCompare>int_a^b x^2 dx = int_a^b x^3 dx</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>int_a^b x^2 dx = int_a^b x^3 dx</boolean></p>
expect:
    # each line: equal; as written; simplified first; and expanded too
    showsOf:
        - { name: p78, shows: "true true true true" }
        - { name: p79, shows: "true true true true" }
        - { name: p80, shows: "true true true true" }
        - { name: p81, shows: "true true true true" }
        - { name: p82, shows: "true true true true" }
        - { name: p83, shows: "true true true true" }
        - { name: p84, shows: "true true true true" }
        - { name: p85, shows: "true true true true" }
        - { name: p86, shows: "true false true true" }
        - { name: p87, shows: "true true true true" }
        - { name: p88, shows: "true true true true" }
        - { name: p89, shows: "true true true true" }
        - { name: p90, shows: "true true true true" }
        - { name: p91, shows: "true true true true" }
        - { name: p92, shows: "true true true true" }
        - { name: p93, shows: "true true true true" }
        - { name: p94, shows: "true true true true" }
        - { name: p95, shows: "true false true true" }
        - { name: p96, shows: "false false false false" }
        - { name: p97, shows: "false false false false" }
        - { name: p98, shows: "false false false false" }
        - { name: p99, shows: "false false false false" }
```

```yaml case
name: a tuple equals a vector and an interval, sums and multiples of vectors are worked out, and a vector is no interval
principle: boolean.compare
doenetML: |
    <p name="p40"><boolean><math format="latex">\langle a,b\rangle</math> = (a,b)</boolean> <boolean symbolicEquality><math format="latex">\langle a,b\rangle</math> = (a,b)</boolean> <boolean symbolicEquality simplifyOnCompare><math format="latex">\langle a,b\rangle</math> = (a,b)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math format="latex">\langle a,b\rangle</math> = (a,b)</boolean></p>
    <p name="p41"><boolean><math format="latex">\langle a,b\rangle</math> = <math createVectors>(a,b)</math></boolean> <boolean symbolicEquality><math format="latex">\langle a,b\rangle</math> = <math createVectors>(a,b)</math></boolean> <boolean symbolicEquality simplifyOnCompare><math format="latex">\langle a,b\rangle</math> = <math createVectors>(a,b)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math format="latex">\langle a,b\rangle</math> = <math createVectors>(a,b)</math></boolean></p>
    <p name="p42"><boolean>(a,b) = <math createVectors>(a,b)</math></boolean> <boolean symbolicEquality>(a,b) = <math createVectors>(a,b)</math></boolean> <boolean symbolicEquality simplifyOnCompare>(a,b) = <math createVectors>(a,b)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>(a,b) = <math createVectors>(a,b)</math></boolean></p>
    <p name="p43"><boolean>c <math format="latex">\langle a,b\rangle</math> = (ac,bc)</boolean> <boolean symbolicEquality>c <math format="latex">\langle a,b\rangle</math> = (ac,bc)</boolean> <boolean symbolicEquality simplifyOnCompare>c <math format="latex">\langle a,b\rangle</math> = (ac,bc)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>c <math format="latex">\langle a,b\rangle</math> = (ac,bc)</boolean></p>
    <p name="p44"><boolean><math format="latex">\langle ac,bc\rangle</math> = <math createVectors>c(a,b)</math></boolean> <boolean symbolicEquality><math format="latex">\langle ac,bc\rangle</math> = <math createVectors>c(a,b)</math></boolean> <boolean symbolicEquality simplifyOnCompare><math format="latex">\langle ac,bc\rangle</math> = <math createVectors>c(a,b)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math format="latex">\langle ac,bc\rangle</math> = <math createVectors>c(a,b)</math></boolean></p>
    <p name="p45"><boolean>c(a,b) = <math createVectors>(ac,bc)</math></boolean> <boolean symbolicEquality>c(a,b) = <math createVectors>(ac,bc)</math></boolean> <boolean symbolicEquality simplifyOnCompare>c(a,b) = <math createVectors>(ac,bc)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>c(a,b) = <math createVectors>(ac,bc)</math></boolean></p>
    <p name="p46"><boolean><math format="latex">\langle a,b\rangle</math> + <math createVectors>(c,d)</math> = (a+c,b+d)</boolean> <boolean symbolicEquality><math format="latex">\langle a,b\rangle</math> + <math createVectors>(c,d)</math> = (a+c,b+d)</boolean> <boolean symbolicEquality simplifyOnCompare><math format="latex">\langle a,b\rangle</math> + <math createVectors>(c,d)</math> = (a+c,b+d)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math format="latex">\langle a,b\rangle</math> + <math createVectors>(c,d)</math> = (a+c,b+d)</boolean></p>
    <p name="p47"><boolean><math format="latex">\langle a+c,b+d\rangle</math> = <math createVectors>(a,b)</math> + (c,d)</boolean> <boolean symbolicEquality><math format="latex">\langle a+c,b+d\rangle</math> = <math createVectors>(a,b)</math> + (c,d)</boolean> <boolean symbolicEquality simplifyOnCompare><math format="latex">\langle a+c,b+d\rangle</math> = <math createVectors>(a,b)</math> + (c,d)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math format="latex">\langle a+c,b+d\rangle</math> = <math createVectors>(a,b)</math> + (c,d)</boolean></p>
    <p name="p48"><boolean><math format="latex">\langle a,b\rangle</math> + (c,d) = <math createVectors>(a+c,b+d)</math></boolean> <boolean symbolicEquality><math format="latex">\langle a,b\rangle</math> + (c,d) = <math createVectors>(a+c,b+d)</math></boolean> <boolean symbolicEquality simplifyOnCompare><math format="latex">\langle a,b\rangle</math> + (c,d) = <math createVectors>(a+c,b+d)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math format="latex">\langle a,b\rangle</math> + (c,d) = <math createVectors>(a+c,b+d)</math></boolean></p>
    <p name="p49"><boolean><math format="latex">\langle a,b\rangle</math> = <math createIntervals>(a,b)</math></boolean> <boolean symbolicEquality><math format="latex">\langle a,b\rangle</math> = <math createIntervals>(a,b)</math></boolean> <boolean symbolicEquality simplifyOnCompare><math format="latex">\langle a,b\rangle</math> = <math createIntervals>(a,b)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math format="latex">\langle a,b\rangle</math> = <math createIntervals>(a,b)</math></boolean></p>
    <p name="p50"><boolean><math createVectors>(a,b)</math> = <math createIntervals>(a,b)</math></boolean> <boolean symbolicEquality><math createVectors>(a,b)</math> = <math createIntervals>(a,b)</math></boolean> <boolean symbolicEquality simplifyOnCompare><math createVectors>(a,b)</math> = <math createIntervals>(a,b)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math createVectors>(a,b)</math> = <math createIntervals>(a,b)</math></boolean></p>
    <p name="p116"><boolean><math createIntervals>(1,2) union (3,4)</math> = <math>(1,2) union (3,4)</math></boolean> <boolean symbolicEquality><math createIntervals>(1,2) union (3,4)</math> = <math>(1,2) union (3,4)</math></boolean> <boolean symbolicEquality simplifyOnCompare><math createIntervals>(1,2) union (3,4)</math> = <math>(1,2) union (3,4)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math createIntervals>(1,2) union (3,4)</math> = <math>(1,2) union (3,4)</math></boolean></p>
    <p name="p117"><boolean><math createIntervals>(1,2) union [3,4]</math> = <math>(1,2) union [3,4]</math></boolean> <boolean symbolicEquality><math createIntervals>(1,2) union [3,4]</math> = <math>(1,2) union [3,4]</math></boolean> <boolean symbolicEquality simplifyOnCompare><math createIntervals>(1,2) union [3,4]</math> = <math>(1,2) union [3,4]</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math createIntervals>(1,2) union [3,4]</math> = <math>(1,2) union [3,4]</math></boolean></p>
expect:
    # each line: equal; as written; simplified first; and expanded too
    showsOf:
        - { name: p40, shows: "true true true true" }
        - { name: p41, shows: "true true true true" }
        - { name: p42, shows: "true true true true" }
        - { name: p43, shows: "true false true true" }
        - { name: p44, shows: "true false true true" }
        - { name: p45, shows: "true false true true" }
        - { name: p46, shows: "true false true true" }
        - { name: p47, shows: "true false true true" }
        - { name: p48, shows: "true false true true" }
        - { name: p49, shows: "false false false false" }
        - { name: p50, shows: "false false false false" }
        - { name: p116, shows: "true true true true" }
        - { name: p117, shows: "true true true true" }
```

```yaml case
name: matrices are added and multiplied when they are simplified
principle: boolean.compare
doenetML: |
    <p name="p51"><boolean><math><matrix><row>a b</row><row>c d</row></matrix>n</math> = <math><matrix><row>an bn</row><row>cn dn</row></matrix></math></boolean> <boolean symbolicEquality><math><matrix><row>a b</row><row>c d</row></matrix>n</math> = <math><matrix><row>an bn</row><row>cn dn</row></matrix></math></boolean> <boolean symbolicEquality simplifyOnCompare><math><matrix><row>a b</row><row>c d</row></matrix>n</math> = <math><matrix><row>an bn</row><row>cn dn</row></matrix></math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math><matrix><row>a b</row><row>c d</row></matrix>n</math> = <math><matrix><row>an bn</row><row>cn dn</row></matrix></math></boolean></p>
    <p name="p52"><boolean><math><matrix><row>a b</row><row>c d</row></matrix> + <matrix><row>w x</row><row>y z</row></matrix></math> = <math><matrix><row>a+w b+x</row><row>c+y d+z</row></matrix></math></boolean> <boolean symbolicEquality><math><matrix><row>a b</row><row>c d</row></matrix> + <matrix><row>w x</row><row>y z</row></matrix></math> = <math><matrix><row>a+w b+x</row><row>c+y d+z</row></matrix></math></boolean> <boolean symbolicEquality simplifyOnCompare><math><matrix><row>a b</row><row>c d</row></matrix> + <matrix><row>w x</row><row>y z</row></matrix></math> = <math><matrix><row>a+w b+x</row><row>c+y d+z</row></matrix></math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math><matrix><row>a b</row><row>c d</row></matrix> + <matrix><row>w x</row><row>y z</row></matrix></math> = <math><matrix><row>a+w b+x</row><row>c+y d+z</row></matrix></math></boolean></p>
expect:
    # each line: equal; as written; simplified first; and expanded too
    showsOf:
        - { name: p51, shows: "true false true true" }
        - { name: p52, shows: "true false true true" }
```

```yaml case
name: angles and line segments are the same named from either end
principle: boolean.compare
doenetML: |
    <p name="p53"><boolean>angle ABC = angle CBA</boolean> <boolean symbolicEquality>angle ABC = angle CBA</boolean> <boolean symbolicEquality simplifyOnCompare>angle ABC = angle CBA</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>angle ABC = angle CBA</boolean></p>
    <p name="p54"><boolean>angle(A,B,C) = angle(C,B,A)</boolean> <boolean symbolicEquality>angle(A,B,C) = angle(C,B,A)</boolean> <boolean symbolicEquality simplifyOnCompare>angle(A,B,C) = angle(C,B,A)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>angle(A,B,C) = angle(C,B,A)</boolean></p>
    <p name="p55"><boolean>angle A'B'C' = angle C'B'A'</boolean> <boolean symbolicEquality>angle A'B'C' = angle C'B'A'</boolean> <boolean symbolicEquality simplifyOnCompare>angle A'B'C' = angle C'B'A'</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>angle A'B'C' = angle C'B'A'</boolean></p>
    <p name="p56"><boolean>angle ABC = angle(A,B,C)</boolean> <boolean symbolicEquality>angle ABC = angle(A,B,C)</boolean> <boolean symbolicEquality simplifyOnCompare>angle ABC = angle(A,B,C)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>angle ABC = angle(A,B,C)</boolean></p>
    <p name="p57"><boolean><math>angle ABC</math> = <math>angle(A,B,C)</math></boolean> <boolean symbolicEquality><math>angle ABC</math> = <math>angle(A,B,C)</math></boolean> <boolean symbolicEquality simplifyOnCompare><math>angle ABC</math> = <math>angle(A,B,C)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>angle ABC</math> = <math>angle(A,B,C)</math></boolean></p>
    <p name="p58"><boolean>angle A'B'C' = angle(A',B',C')</boolean> <boolean symbolicEquality>angle A'B'C' = angle(A',B',C')</boolean> <boolean symbolicEquality simplifyOnCompare>angle A'B'C' = angle(A',B',C')</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>angle A'B'C' = angle(A',B',C')</boolean></p>
    <p name="p59"><boolean>angle A B C = angle(A,B,C)</boolean> <boolean symbolicEquality>angle A B C = angle(A,B,C)</boolean> <boolean symbolicEquality simplifyOnCompare>angle A B C = angle(A,B,C)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>angle A B C = angle(A,B,C)</boolean></p>
    <p name="p60"><boolean>angle ABC = angle ACB</boolean> <boolean symbolicEquality>angle ABC = angle ACB</boolean> <boolean symbolicEquality simplifyOnCompare>angle ABC = angle ACB</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>angle ABC = angle ACB</boolean></p>
    <p name="p61"><boolean>angle ABC = angle A'B'C'</boolean> <boolean symbolicEquality>angle ABC = angle A'B'C'</boolean> <boolean symbolicEquality simplifyOnCompare>angle ABC = angle A'B'C'</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>angle ABC = angle A'B'C'</boolean></p>
    <p name="p62"><boolean>angle(A,B,C) = angle (A,C,B)</boolean> <boolean symbolicEquality>angle(A,B,C) = angle (A,C,B)</boolean> <boolean symbolicEquality simplifyOnCompare>angle(A,B,C) = angle (A,C,B)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>angle(A,B,C) = angle (A,C,B)</boolean></p>
    <p name="p63"><boolean>angle(A,B,C) = angle (A',B',C')</boolean> <boolean symbolicEquality>angle(A,B,C) = angle (A',B',C')</boolean> <boolean symbolicEquality simplifyOnCompare>angle(A,B,C) = angle (A',B',C')</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>angle(A,B,C) = angle (A',B',C')</boolean></p>
    <p name="p105"><boolean>linesegment(A,B) = linesegment(B,A)</boolean> <boolean symbolicEquality>linesegment(A,B) = linesegment(B,A)</boolean> <boolean symbolicEquality simplifyOnCompare>linesegment(A,B) = linesegment(B,A)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>linesegment(A,B) = linesegment(B,A)</boolean></p>
expect:
    # each line: equal; as written; simplified first; and expanded too
    showsOf:
        - { name: p53, shows: "true true true true" }
        - { name: p54, shows: "true true true true" }
        - { name: p55, shows: "true true true true" }
        - { name: p56, shows: "true true true true" }
        - { name: p57, shows: "true true true true" }
        - { name: p58, shows: "true true true true" }
        - { name: p59, shows: "true true true true" }
        - { name: p60, shows: "false false false false" }
        - { name: p61, shows: "false false false false" }
        - { name: p62, shows: "false false false false" }
        - { name: p63, shows: "false false false false" }
        - { name: p105, shows: "true true true true" }
```

```yaml case
name: percents, degrees and dollars are what they stand for, and not the plain number
principle: boolean.compare
doenetML: |
    <p name="p64"><boolean>90 deg = pi/2</boolean> <boolean symbolicEquality>90 deg = pi/2</boolean> <boolean symbolicEquality simplifyOnCompare>90 deg = pi/2</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>90 deg = pi/2</boolean></p>
    <p name="p65"><boolean>50% = 0.5</boolean> <boolean symbolicEquality>50% = 0.5</boolean> <boolean symbolicEquality simplifyOnCompare>50% = 0.5</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>50% = 0.5</boolean></p>
    <p name="p66"><boolean>$5 = $3+$2</boolean> <boolean symbolicEquality>$5 = $3+$2</boolean> <boolean symbolicEquality simplifyOnCompare>$5 = $3+$2</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>$5 = $3+$2</boolean></p>
    <p name="p67"><boolean>90 deg = 360 deg - 270 deg</boolean> <boolean symbolicEquality>90 deg = 360 deg - 270 deg</boolean> <boolean symbolicEquality simplifyOnCompare>90 deg = 360 deg - 270 deg</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>90 deg = 360 deg - 270 deg</boolean></p>
    <p name="p68"><boolean>250% = 50% * 5</boolean> <boolean symbolicEquality>250% = 50% * 5</boolean> <boolean symbolicEquality simplifyOnCompare>250% = 50% * 5</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>250% = 50% * 5</boolean></p>
    <p name="p69"><boolean>$3 = $12 / 4</boolean> <boolean symbolicEquality>$3 = $12 / 4</boolean> <boolean symbolicEquality simplifyOnCompare>$3 = $12 / 4</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>$3 = $12 / 4</boolean></p>
    <p name="p70"><boolean>sin(45 deg) = 1/sqrt(2)</boolean> <boolean symbolicEquality>sin(45 deg) = 1/sqrt(2)</boolean> <boolean symbolicEquality simplifyOnCompare>sin(45 deg) = 1/sqrt(2)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>sin(45 deg) = 1/sqrt(2)</boolean></p>
    <p name="p71"><boolean>x% = x/100</boolean> <boolean symbolicEquality>x% = x/100</boolean> <boolean symbolicEquality simplifyOnCompare>x% = x/100</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>x% = x/100</boolean></p>
    <p name="p72"><boolean>x deg = pi x/180</boolean> <boolean symbolicEquality>x deg = pi x/180</boolean> <boolean symbolicEquality simplifyOnCompare>x deg = pi x/180</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>x deg = pi x/180</boolean></p>
    <p name="p73"><boolean>(3x)% = x% 3</boolean> <boolean symbolicEquality>(3x)% = x% 3</boolean> <boolean symbolicEquality simplifyOnCompare>(3x)% = x% 3</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>(3x)% = x% 3</boolean></p>
    <p name="p74"><boolean>90 deg = 90</boolean> <boolean symbolicEquality>90 deg = 90</boolean> <boolean symbolicEquality simplifyOnCompare>90 deg = 90</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>90 deg = 90</boolean></p>
    <p name="p75"><boolean>50% = 50</boolean> <boolean symbolicEquality>50% = 50</boolean> <boolean symbolicEquality simplifyOnCompare>50% = 50</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>50% = 50</boolean></p>
    <p name="p76"><boolean>360 deg = 0 deg</boolean> <boolean symbolicEquality>360 deg = 0 deg</boolean> <boolean symbolicEquality simplifyOnCompare>360 deg = 0 deg</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>360 deg = 0 deg</boolean></p>
    <p name="p77"><boolean>$5 = 5</boolean> <boolean symbolicEquality>$5 = 5</boolean> <boolean symbolicEquality simplifyOnCompare>$5 = 5</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>$5 = 5</boolean></p>
expect:
    # each line: equal; as written; simplified first; and expanded too
    showsOf:
        - { name: p64, shows: "true false false false" }
        - { name: p65, shows: "true false false false" }
        - { name: p66, shows: "true false true true" }
        - { name: p67, shows: "true false true true" }
        - { name: p68, shows: "true false true true" }
        - { name: p69, shows: "true false true true" }
        - { name: p70, shows: "true false false false" }
        - { name: p71, shows: "true false false false" }
        - { name: p72, shows: "true false false false" }
        - { name: p73, shows: "true false true true" }
        - { name: p74, shows: "false false false false" }
        - { name: p75, shows: "false false false false" }
        - { name: p76, shows: "false false false false" }
        - { name: p77, shows: "false false false false" }
```

```yaml case
name: an inverse function by either of its names, and a power of a function written on its name
principle: boolean.compare
doenetML: |
    <p name="p0"><boolean>sin^(-1)(x) = arcsin(x)</boolean> <boolean symbolicEquality>sin^(-1)(x) = arcsin(x)</boolean> <boolean symbolicEquality simplifyOnCompare>sin^(-1)(x) = arcsin(x)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>sin^(-1)(x) = arcsin(x)</boolean></p>
    <p name="p1"><boolean>sin^(-1)(x) = asin(x)</boolean> <boolean symbolicEquality>sin^(-1)(x) = asin(x)</boolean> <boolean symbolicEquality simplifyOnCompare>sin^(-1)(x) = asin(x)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>sin^(-1)(x) = asin(x)</boolean></p>
    <p name="p2"><boolean>sin^(-1)(1) = pi/2</boolean> <boolean symbolicEquality>sin^(-1)(1) = pi/2</boolean> <boolean symbolicEquality simplifyOnCompare>sin^(-1)(1) = pi/2</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>sin^(-1)(1) = pi/2</boolean></p>
    <p name="p3"><boolean>cos^(-1)(x) = arccos(x)</boolean> <boolean symbolicEquality>cos^(-1)(x) = arccos(x)</boolean> <boolean symbolicEquality simplifyOnCompare>cos^(-1)(x) = arccos(x)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>cos^(-1)(x) = arccos(x)</boolean></p>
    <p name="p4"><boolean>cos^(-1)(x) = acos(x)</boolean> <boolean symbolicEquality>cos^(-1)(x) = acos(x)</boolean> <boolean symbolicEquality simplifyOnCompare>cos^(-1)(x) = acos(x)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>cos^(-1)(x) = acos(x)</boolean></p>
    <p name="p5"><boolean>cos^(-1)(1) = 0</boolean> <boolean symbolicEquality>cos^(-1)(1) = 0</boolean> <boolean symbolicEquality simplifyOnCompare>cos^(-1)(1) = 0</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>cos^(-1)(1) = 0</boolean></p>
    <p name="p6"><boolean>tan^(-1)(x) = arctan(x)</boolean> <boolean symbolicEquality>tan^(-1)(x) = arctan(x)</boolean> <boolean symbolicEquality simplifyOnCompare>tan^(-1)(x) = arctan(x)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>tan^(-1)(x) = arctan(x)</boolean></p>
    <p name="p7"><boolean>tan^(-1)(x) = atan(x)</boolean> <boolean symbolicEquality>tan^(-1)(x) = atan(x)</boolean> <boolean symbolicEquality simplifyOnCompare>tan^(-1)(x) = atan(x)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>tan^(-1)(x) = atan(x)</boolean></p>
    <p name="p8"><boolean>tan^(-1)(1) = pi/4</boolean> <boolean symbolicEquality>tan^(-1)(1) = pi/4</boolean> <boolean symbolicEquality simplifyOnCompare>tan^(-1)(1) = pi/4</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>tan^(-1)(1) = pi/4</boolean></p>
    <p name="p9"><boolean>sin^(-1)(x) = sin(x)^(-1)</boolean> <boolean symbolicEquality>sin^(-1)(x) = sin(x)^(-1)</boolean> <boolean symbolicEquality simplifyOnCompare>sin^(-1)(x) = sin(x)^(-1)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>sin^(-1)(x) = sin(x)^(-1)</boolean></p>
    <p name="p10"><boolean>cos^(-1)(x) = cos(x)^(-1)</boolean> <boolean symbolicEquality>cos^(-1)(x) = cos(x)^(-1)</boolean> <boolean symbolicEquality simplifyOnCompare>cos^(-1)(x) = cos(x)^(-1)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>cos^(-1)(x) = cos(x)^(-1)</boolean></p>
    <p name="p11"><boolean>tan^(-1)(x) = tan(x)^(-1)</boolean> <boolean symbolicEquality>tan^(-1)(x) = tan(x)^(-1)</boolean> <boolean symbolicEquality simplifyOnCompare>tan^(-1)(x) = tan(x)^(-1)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>tan^(-1)(x) = tan(x)^(-1)</boolean></p>
    <p name="p12"><boolean>sin^2(x) = sin(x)^2</boolean> <boolean symbolicEquality>sin^2(x) = sin(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare>sin^2(x) = sin(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>sin^2(x) = sin(x)^2</boolean></p>
    <p name="p13"><boolean>sin^n(x) = sin(x)^n</boolean> <boolean symbolicEquality>sin^n(x) = sin(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare>sin^n(x) = sin(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>sin^n(x) = sin(x)^n</boolean></p>
    <p name="p14"><boolean>cos^2(x) = cos(x)^2</boolean> <boolean symbolicEquality>cos^2(x) = cos(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare>cos^2(x) = cos(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>cos^2(x) = cos(x)^2</boolean></p>
    <p name="p15"><boolean>cos^n(x) = cos(x)^n</boolean> <boolean symbolicEquality>cos^n(x) = cos(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare>cos^n(x) = cos(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>cos^n(x) = cos(x)^n</boolean></p>
    <p name="p16"><boolean>tan^2(x) = tan(x)^2</boolean> <boolean symbolicEquality>tan^2(x) = tan(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare>tan^2(x) = tan(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>tan^2(x) = tan(x)^2</boolean></p>
    <p name="p17"><boolean>tan^n(x) = tan(x)^n</boolean> <boolean symbolicEquality>tan^n(x) = tan(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare>tan^n(x) = tan(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>tan^n(x) = tan(x)^n</boolean></p>
    <p name="p18"><boolean>cos^2(x) = cos(x)^2</boolean> <boolean symbolicEquality>cos^2(x) = cos(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare>cos^2(x) = cos(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>cos^2(x) = cos(x)^2</boolean></p>
    <p name="p19"><boolean>cos^n(x) = cos(x)^n</boolean> <boolean symbolicEquality>cos^n(x) = cos(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare>cos^n(x) = cos(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>cos^n(x) = cos(x)^n</boolean></p>
    <p name="p20"><boolean>sec^2(x) = sec(x)^2</boolean> <boolean symbolicEquality>sec^2(x) = sec(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare>sec^2(x) = sec(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>sec^2(x) = sec(x)^2</boolean></p>
    <p name="p21"><boolean>sec^n(x) = sec(x)^n</boolean> <boolean symbolicEquality>sec^n(x) = sec(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare>sec^n(x) = sec(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>sec^n(x) = sec(x)^n</boolean></p>
    <p name="p22"><boolean>cot^2(x) = cot(x)^2</boolean> <boolean symbolicEquality>cot^2(x) = cot(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare>cot^2(x) = cot(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>cot^2(x) = cot(x)^2</boolean></p>
    <p name="p23"><boolean>cot^n(x) = cot(x)^n</boolean> <boolean symbolicEquality>cot^n(x) = cot(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare>cot^n(x) = cot(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>cot^n(x) = cot(x)^n</boolean></p>
    <p name="p24"><boolean>log^2(x) = log(x)^2</boolean> <boolean symbolicEquality>log^2(x) = log(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare>log^2(x) = log(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>log^2(x) = log(x)^2</boolean></p>
    <p name="p25"><boolean>log^n(x) = log(x)^n</boolean> <boolean symbolicEquality>log^n(x) = log(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare>log^n(x) = log(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>log^n(x) = log(x)^n</boolean></p>
    <p name="p26"><boolean>ln^2(x) = ln(x)^2</boolean> <boolean symbolicEquality>ln^2(x) = ln(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare>ln^2(x) = ln(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>ln^2(x) = ln(x)^2</boolean></p>
    <p name="p27"><boolean>ln^n(x) = ln(x)^n</boolean> <boolean symbolicEquality>ln^n(x) = ln(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare>ln^n(x) = ln(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>ln^n(x) = ln(x)^n</boolean></p>
    <p name="p28"><boolean>f^2(x) = f(x)^2</boolean> <boolean symbolicEquality>f^2(x) = f(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare>f^2(x) = f(x)^2</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>f^2(x) = f(x)^2</boolean></p>
    <p name="p29"><boolean>f^n(x) = f(x)^n</boolean> <boolean symbolicEquality>f^n(x) = f(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare>f^n(x) = f(x)^n</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>f^n(x) = f(x)^n</boolean></p>
expect:
    # each line: equal; as written; simplified first; and expanded too
    showsOf:
        - { name: p0, shows: "true true true true" }
        - { name: p1, shows: "true true true true" }
        - { name: p2, shows: "true false true true" }
        - { name: p3, shows: "true true true true" }
        - { name: p4, shows: "true true true true" }
        - { name: p5, shows: "true false true true" }
        - { name: p6, shows: "true true true true" }
        - { name: p7, shows: "true true true true" }
        - { name: p8, shows: "true false true true" }
        - { name: p9, shows: "false false false false" }
        - { name: p10, shows: "false false false false" }
        - { name: p11, shows: "false false false false" }
        - { name: p12, shows: "true true true true" }
        - { name: p13, shows: "true true true true" }
        - { name: p14, shows: "true true true true" }
        - { name: p15, shows: "true true true true" }
        - { name: p16, shows: "true true true true" }
        - { name: p17, shows: "true true true true" }
        - { name: p18, shows: "true true true true" }
        - { name: p19, shows: "true true true true" }
        - { name: p20, shows: "true true true true" }
        - { name: p21, shows: "true true true true" }
        - { name: p22, shows: "true true true true" }
        - { name: p23, shows: "true true true true" }
        - { name: p24, shows: "true true true true" }
        - { name: p25, shows: "true true true true" }
        - { name: p26, shows: "true true true true" }
        - { name: p27, shows: "true true true true" }
        - { name: p28, shows: "false false false false" }
        - { name: p29, shows: "false false false false" }
```

```yaml case
name: logarithms and counts of choices are worked out when they are simplified
principle: boolean.compare
doenetML: |
    <p name="p30"><boolean>log(e^3) = 3</boolean> <boolean symbolicEquality>log(e^3) = 3</boolean> <boolean symbolicEquality simplifyOnCompare>log(e^3) = 3</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>log(e^3) = 3</boolean></p>
    <p name="p31"><boolean>ln(e^3) = 3</boolean> <boolean symbolicEquality>ln(e^3) = 3</boolean> <boolean symbolicEquality simplifyOnCompare>ln(e^3) = 3</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>ln(e^3) = 3</boolean></p>
    <p name="p32"><boolean>log10(10^3) = 3</boolean> <boolean symbolicEquality>log10(10^3) = 3</boolean> <boolean symbolicEquality simplifyOnCompare>log10(10^3) = 3</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>log10(10^3) = 3</boolean></p>
    <p name="p33"><boolean>log_10(10^3) = 3</boolean> <boolean symbolicEquality>log_10(10^3) = 3</boolean> <boolean symbolicEquality simplifyOnCompare>log_10(10^3) = 3</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>log_10(10^3) = 3</boolean></p>
    <p name="p34"><boolean>log_2(2^3) = 3</boolean> <boolean symbolicEquality>log_2(2^3) = 3</boolean> <boolean symbolicEquality simplifyOnCompare>log_2(2^3) = 3</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>log_2(2^3) = 3</boolean></p>
    <p name="p35"><boolean>log_7(7^3) = 3</boolean> <boolean symbolicEquality>log_7(7^3) = 3</boolean> <boolean symbolicEquality simplifyOnCompare>log_7(7^3) = 3</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>log_7(7^3) = 3</boolean></p>
    <p name="p36"><boolean>nCr(5,3) = 10</boolean> <boolean symbolicEquality>nCr(5,3) = 10</boolean> <boolean symbolicEquality simplifyOnCompare>nCr(5,3) = 10</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>nCr(5,3) = 10</boolean></p>
    <p name="p37"><boolean>nPr(5,3) = 60</boolean> <boolean symbolicEquality>nPr(5,3) = 60</boolean> <boolean symbolicEquality simplifyOnCompare>nPr(5,3) = 60</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>nPr(5,3) = 60</boolean></p>
    <p name="p38"><boolean>binom(5,3) = 10</boolean> <boolean symbolicEquality>binom(5,3) = 10</boolean> <boolean symbolicEquality simplifyOnCompare>binom(5,3) = 10</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>binom(5,3) = 10</boolean></p>
    <p name="p39"><boolean>binom(m,n) = nCr(m,n)</boolean> <boolean symbolicEquality>binom(m,n) = nCr(m,n)</boolean> <boolean symbolicEquality simplifyOnCompare>binom(m,n) = nCr(m,n)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>binom(m,n) = nCr(m,n)</boolean></p>
    <p name="p126"><boolean>log_b(a) = log(a)/log(b)</boolean> <boolean symbolicEquality>log_b(a) = log(a)/log(b)</boolean> <boolean symbolicEquality simplifyOnCompare>log_b(a) = log(a)/log(b)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>log_b(a) = log(a)/log(b)</boolean></p>
expect:
    # each line: equal; as written; simplified first; and expanded too
    showsOf:
        - { name: p30, shows: "true false true true" }
        - { name: p31, shows: "true false true true" }
        - { name: p32, shows: "true false true true" }
        - { name: p33, shows: "true false true true" }
        - { name: p34, shows: "true false true true" }
        - { name: p35, shows: "true false true true" }
        - { name: p36, shows: "true false true true" }
        - { name: p37, shows: "true false true true" }
        - { name: p38, shows: "true false true true" }
        - { name: p39, shows: "true true true true" }
        - { name: p126, shows: "true false true true" }
```

```yaml case
name: vectors with an arrow, statements with exists, forall, union and intersect, and a not
principle: boolean.compare
doenetML: |
    <p name="p100"><boolean>vec(x) = vec x</boolean> <boolean symbolicEquality>vec(x) = vec x</boolean> <boolean symbolicEquality simplifyOnCompare>vec(x) = vec x</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>vec(x) = vec x</boolean></p>
    <p name="p101"><boolean>vec(x) + vec(x) = 2vec(x)</boolean> <boolean symbolicEquality>vec(x) + vec(x) = 2vec(x)</boolean> <boolean symbolicEquality simplifyOnCompare>vec(x) + vec(x) = 2vec(x)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>vec(x) + vec(x) = 2vec(x)</boolean></p>
    <p name="p102"><boolean>vec(x) = x</boolean> <boolean symbolicEquality>vec(x) = x</boolean> <boolean symbolicEquality simplifyOnCompare>vec(x) = x</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>vec(x) = x</boolean></p>
    <p name="p103"><boolean>vec(xy) = vec(x)vec(y)</boolean> <boolean symbolicEquality>vec(xy) = vec(x)vec(y)</boolean> <boolean symbolicEquality simplifyOnCompare>vec(xy) = vec(x)vec(y)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>vec(xy) = vec(x)vec(y)</boolean></p>
    <p name="p104"><boolean>vec(2x) = 2vec(x)</boolean> <boolean symbolicEquality>vec(2x) = 2vec(x)</boolean> <boolean symbolicEquality simplifyOnCompare>vec(2x) = 2vec(x)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>vec(2x) = 2vec(x)</boolean></p>
    <p name="p106"><boolean><math>exists x elementof A union B</math> = <math>exists x elementof B union A</math></boolean> <boolean symbolicEquality><math>exists x elementof A union B</math> = <math>exists x elementof B union A</math></boolean> <boolean symbolicEquality simplifyOnCompare><math>exists x elementof A union B</math> = <math>exists x elementof B union A</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>exists x elementof A union B</math> = <math>exists x elementof B union A</math></boolean></p>
    <p name="p107"><boolean><math format="latex">\exists x \in A \cup B</math> = <math format="latex">\exists x \in B \cup A</math></boolean> <boolean symbolicEquality><math format="latex">\exists x \in A \cup B</math> = <math format="latex">\exists x \in B \cup A</math></boolean> <boolean symbolicEquality simplifyOnCompare><math format="latex">\exists x \in A \cup B</math> = <math format="latex">\exists x \in B \cup A</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math format="latex">\exists x \in A \cup B</math> = <math format="latex">\exists x \in B \cup A</math></boolean></p>
    <p name="p108"><boolean><math>forall x elementof A intersect B</math> = <math>forall x elementof B intersect A</math></boolean> <boolean symbolicEquality><math>forall x elementof A intersect B</math> = <math>forall x elementof B intersect A</math></boolean> <boolean symbolicEquality simplifyOnCompare><math>forall x elementof A intersect B</math> = <math>forall x elementof B intersect A</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>forall x elementof A intersect B</math> = <math>forall x elementof B intersect A</math></boolean></p>
    <p name="p109"><boolean><math format="latex">\forall x \in A \cap B</math> = <math format="latex">\forall x \in B \cap A</math></boolean> <boolean symbolicEquality><math format="latex">\forall x \in A \cap B</math> = <math format="latex">\forall x \in B \cap A</math></boolean> <boolean symbolicEquality simplifyOnCompare><math format="latex">\forall x \in A \cap B</math> = <math format="latex">\forall x \in B \cap A</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math format="latex">\forall x \in A \cap B</math> = <math format="latex">\forall x \in B \cap A</math></boolean></p>
    <p name="p118"><boolean><math>not a = b</math> = <math>not (a = b)</math></boolean> <boolean symbolicEquality><math>not a = b</math> = <math>not (a = b)</math></boolean> <boolean symbolicEquality simplifyOnCompare><math>not a = b</math> = <math>not (a = b)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>not a = b</math> = <math>not (a = b)</math></boolean></p>
    <p name="p119"><boolean><math>not a = b</math> = <math>(not a) = b</math></boolean> <boolean symbolicEquality><math>not a = b</math> = <math>(not a) = b</math></boolean> <boolean symbolicEquality simplifyOnCompare><math>not a = b</math> = <math>(not a) = b</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>not a = b</math> = <math>(not a) = b</math></boolean></p>
    <p name="p120"><boolean><math>a = not b</math> = <math>a = (not b)</math></boolean> <boolean symbolicEquality><math>a = not b</math> = <math>a = (not b)</math></boolean> <boolean symbolicEquality simplifyOnCompare><math>a = not b</math> = <math>a = (not b)</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>a = not b</math> = <math>a = (not b)</math></boolean></p>
    <p name="p127"><boolean>vec(x)*vec(x)vec(y)/(vec(x)*vec(x)) = vec(y)</boolean> <boolean symbolicEquality>vec(x)*vec(x)vec(y)/(vec(x)*vec(x)) = vec(y)</boolean> <boolean symbolicEquality simplifyOnCompare>vec(x)*vec(x)vec(y)/(vec(x)*vec(x)) = vec(y)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>vec(x)*vec(x)vec(y)/(vec(x)*vec(x)) = vec(y)</boolean></p>
expect:
    # each line: equal; as written; simplified first; and expanded too
    showsOf:
        - { name: p100, shows: "true true true true" }
        - { name: p101, shows: "true false true true" }
        - { name: p102, shows: "false false false false" }
        - { name: p103, shows: "false false false false" }
        - { name: p104, shows: "false false false false" }
        - { name: p106, shows: "true false true true" }
        - { name: p107, shows: "true false true true" }
        - { name: p108, shows: "true false true true" }
        - { name: p109, shows: "true false true true" }
        - { name: p118, shows: "true true true true" }
        - { name: p119, shows: "false false false false" }
        - { name: p120, shows: "true true true true" }
        - { name: p127, shows: "true false true true" }
```

```yaml case
name: exponentials that differ by a constant, however small, are not equal, alone, in a tuple or in an equation
principle: boolean.compare
doenetML: |
    <p name="p110"><boolean>e^(10x) = e^(10x)+C</boolean> <boolean symbolicEquality>e^(10x) = e^(10x)+C</boolean> <boolean symbolicEquality simplifyOnCompare>e^(10x) = e^(10x)+C</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>e^(10x) = e^(10x)+C</boolean></p>
    <p name="p111"><boolean>e^(10x) = e^(10x)+0.0000001</boolean> <boolean symbolicEquality>e^(10x) = e^(10x)+0.0000001</boolean> <boolean symbolicEquality simplifyOnCompare>e^(10x) = e^(10x)+0.0000001</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>e^(10x) = e^(10x)+0.0000001</boolean></p>
    <p name="p112"><boolean>(e^(10x),1) = (e^(10x)+C,1)</boolean> <boolean symbolicEquality>(e^(10x),1) = (e^(10x)+C,1)</boolean> <boolean symbolicEquality simplifyOnCompare>(e^(10x),1) = (e^(10x)+C,1)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>(e^(10x),1) = (e^(10x)+C,1)</boolean></p>
    <p name="p113"><boolean>(e^(10x),1) = (e^(10x)+0.0000001,1)</boolean> <boolean symbolicEquality>(e^(10x),1) = (e^(10x)+0.0000001,1)</boolean> <boolean symbolicEquality simplifyOnCompare>(e^(10x),1) = (e^(10x)+0.0000001,1)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>(e^(10x),1) = (e^(10x)+0.0000001,1)</boolean></p>
    <p name="p114"><boolean>e^(10x)=0 = e^(10x)+C=0</boolean> <boolean symbolicEquality>e^(10x)=0 = e^(10x)+C=0</boolean> <boolean symbolicEquality simplifyOnCompare>e^(10x)=0 = e^(10x)+C=0</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>e^(10x)=0 = e^(10x)+C=0</boolean></p>
    <p name="p115"><boolean>e^(10x)=0 = e^(10x)+0.0000001=0</boolean> <boolean symbolicEquality>e^(10x)=0 = e^(10x)+0.0000001=0</boolean> <boolean symbolicEquality simplifyOnCompare>e^(10x)=0 = e^(10x)+0.0000001=0</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>e^(10x)=0 = e^(10x)+0.0000001=0</boolean></p>
expect:
    # each line: equal; as written; simplified first; and expanded too
    showsOf:
        - { name: p110, shows: "false false false false" }
        - { name: p111, shows: "false false false false" }
        - { name: p112, shows: "false false false false" }
        - { name: p113, shows: "false false false false" }
        - { name: p114, shows: "false false false false" }
        - { name: p115, shows: "false false false false" }
```

```yaml case
name: a product, a complex number and a plus or minus sign
principle: boolean.compare
doenetML: |
    <p name="p121"><boolean><math>pi((y+2)(y-1))^2</math> = <math>pi(y+2)^2(y-1)^2</math></boolean> <boolean symbolicEquality><math>pi((y+2)(y-1))^2</math> = <math>pi(y+2)^2(y-1)^2</math></boolean> <boolean symbolicEquality simplifyOnCompare><math>pi((y+2)(y-1))^2</math> = <math>pi(y+2)^2(y-1)^2</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>pi((y+2)(y-1))^2</math> = <math>pi(y+2)^2(y-1)^2</math></boolean></p>
    <p name="p122"><boolean><math>3/4 - 1/2i</math> = <math>3/4 + (-1)/2i</math></boolean> <boolean symbolicEquality><math>3/4 - 1/2i</math> = <math>3/4 + (-1)/2i</math></boolean> <boolean symbolicEquality simplifyOnCompare><math>3/4 - 1/2i</math> = <math>3/4 + (-1)/2i</math></boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math>3/4 - 1/2i</math> = <math>3/4 + (-1)/2i</math></boolean></p>
    <p name="p123"><boolean><math format="latex">\pm \sqrt{x}</math> = ±sqrt(x)</boolean> <boolean symbolicEquality><math format="latex">\pm \sqrt{x}</math> = ±sqrt(x)</boolean> <boolean symbolicEquality simplifyOnCompare><math format="latex">\pm \sqrt{x}</math> = ±sqrt(x)</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare><math format="latex">\pm \sqrt{x}</math> = ±sqrt(x)</boolean></p>
    <p name="p124"><boolean>x ± y = ± y + x</boolean> <boolean symbolicEquality>x ± y = ± y + x</boolean> <boolean symbolicEquality simplifyOnCompare>x ± y = ± y + x</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>x ± y = ± y + x</boolean></p>
    <p name="p125"><boolean>a ± b = a + b</boolean> <boolean symbolicEquality>a ± b = a + b</boolean> <boolean symbolicEquality simplifyOnCompare>a ± b = a + b</boolean> <boolean symbolicEquality simplifyOnCompare expandOnCompare>a ± b = a + b</boolean></p>
expect:
    # each line: equal; as written; simplified first; and expanded too
    showsOf:
        - { name: p121, shows: "true false true true" }
        - { name: p122, shows: "true true true true" }
        - { name: p123, shows: "true true true true" }
        - { name: p124, shows: "true false true true" }
        - { name: p125, shows: "false false false false" }
```

```yaml case
name: simplifyOnCompare compares a math with its simplified copy
doenetML: |
    <p><boolean simplifyOnCompare symbolicEquality><math>-5e^(-t)</math> = <math simplify>-5e^(-t)</math></boolean>|<boolean simplifyOnCompare symbolicEquality><math name="orig">-5e^(-t)</math> = <math extend="$orig.value" simplify/></boolean>|<boolean symbolicEquality><math>-5e^(-t)</math> = <math simplify>-5e^(-t)</math></boolean></p>
expect: { shows: "true|true|false" }
```

```yaml case
name: under symbolicEquality a reference is its value written there, signs included
doenetML: |
    <setup><math name="p5">5</math><math name="p5x">5x</math><math name="n5">-5</math><math name="n5b">-$p5</math><math name="nn5">-$n5</math><math name="nn5b">-$n5b</math><math name="n5x">-5x</math><math name="n5xb">-$p5x</math><math name="n5xc">$n5 x</math><math name="n5xd">$n5b x</math><math name="nn5x">-$n5x</math><math name="nn5xb">-$n5xb</math><math name="nn5xc">-$n5xc</math><math name="nn5xd">-$n5xd</math></setup>
    <p><boolean symbolicEquality>$n5 = -5</boolean>|<boolean symbolicEquality>$n5b = -5</boolean>|<boolean symbolicEquality>$n5 = $n5b</boolean>|<boolean symbolicEquality>$nn5 = $nn5b</boolean>|<boolean symbolicEquality>$n5xb = -5x</boolean>|<boolean symbolicEquality>$n5xc = -5x</boolean>|<boolean symbolicEquality>7-$p5-$p5x = 7-5-5x</boolean>|<boolean symbolicEquality>7+$n5+$n5x = 7-5-5x</boolean></p>
    <p><boolean symbolicEquality>$n5x = -5x</boolean>|<boolean symbolicEquality>$n5xd = -5x</boolean>|<boolean symbolicEquality>$n5xb = $n5x</boolean>|<boolean symbolicEquality>$n5xc = $n5x</boolean>|<boolean symbolicEquality>$n5xd = $n5x</boolean>|<boolean symbolicEquality>$n5xc = $n5xb</boolean>|<boolean symbolicEquality>$n5xd = $n5xb</boolean>|<boolean symbolicEquality>$n5xd = $n5xc</boolean></p>
    <p><boolean symbolicEquality>$nn5 = 5</boolean>|<boolean symbolicEquality>$nn5 = $p5</boolean>|<boolean symbolicEquality>$nn5x = 5x</boolean>|<boolean symbolicEquality>$nn5xc = 5x</boolean>|<boolean symbolicEquality>7-$n5-$n5x = 7+5+5x</boolean>|<boolean symbolicEquality>7-$p5x-$p5 = 7-5-5x</boolean></p>
    <p><boolean symbolicEquality>$nn5b = $p5</boolean>|<boolean symbolicEquality>$nn5b = 5</boolean>|<boolean symbolicEquality>$nn5x = $p5x</boolean>|<boolean symbolicEquality>$nn5xb = $p5x</boolean>|<boolean symbolicEquality>$nn5xc = $p5x</boolean>|<boolean symbolicEquality>$nn5xd = $p5x</boolean>|<boolean symbolicEquality>$nn5xb = 5x</boolean>|<boolean symbolicEquality>$nn5xd = 5x</boolean>|<boolean symbolicEquality>7+$n5x+$n5 = 7-5-5x</boolean></p>
expect: { shows: "true|true|true|true|true|true|true|true true|true|true|true|true|true|true|true false|false|false|false|false|false false|false|false|false|false|false|false|false|false" }
```

```yaml case
name: simplifyOnCompare or expandOnCompare without symbolicEquality changes nothing, with a warning at each, and with it has none
principle: DIAGNOSTICS-2.8
doenetML: |
    <p><boolean simplifyOnCompare="numbers">x+x=2x</boolean> <boolean expandOnCompare="true">x+x=2x</boolean> <boolean symbolicEquality expandOnCompare="true" simplifyOnCompare="full">x+x=2x</boolean></p>
expect:
    shows: "true true true"
    diagnostics:
        - { level: warning, marks: 'simplifyOnCompare="numbers"' }
        - { level: warning, marks: 'expandOnCompare="true"' }
expectedFailures:
    js:
        ref: "#3752"
        reason: "the warning is at the whole tag"
        fails:
            - 'after the load: no warning at "simplifyOnCompare=\"numbers\""'
            - 'after the load: no warning at "expandOnCompare=\"true\""'
            - 'after the load: unexpected warning doenet-w0071 at "<boolean simplifyOnCompare=\"numbers\">x+x=2x</boolean>"'
            - 'after the load: unexpected warning doenet-w0071 at "<boolean expandOnCompare=\"true\">x+x=2x</boolean>"'
```

### boolean.case-insensitive: `caseInsensitiveMatch` ignores letter case

**Statement.** With `caseInsensitiveMatch`, a comparison ignores letter case: in maths, a symbol
matches the same letter in the other case (`a/B = A/b`, and `2x` is an element of `{x+X, y/2}`), and
in texts, a letter matches it in either case. Without it, case counts.

```yaml case
name: caseInsensitiveMatch ignores letter case in maths and texts
doenetML: |
    <p><boolean>a/B = A/b</boolean>|<boolean caseInsensitiveMatch>a/B = A/b</boolean>|<boolean><math>a/B</math> = <math>A/b</math></boolean>|<boolean caseInsensitiveMatch><math>a/B</math> = <math>A/b</math></boolean>|<boolean><text>one Word</text> = <text>One word</text></boolean>|<boolean caseInsensitiveMatch><text>one Word</text> = <text>One word</text></boolean>|<boolean>2x elementof {x+X, y/2}</boolean>|<boolean caseInsensitiveMatch>2x elementof {x+X, y/2}</boolean></p>
expect: { shows: "false|true|false|true|false|true|false|true" }
```

### boolean.match-blanks: `matchBlanks` lets a blank match a blank

**Statement.** With `matchBlanks`, a blank matches a blank in the same place: two wholly blank
values are equal, and so are two maths with the same blanks in the same places (`＿/a` and `＿/a`),
typed into inputs or written: empty brackets (`() = ()`, `2+() = 2+()`) and an operator with nothing
on one side (`/a = /a`, which still warns: boolean.written-blanks). Without it, a blank equals
nothing, itself included (VALUES-1.3). It works with `symbolicEquality` too.

```yaml case
name: matchBlanks lets a blank match a blank
doenetML: <mathInput name="mi"/><mathInput name="mj"/><p name="p"><boolean>$mi = $mj</boolean>|<boolean matchBlanks>$mi = $mj</boolean>|<boolean matchBlanks symbolicEquality>$mi = $mj</boolean></p>
expect: { shows: "[] [] false|true|true" }
steps:
    - do: typeMath
      name: mi
      value: "/a"
      expect:
          showsOf:
              - { name: p, shows: "false|false|false" }
    - do: typeMath
      name: mj
      value: "/a"
      expect:
          showsOf:
              - { name: p, shows: "false|true|true" }
    - do: typeMath
      name: mj
      value: "/b"
      expect:
          showsOf:
              - { name: p, shows: "false|false|false" }
```

```yaml case
name: matchBlanks matches blanks written in place
doenetML: <p><boolean>() = ()</boolean>|<boolean matchBlanks>() = ()</boolean>|<boolean matchBlanks>2+() = 2+()</boolean>|<boolean matchBlanks symbolicEquality>x^() = x^()</boolean>|<boolean matchBlanks>() = 1</boolean>|<boolean matchBlanks>2+() = 3+()</boolean>|<boolean matchBlanks>/a = /a</boolean>|<boolean matchBlanks symbolicEquality><math>/b</math> = /b</boolean></p>
expect:
    shows: "false|true|true|true|false|false|true|true"
    diagnostics:
        - { level: warning, marks: <boolean matchBlanks>/a = /a</boolean> }
        - { level: warning, marks: <math>/b</math> }
        - { level: warning, marks: <boolean matchBlanks symbolicEquality><math>/b</math> = /b</boolean> }
expectedFailures:
    js:
        ref: "#3509"
        reason: "no warning at a missing operand"
        fails:
            - 'after the load: no warning at "<boolean matchBlanks>/a = /a</boolean>"'
            - 'after the load: no warning at "<math>/b</math>"'
            - 'after the load: no warning at "<boolean matchBlanks symbolicEquality><math>/b</math> = /b</boolean>"'
```

```yaml case
name: matchBlanks matches blanks written in maths, with and without symbolicEquality
doenetML: |
    <p><boolean><math>/a</math> = <math>/a</math></boolean>|<boolean matchBlanks><math>/a</math> = <math>/a</math></boolean>|<boolean><math>/a</math> = /a</boolean>|<boolean matchBlanks><math>/a</math> = /a</boolean>|<boolean><math>_6^14C</math> = <math>_6^14C</math></boolean>|<boolean matchBlanks><math>_6^14C</math> = <math>_6^14C</math></boolean></p>
    <p><boolean symbolicEquality>/a = /a</boolean>|<boolean symbolicEquality matchBlanks>/a = /a</boolean>|<boolean symbolicEquality><math>/a</math> = <math>/a</math></boolean>|<boolean symbolicEquality matchBlanks><math>/a</math> = <math>/a</math></boolean>|<boolean symbolicEquality><math>/a</math> = /a</boolean>|<boolean symbolicEquality><math>_6^14C</math> = <math>_6^14C</math></boolean>|<boolean symbolicEquality matchBlanks><math>_6^14C</math> = <math>_6^14C</math></boolean></p>
expect:
    shows: "false|true|false|true|false|true false|true|false|true|false|false|true"
    diagnostics:
        - { level: warning, marks: <math>/a</math> }
        - { level: warning, marks: <math>/a</math> }
        - { level: warning, marks: <math>/a</math> }
        - { level: warning, marks: <math>/a</math> }
        - { level: warning, marks: <math>/a</math> }
        - { level: warning, marks: <math>/a</math> }
        - { level: warning, marks: <math>/a</math> }
        - { level: warning, marks: <math>/a</math> }
        - { level: warning, marks: <math>/a</math> }
        - { level: warning, marks: <math>/a</math> }
        - { level: warning, marks: <math>/a</math> }
        - { level: warning, marks: <boolean><math>/a</math> = /a</boolean> }
        - { level: warning, marks: <boolean matchBlanks><math>/a</math> = /a</boolean> }
        - { level: warning, marks: <boolean symbolicEquality>/a = /a</boolean> }
        - { level: warning, marks: <boolean symbolicEquality matchBlanks>/a = /a</boolean> }
        - { level: warning, marks: <boolean symbolicEquality><math>/a</math> = /a</boolean> }
expectedFailures:
    js:
        ref: "#3509"
        reason: "no warning at a missing operand"
        fails:
            - 'after the load: no warning at "<math>/a</math>"'
            - 'after the load: no warning at "<boolean><math>/a</math> = /a</boolean>"'
            - 'after the load: no warning at "<boolean matchBlanks><math>/a</math> = /a</boolean>"'
            - 'after the load: no warning at "<boolean symbolicEquality>/a = /a</boolean>"'
            - 'after the load: no warning at "<boolean symbolicEquality matchBlanks>/a = /a</boolean>"'
            - 'after the load: no warning at "<boolean symbolicEquality><math>/a</math> = /a</boolean>"'
```

### boolean.allowed-error: `allowedErrorInNumbers` lets numbers differ a little

**Statement.** With `allowedErrorInNumbers`, two numbers match when they differ by at most that part
of the larger of them in size, so the order they are written in doesn't matter: with `0.01`,
`1.005 = 1` and `100.5 = 100` hold and `1.02 = 1` doesn't, and `99.005 = 100` and `100 = 99.005`
both hold, as `100.995 = 100` does, while `98.99 = 100` and `101.02 = 100` don't. With
`allowedErrorIsAbsolute`, the allowed error is that amount, so `100.5 = 100` holds with `1` and not
with `0.01`. In an expression each number is compared with its counterpart in the same way, so
`1.005x = x` holds, and `1.0101x = x` and `x = 1.0101x` agree: both hold. The numbers in an exponent
don't match this way unless `includeErrorInNumberExponents`: `x^2.01 = x^2` holds only with it.
An expression with no variable is one number, whatever it is made of: with `0.01`, `e^3 = 20.2`
holds and `e^3 = 20.5` doesn't, being 2% off.

Its default is 1e-12, a part in a million million, which covers the roundoff of a decimal written to
all the digits a computer keeps, and of a value the document computes: `1/3 = 0.3333333333333333`,
`x/3 = 0.3333333333333333x` and `0.1+0.2 = 0.3` hold, and `1/3 = 0.3333333333` doesn't. It is for
roundoff only. Two whole numbers have none, so by default they are compared exactly, and a term one
side doesn't have is never roundoff, however small a part of the whole: `10^20+1 = 10^20+2` and
`e^(10x) = e^(10x)+5` don't hold. What is written is the whole of the error allowed, with no other
tolerance beside it, so `1e-14` is stricter than the default, and `0` compares exactly: with it
`1/3`, `x/3`, `sqrt(2)` and `pi` equal no decimal, and what is equal by algebra still is
(`sin(2x) = 2sin(x)cos(x)`). With `0`, a value the document computed in decimals is compared with
the roundoff it has.

```yaml case
name: by default roundoff is allowed, in a number or an expression, and no more than it, nor a different whole number or term
doenetML: |
    <p name="p"><boolean>1/3 = 0.3333333333333333</boolean> <boolean>1/3 = 0.3333333333</boolean> <boolean>x/3 = 0.3333333333333333x</boolean> <boolean>x/3 = 0.3333333333x</boolean> <boolean>0.1+0.2 = 0.3</boolean> <boolean>sqrt(2) = 1.4142135623730951</boolean> <boolean>sqrt(2) = 1.4142135623</boolean></p>
    <p name="q"><boolean>10^20+1 = 10^20+2</boolean> <boolean>1000000000000001 = 1000000000000002</boolean> <boolean>e^(10x) = e^(10x)+5</boolean></p>
expect:
    showsOf:
        - { name: p, shows: "true false true false true true false" }
        - { name: q, shows: "false false false" }
```

```yaml case
name: an allowed error smaller than the default is stricter than it, and a written one that is the default allows the same
doenetML: |
    <p name="p"><boolean allowedErrorInNumbers="0.00000000000001">1/3 = 0.333333333333</boolean> <boolean allowedErrorInNumbers="0.00000000000001">x/3 = 0.333333333333x</boolean> <boolean allowedErrorInNumbers="0.00000000000001">sqrt(2) = 1.414213562373</boolean> <boolean allowedErrorInNumbers="0.00000000000001">1/3 = 0.3333333333333333</boolean></p>
    <p name="q"><boolean allowedErrorInNumbers="0.000000000001">1/3 = 0.3333333333333333</boolean> <boolean allowedErrorInNumbers="0.000000000001">x/3 = 0.3333333333333333x</boolean> <boolean allowedErrorInNumbers="0.000000000001">sqrt(2) = 1.4142135623730951</boolean></p>
expect:
    showsOf:
        - { name: p, shows: "false false false true" }
        - { name: q, shows: "true true true" }
expectedFailures:
    js:
        ref: "#5963"
        reason: "the error allowed is never less than 1e-12"
        fails:
            - "after the load: p shows"
```

```yaml case
name: an allowed error of 0 compares exactly, and what is equal by algebra is still equal
doenetML: |
    <p name="p"><boolean allowedErrorInNumbers="0">1/3 = 0.3333333333333333</boolean> <boolean allowedErrorInNumbers="0">0.3 = 0.30000000000000004</boolean></p>
    <p name="q"><boolean allowedErrorInNumbers="0">x/3 = 0.3333333333333333x</boolean> <boolean allowedErrorInNumbers="0">sqrt(2) = 1.4142135623730951</boolean> <boolean allowedErrorInNumbers="0">pi = 3.141592653589793</boolean></p>
    <p name="r"><boolean allowedErrorInNumbers="0">1/2 = 0.5</boolean> <boolean allowedErrorInNumbers="0">x/3+x/6 = x/2</boolean> <boolean allowedErrorInNumbers="0">(x+1)^2 = x^2+2x+1</boolean> <boolean allowedErrorInNumbers="0">sin(2x) = 2sin(x)cos(x)</boolean> <boolean allowedErrorInNumbers="0">sqrt(2)+sqrt(3) = sqrt(5+2sqrt(6))</boolean></p>
expect:
    showsOf:
        - { name: p, shows: "false false" }
        - { name: q, shows: "false false false" }
        - { name: r, shows: "true true true true true" }
expectedFailures:
    js:
        ref: "#5963"
        reason: "the error allowed is never less than 1e-12"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
```

```yaml case
name: allowedErrorInNumbers, relative or absolute, and in exponents
doenetML: |
    <p><boolean>1.005 = 1</boolean>|<boolean allowedErrorInNumbers="0.01">1.005 = 1</boolean>|<boolean allowedErrorInNumbers="0.01">1.02 = 1</boolean>|<boolean allowedErrorInNumbers="0.01">100.5 = 100</boolean>|<boolean allowedErrorInNumbers="0.01" allowedErrorIsAbsolute>100.5 = 100</boolean>|<boolean allowedErrorInNumbers="1" allowedErrorIsAbsolute>100.5 = 100</boolean></p>
    <p><boolean allowedErrorInNumbers="0.01">1.005x = x</boolean>|<boolean allowedErrorInNumbers="0.01">x^2.01 = x^2</boolean>|<boolean allowedErrorInNumbers="0.01" includeErrorInNumberExponents>x^2.01 = x^2</boolean></p>
expect: { shows: "false|true|false|true|false|true true|false|true" }
```

```yaml case
name: the allowed error is a part of the larger number, so order doesn't matter
doenetML: |
    <mathInput name="i" prefill="99.005"/><p name="p"><boolean allowedErrorInNumbers="0.01">$i = 100</boolean>|<boolean allowedErrorInNumbers="0.01">100 = $i</boolean></p>
expect:
    showsOf:
        - { name: p, shows: "true|true" }
steps:
    - do: typeMath
      name: i
      value: "100.995"
      expect:
          showsOf:
              - { name: p, shows: "true|true" }
    - do: typeMath
      name: i
      value: "98.99"
      expect:
          showsOf:
              - { name: p, shows: "false|false" }
    - do: typeMath
      name: i
      value: "101.02"
      expect:
          showsOf:
              - { name: p, shows: "false|false" }
expectedFailures:
    js:
        ref: "#374"
        reason: "the allowed error is a part of the smaller number, so 99.005 doesn't match 100"
        fails:
            - "after the load: p shows"
```

```yaml case
name: in an expression each number is compared with its counterpart, in either order
doenetML: |
    <p><boolean allowedErrorInNumbers="0.01">1.0101x = x</boolean>|<boolean allowedErrorInNumbers="0.01">x = 1.0101x</boolean>|<boolean allowedErrorInNumbers="0.01">99.005x = 100x</boolean>|<boolean allowedErrorInNumbers="0.01">100x = 99.005x</boolean>|<boolean allowedErrorInNumbers="0.01">100.995 + x = 100 + x</boolean>|<boolean allowedErrorInNumbers="0.01">1.0203x = x</boolean>|<boolean allowedErrorInNumbers="0.01">x = 1.0203x</boolean>|<boolean allowedErrorInNumbers="0.01">98.99x = 100x</boolean></p>
expect: { shows: "true|true|true|true|true|false|false|false" }
expectedFailures:
    js:
        ref: "#374"
        reason: "the allowed error is a part of the number on the left, so x = 1.0101x and 99.005x = 100x don't hold: true|false|false|true|true|false|false|false"
        fails:
            - "after the load: shows"
```

### boolean.sign-errors: `numSignErrorsMatched` forgives that many sign errors

**Statement.** With `numSignErrorsMatched`, two maths match when they differ only by at most that
many signs: `x-y = y-x` holds with `1`, and so does `x-y = x-y`, which differ by none.

```yaml case
name: with numSignErrorsMatched, maths that differ by no sign are equal too, in an answer as well
doenetML: |
    <p name="p"><boolean numSignErrorsMatched="1">a-b = a-b</boolean> <boolean numSignErrorsMatched="2">a-b = b-a</boolean> <boolean numSignErrorsMatched="1">a-b = a-2b</boolean></p>
    <answer name="a" numSignErrorsMatched="1"><award>a-b</award></answer><p name="q">$a.creditAchieved</p>
expect: { showsOf: [{ name: p, shows: "true true false" }, { name: q, shows: "0" }] }
steps:
    - { do: typeMath, name: a, value: a-b, expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: q, shows: "1" }] } }
expectedFailures:
    cells:
        ref: "#6036"
        reason: "exactly that many sign errors are asked for"
        fails:
            - 'after the load: p shows'
            - 'after step 2 (submit): q shows'
    js:
        ref: "#6036"
        reason: "exactly that many sign errors are asked for"
        fails:
            - 'after the load: p shows'
            - 'after step 2 (submit): q shows'
```

```yaml case
name: numSignErrorsMatched forgives a sign error
doenetML: <p><boolean>x-y = y-x</boolean>|<boolean numSignErrorsMatched="1">x-y = y-x</boolean></p>
expect: { shows: "false|true" }
```

### boolean.lists: lists compare entry by entry, in order unless told otherwise, and are sets in a membership

**Statement.** Two lists are equal when they have the same number of entries and each entry equals
the one in its place, compared as its type compares (maths as maths, texts as texts, booleans as
booleans): `<list>1 2</list>` equals `<list>1, 2</list>` and a `<sequence>` from 1 to 2, not
`<list>2 1</list>`; two empty lists are equal, and an empty list doesn't equal a list of one. A list
of one entry equals that entry: `<list>1</list> = 1` holds. One of several never equals one value, so
`<list>1 2</list> = 1` is `false`, with an error at the list (LISTS-1.7). Values written with commas between them
aren't a list, as in a `<math>`: `1, 2 = <list>1 2</list>` is an error at the boolean that says to write
`<list>1, 2</list>`, unless a side is a text or texts (boolean.compare-text).
Order doesn't count when one of the lists is `unordered`, or the boolean has `unorderedCompare`,
which also compares a tuple's entries in any order: `(1,2) = (2,1)` holds with it. This is how an
answer compares a list (ANSWERS-1.8). In a membership or a containment, a list is the set of its
entries (ANSWERS-1.6): `x ∈` a list holds when `x` equals one of its entries, so
`1 ∈ <list>1 2</list>` holds and `3 ∈ <list>1 2</list>` doesn't, and an entry of a list of texts is
matched whole, so `b ∈` a list whose one entry is `abc` doesn't hold; `<list>1</list> ⊂ <list>1 2</list>`
holds, as `<list>2 1 1</list> ⊂ <list>1 2</list>` does, and `<list>1 3</list> ⊂ <list>1 2</list>`
doesn't.

```yaml case
name: lists compare entry by entry, in order unless one is unordered
doenetML: |
    <p><boolean><list>1 2</list> = <list>1, 2</list></boolean>|<boolean><list>1 2</list> = <list>2 1</list></boolean>|<boolean><list unordered>1 2</list> = <list>2 1</list></boolean>|<boolean unorderedCompare><list>1 2</list> = <list>2 1</list></boolean>|<boolean><list></list> = <list>1</list></boolean>|<boolean><list>1 2</list> = <sequence from="1" to="2"/></boolean></p>
    <p><boolean><list type="text">a b</list> = <list type="text">b a</list></boolean>|<boolean><list type="text" unordered>a b</list> = <list type="text">b a</list></boolean>|<boolean><list type="boolean">true false</list> = <list type="boolean">true false</list></boolean></p>
expect: { shows: "true|false|true|true|false|true false|true|true" }
```

```yaml case
name: values written with commas on a side of a comparison of maths are an error that says to write a list
principle: DIAGNOSTICS-2.1
doenetML: <setup><list name="l">1 2</list></setup><p><boolean>1, 2 = $l</boolean>|<boolean>$l = 1, 2</boolean>|<boolean>1, 2 = 1, 2</boolean>|<boolean><list>1, 2</list> = $l</boolean></p>
expect:
    shows: "⟦⟧|⟦⟧|⟦⟧|true"
    diagnostics:
        - { level: error, marks: "<boolean>1, 2 = $l</boolean>", quotes: [<list>] }
        - { level: error, marks: "<boolean>$l = 1, 2</boolean>", quotes: [<list>] }
        - { level: error, marks: "<boolean>1, 2 = 1, 2</boolean>", quotes: [<list>] }
expectedFailures:
    cells:
        ref: "#5995"
        reason: "compared as a list, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<boolean>1, 2 = $l</boolean>"'
            - 'after the load: no error at "<boolean>$l = 1, 2</boolean>"'
            - 'after the load: no error at "<boolean>1, 2 = 1, 2</boolean>"'
    js:
        ref: "#5995"
        reason: "false, with no error"
        fails:
            - 'after the load: shows'
            - 'after the load: no error at "<boolean>1, 2 = $l</boolean>"'
            - 'after the load: no error at "<boolean>$l = 1, 2</boolean>"'
            - 'after the load: no error at "<boolean>1, 2 = 1, 2</boolean>"'
```

```yaml case
principle: [REFERENCES-1.5, COPIES-1.1]
name: an unordered list compares in any order through an extend and a copy, and follows an unordered read from an input
doenetML: |
    <booleanInput name="u"/>
    <setup><list name="l" type="number" unordered="$u">1 2</list><list name="le" extend="$l"/><list name="lc" copy="$l"/><list name="m" type="number" unordered>1 2</list><list name="me" extend="$m"/><list name="mw" extend="$m" unordered="$u"/><list name="mc" copy="$m" unordered="$u"/><list name="mwe" extend="$mw"/><list name="r">2 1</list></setup>
    <p name="p"><boolean>$l = $r</boolean> <boolean>$le = $r</boolean> <boolean>$lc = $r</boolean></p><p name="q"><boolean>$m = $r</boolean> <boolean>$me = $r</boolean></p>
    <p name="w"><boolean>$mw = $r</boolean> <boolean>$mc = $r</boolean> <boolean>$mwe = $r</boolean></p>
expect: { showsOf: [{ name: p, shows: "false false false" }, { name: q, shows: "true true" }, { name: w, shows: "false false false" }] }
steps:
    - { do: setBoolean, name: u, value: true, expect: { showsOf: [{ name: p, shows: "true true true" }, { name: q, shows: "true true" }, { name: w, shows: "true true true" }] } }
    - { do: setBoolean, name: u, value: false, expect: { showsOf: [{ name: p, shows: "false false false" }, { name: q, shows: "true true" }, { name: w, shows: "false false false" }] } }
```

```yaml case
principle: LISTS-2.3
name: lists of intervals and of numbers, unordered as an input says, in an extend and a copy too
doenetML: |
    <booleanInput name="u" prefill="true"/>
    <p name="p"><boolean><list type="interval" name="a" unordered="$u">(1,-4) (-8,3) (0,0)</list> = <list type="interval" name="b">(0,0) (1,-4) (-8,3)</list></boolean> <boolean>$a = $b</boolean> <boolean><list extend="$a" name="c"/> = $b</boolean> <boolean><list copy="$a" name="d"/> = $b</boolean> <boolean><list type="number" unordered="$u">1 2 3</list> = <list type="number">3 1 2</list></boolean></p>
    <p name="q">$a.unordered $c.unordered $d.unordered</p>
expect: { showsOf: [{ name: p, shows: "true true true true true" }, { name: q, shows: "true true true" }] }
steps:
    - do: setBoolean
      name: u
      value: false
      expect: { showsOf: [{ name: p, shows: "false false false false false" }, { name: q, shows: "false false false" }] }
```

```yaml case
principle: [VALUES-2.3, VALUES-1.2]
name: a blank entry from an index past the end counts, so a list holding one doesn't equal the list without it
doenetML: |
    <p><list name="n" type="number">3</list> <list name="m" type="math">x</list> <list name="t" type="text">dog</list> <number name="five">5</number></p>
    <p><boolean><list type="number">$n[$five] 3</list> = <list type="number">3</list></boolean>|<boolean><list type="math">$m[$five] x</list> = <list type="math">x</list></boolean>|<boolean><list type="text">$t[$five] dog</list> = <list type="text">dog</list></boolean></p>
expect:
    shows: "3 x dog 5 false|false|false"
    diagnostics:
        - { level: warning, marks: "$n[$five]" }
        - { level: warning, marks: "$m[$five]" }
        - { level: warning, marks: "$t[$five]" }
expectedFailures:
    js:
        ref: "#1499"
        reason: "a fixed index past the end has no warning"
        fails:
            - 'after the load: no warning at "$n[$five]"'
            - 'after the load: no warning at "$m[$five]"'
            - 'after the load: no warning at "$t[$five]"'
```

```yaml case
name: two empty lists are equal, a list of one equals its entry, and a list is a set in a membership
doenetML: |
    <p><boolean><list></list> = <list></list></boolean>|<boolean><list type="text"></list> = <list type="text"></list></boolean>|<boolean><list>1</list> = 1</boolean>|<boolean>1 = <list>1</list></boolean>|<boolean><list>1</list> = <math>1</math></boolean>|<boolean><list>1</list> = <number>1</number></boolean>|<boolean><list>1</list> = 2</boolean>|<boolean><list>1 2</list> = 1</boolean>|<boolean><list></list> = <list>1</list></boolean></p>
    <p><boolean>1 elementof <list>1 2</list></boolean>|<boolean><math>1</math> elementof <list>1 2</list></boolean>|<boolean>2x elementof <list>x+x y</list></boolean>|<boolean>1 elementof <sequence from="1" to="2"/></boolean>|<boolean>3 elementof <list>1 2</list></boolean>|<boolean>3 notelementof <list>1 2</list></boolean>|<boolean>1 elementof <list></list></boolean>|<boolean>abc elementof <list type="text">abc def</list></boolean>|<boolean>b elementof <list type="text">abc</list></boolean></p>
    <p><boolean><list>1</list> subset <list>1 2</list></boolean>|<boolean><list>2 1 1</list> subset <list>1 2</list></boolean>|<boolean><list>1 2</list> superset <list>2</list></boolean>|<boolean>{1} subset <list>1 2</list></boolean>|<boolean><list>1 2</list> subset {1,2,3}</boolean>|<boolean><list>1 3</list> subset <list>1 2</list></boolean>|<boolean><list>1 3</list> notsubset <list>1 2</list></boolean>|<boolean><list type="text">a b</list> subset <list type="text">b c a</list></boolean></p>
expect:
    shows: "true|true|true|true|true|true|false|false ⟦⟧|false true|true|true|true|false|true|false|true|false true|true|true|true|true|false|true|true"
    diagnostics: [{ level: error, marks: <list>1 2</list> }]
expectedFailures:
    js:
        ref: "#3311, #3556"
        reason: "no error, and no error box; two empty lists aren't equal, and membership in a list of texts matches part of an entry"
        fails:
            - 'after the load: shows'
            - 'no error at "<list>1 2</list>"'
```

```yaml case
name: unorderedCompare compares a tuple's entries in any order
doenetML: <p><boolean>(1,2) = (2,1)</boolean>|<boolean unorderedCompare>(1,2) = (2,1)</boolean>|<boolean unorderedCompare>(1,2) = (2,3)</boolean></p>
expect: { shows: "false|true|false" }
```

```yaml case
principle: [VALUES-2.3, VALUES-1.2]
name: a blank entry in a list of booleans counts, so it doesn't equal the list without it
doenetML: |
    <p><list name="t" type="boolean">true</list> <number name="five">5</number></p>
    <p><boolean><list type="boolean">$t[$five] true</list> = <list type="boolean">true</list></boolean>|<boolean><list type="boolean">true</list> = <list type="boolean">true</list></boolean></p>
expect:
    shows: "true 5 false|true"
    diagnostics:
        - { level: warning, marks: '$t[$five]' }
expectedFailures:
    js:
        ref: "#1499"
        reason: "no warning at an index the DoenetML fixes past the end"
        fails:
            - 'after the load: no warning at "$t[$five]"'
```

```yaml case
name: lists of texts compared beside another condition
doenetML: |
    <text name="a">x</text><list name="l" type="text">x y</list>
    <p name="p"><boolean>1 = 1 and <list type="text" unordered>$a y</list> = <list type="text">y x</list></boolean></p>
    <p name="q"><boolean>1 = 1 and $l = <list type="text">x y</list></boolean></p>
expect:
    showsOf: [{ name: p, shows: "true" }, { name: q, shows: "true" }]
```

```yaml case
name: an unordered list equals one with the same entries in another order while its unordered, from an input, is true, and so do its extend and its copy
doenetML: |
    <booleanInput name="u" prefill="true"/><setup><list name="a" unordered="$u">3x-2 y/z f(x)</list><list name="b">f(x) 3x-2 y/z</list><list name="ae" extend="$a"/><list name="ac" copy="$a"/></setup>
    <p name="p"><boolean>$a = $b</boolean> <boolean>$ae = $b</boolean> <boolean>$ac = $b</boolean> $a.unordered $ae.unordered $ac.unordered</p>
expect: { showsOf: [{ name: p, shows: "true true true true true true" }] }
steps:
    - { do: setBoolean, name: u, value: false, expect: { showsOf: [{ name: p, shows: "false false false false false false" }] } }
```

### boolean.intervals: an interval is the set of the reals in it

**Statement.** In a membership or a containment, an interval is a set (ANSWERS-1.6): the set of the
real numbers in it, each end in it or not as its bracket says. So `1 ∈ [1,2)` is `true` and
`1 ∈ (1,2)` is `false`, `1.5 ∈ (1,2)` is `true`, and `[1,2] ⊂ [0,3]` is `true`. Where a set is
wanted, on the right of `∈` and on either side of `⊂` or `⊃`, `(1,2)` is the open interval, since a
tuple isn't a set: `(1,2) ⊂ (0,3)` is `true`. An interval written in a `<math>` is one too, and so is
an intersection of intervals.

```yaml case
name: an interval is the set of the reals in it
doenetML: |
    <p><boolean>1 elementof [1,2)</boolean>|<boolean>1 elementof (1,2)</boolean>|<boolean>1.5 elementof (1,2)</boolean>|<boolean>1 notelementof (1,2)</boolean>|<boolean>1 elementof <math>[1,2)</math></boolean>|<boolean>3 elementof (1,4) intersect (2,5)</boolean>|<boolean>2 elementof (1,4) intersect (2,5)</boolean></p>
    <p><boolean>[1,2] subset [0,3]</boolean>|<boolean>{1.5} subset (1,2)</boolean>|<boolean>{1} subset (1,2)</boolean>|<boolean>[1,2] subset (1,2)</boolean>|<boolean>(1,2) superset {1.5}</boolean>|<boolean>(1,2) notsubset [1,2]</boolean>|<boolean>(1,2) subset (0,3)</boolean>|<boolean>[0,3] superset (1,2)</boolean>|<boolean>(0,3) subset (1,2)</boolean></p>
expect: { shows: "true|false|true|true|true|true|false true|true|false|false|true|false|true|true|false" }
```

```yaml case
name: a subsetOfReals is the set of the reals in it, in a membership and a containment
doenetML: |
    <setup><subsetOfReals name="s">(1,3]</subsetOfReals></setup>
    <p name="p"><boolean>2 elementof $s</boolean> <boolean>1 elementof $s</boolean> <boolean>3 elementof $s</boolean> <boolean>1 notelementof $s</boolean>|<boolean>$s subset (0,4)</boolean> <boolean>(2,3) subset $s</boolean> <boolean>$s superset [1,2]</boolean></p>
expect: { showsOf: [{ name: p, shows: "true false true true|true true false" }] }
```

## Properties

### boolean.properties: `value`, `text`, and the comparison settings

**Statement.** `$b.value` is the boolean, `true` or `false`. `$b.text` is the word it is shown with,
a text (boolean.text). Each comparison setting is a property with its value (PROPERTIES-2.1), its
default where it isn't written: `symbolicEquality`, `expandOnCompare`, `unorderedCompare`,
`matchByExactPositions`, `allowedErrorIsAbsolute`, `includeErrorInNumberExponents`,
`caseInsensitiveMatch` and `matchBlanks` are booleans, `false` by default; `simplifyOnCompare` is
its level, a text, `none` by default and `full` when written alone; `allowedErrorInNumbers` is a
number, 1e-12 by default (boolean.allowed-error), and `numSignErrorsMatched` one, `0` by default.

```yaml case
name: the value is the boolean
doenetML: <boolean name="b">true</boolean><boolean name="f">false</boolean><p name="p">$b.value $f.value</p>
expect:
    showsOf:
        - { name: p, shows: "true false" }
    references:
        - { ref: $b.value, value: true }
        - { ref: $f.value, value: false }
```

```yaml case
name: the text is the word the boolean is shown with
doenetML: <boolean name="b">true</boolean><boolean name="f">false</boolean><p name="p"><text extend="$b.text"/>|<text extend="$f.text"/></p>
expect:
    showsOf:
        - { name: p, shows: "true|false" }
    references:
        - { ref: $b.text, value: "true" }
        - { ref: $f.text, value: "false" }
```

```yaml case
name: each comparison setting is a property, with its default where it isn't written
doenetML: |
    <boolean name="b" symbolicEquality simplifyOnCompare>x+x = 2x</boolean><boolean name="f">false</boolean>
    <boolean name="c" allowedErrorInNumbers="0.1" allowedErrorIsAbsolute caseInsensitiveMatch matchBlanks unorderedCompare numSignErrorsMatched="1">x = y</boolean>
expect:
    shows: "true false false"
    references:
        - { ref: $b.symbolicEquality, value: true }
        - { ref: $f.symbolicEquality, value: false }
        - { ref: $b.simplifyOnCompare, value: full }
        - { ref: $f.simplifyOnCompare, value: none }
        - { ref: $f.expandOnCompare, value: false }
        - { ref: $c.allowedErrorInNumbers, value: 0.1 }
        - { ref: $f.allowedErrorInNumbers, value: 1.0e-12 }
        - { ref: $c.allowedErrorIsAbsolute, value: true }
        - { ref: $c.caseInsensitiveMatch, value: true }
        - { ref: $c.matchBlanks, value: true }
        - { ref: $c.unorderedCompare, value: true }
        - { ref: $f.matchByExactPositions, value: false }
        - { ref: $c.numSignErrorsMatched, value: 1 }
        - { ref: $f.numSignErrorsMatched, value: 0 }
        - { ref: $f.includeErrorInNumberExponents, value: false }
```

### boolean.text: a boolean is shown as `true` or `false`, and its `text` is in the document's language

**Statement.** A boolean is shown as the word `true` or `false`, and so it is in a text (VALUES-1.4).
Its `text` is that word in the language of the document it is in: `verdadero` or `falso` in a
`<document lang="es">`. Its value doesn't change with the language: `true` and `false` are what it
is, as written in DoenetML.

```yaml case
name: a boolean's text is in the document's language, and its value isn't
doenetML: <document lang="es"><boolean name="t">true</boolean><boolean name="f">false</boolean><p name="p">$t.text $f.text</p></document>
expect:
    showsOf:
        - { name: p, shows: "verdadero falso" }
    references:
        - { ref: $t, value: true }
        - { ref: $f, value: false }
```

```yaml case
name: a boolean is shown as true or false in any language, and in a text too
locale: es
doenetML: <p name="p"><boolean name="b">true</boolean> <text>$b</text> <boolean>false</boolean></p><booleanInput name="i" prefill="true"/><p name="q">$i $i.text</p>
expect: { showsOf: [{ name: p, shows: true true false }, { name: q, shows: true verdadero }] }
expectedFailures:
    js:
        ref: "#5575"
        reason: "the document's word is shown"
        fails:
            - 'after the load: p shows'
            - 'after the load: q shows'
```

## Changes

### boolean.change: a boolean written as a word or nothing takes a change; one that is a reference passes it on

**Statement.** A boolean whose content is `true`, `false` or nothing takes a change: an input bound
to it sets it (INTERACTION-1.1), as an `<updateValue>` does (ACTIONS-1.2), and a reload keeps it
(SAVING-2.1). One whose whole content is one boolean, or a reference to one, passes the change on to
it (INTERACTION-1.2). A condition takes a change only as INTERACTION-2.2 says (`not $b`, a constant
`xor`); any other, a comparison of numbers among them, snaps back, with a warning at a binding to it
(INTERACTION-1.1), and an `<updateValue>` aimed at it is an error at load (ACTIONS-1.2). A text
written to a boolean, by a `<textInput>` bound to it, is taken when it is `true` or `false` in any case, with the spaces
around it ignored, as the boolean's content is read (boolean.content), or the word for `true` or
`false` in the document's language, which the boolean's `text` shows (boolean.text: `verdadero` and
`falso` under `lang="es"`). Any other text (`1`, `0`, `yes`, `f`) is refused: the input snaps back,
with no diagnostic (INTERACTION-1.1).

```yaml case
name: a boolean written as a word or as nothing takes a change, and a reload keeps it
doenetML: <boolean name="b">true</boolean><boolean name="e"/><booleanInput name="bi">$b</booleanInput><booleanInput name="ei">$e</booleanInput>
expect: { shows: "true false [true] [false]" }
steps:
    - do: setBoolean
      name: bi
      value: false
      expect: { shows: "false false [false] [false]" }
    - do: setBoolean
      name: ei
      value: true
      expect: { shows: "false true [false] [true]" }
    - do: reload
      expect: { shows: "false true [false] [true]" }
```

```yaml case
name: a boolean that is a reference, or one boolean, passes the change on
doenetML: <booleanInput name="src"/><boolean name="r">$src</boolean><booleanInput name="ri">$r</booleanInput><boolean name="w"><boolean name="inner">true</boolean></boolean><booleanInput name="wi">$w</booleanInput>
expect: { shows: "[false] false [false] true [true]" }
steps:
    - do: setBoolean
      name: ri
      value: true
      expect: { shows: "[true] true [true] true [true]" }
    - do: setBoolean
      name: wi
      value: false
      expect:
          shows: "[true] true [true] false [false]"
          references:
              - { ref: $inner, value: false }
```

```yaml case
name: a text written to a boolean is taken as true or false in any case, and any other is refused
doenetML: <boolean name="b">false</boolean><textInput name="ti">$b</textInput>
expect: { shows: "false [false]" }
steps:
    - do: typeText
      name: ti
      value: tRuE
      expect: { shows: "true [true]" }
    - do: typeText
      name: ti
      value: " false "
      expect:
          shows: "false [false]"
          references:
              - { ref: $b, value: false }
    - do: typeText
      name: ti
      value: "1"
      expect: { shows: "false [false]" }
    - do: typeText
      name: ti
      value: "yes"
      expect: { shows: "false [false]" }
    - do: typeText
      name: ti
      value: "TRUE"
      expect: { shows: "true [true]" }
    - do: typeText
      name: ti
      value: "0"
      expect: { shows: "true [true]" }
    - do: typeText
      name: ti
      value: f
      expect: { shows: "true [true]" }
    - do: typeText
      name: ti
      value: "FALSE"
      expect: { shows: "false [false]" }
expectedFailures:
    js:
        ref: "#3543"
        reason: "the spaces around a word aren't ignored: ' false ' is refused, and steps 3 and 4 start from the true it leaves"
        fails:
            - "after step 2 (typeText): shows"
            - "after step 2 (typeText): $b is"
            - "after step 3 (typeText): shows"
            - "after step 4 (typeText): shows"
```

```yaml case
name: a text input bound to a boolean input takes true or false in any case and refuses any other, and a text shows the word
doenetML: <booleanInput name="bi"/><text name="t">You are hungry. $bi</text><textInput name="ti" bindValueTo="$bi"/>
expect: { shows: "[false] You are hungry. false [false]" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "[true] You are hungry. true [true]" }
    - do: typeText
      name: ti
      value: "false"
      expect: { shows: "[false] You are hungry. false [false]" }
    - do: typeText
      name: ti
      value: "tRuE"
      expect: { shows: "[true] You are hungry. true [true]" }
    - do: typeText
      name: ti
      value: "0"
      expect: { shows: "[true] You are hungry. true [true]" }
    - do: typeText
      name: ti
      value: "1=0"
      expect: { shows: "[true] You are hungry. true [true]" }
    - do: typeText
      name: ti
      value: "f"
      expect: { shows: "[true] You are hungry. true [true]" }
    - do: typeText
      name: ti
      value: "FALSE"
      expect: { shows: "[false] You are hungry. false [false]" }
    - do: typeText
      name: ti
      value: "1"
      expect: { shows: "[false] You are hungry. false [false]" }
    - do: typeText
      name: ti
      value: "t"
      expect: { shows: "[false] You are hungry. false [false]" }
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "[true] You are hungry. true [true]" }
```

```yaml case
name: a text written to a boolean takes the words of the document's language
doenetML: <document lang="es"><boolean name="b">false</boolean><textInput name="ti">$b</textInput></document>
expect:
    references:
        - { ref: $b, value: false }
steps:
    - do: typeText
      name: ti
      value: sí
      expect:
          references:
              - { ref: $b, value: false }
    - do: typeText
      name: ti
      value: verdadero
      expect:
          references:
              - { ref: $b, value: true }
    - do: typeText
      name: ti
      value: falso
      expect:
          references:
              - { ref: $b, value: false }
    - do: typeText
      name: ti
      value: "TRUE"
      expect:
          references:
              - { ref: $b, value: true }
```

```yaml case
name: an updateValue writes a boolean's text with either word, in the page's language or as DoenetML has it
principle: ACTIONS-1.2
locale: es
doenetML: <boolean name="b">false</boolean><updateValue name="u" target="$b.text" newValue="verdadero" type="text"/><updateValue name="v" target="$b.text" newValue="false" type="text"/><p name="p">$b.text</p>
expect: { showsOf: [{ name: p, shows: falso }] }
steps:
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: verdadero }], references: [{ ref: $b, value: true }] } }
    - { do: click, name: v, expect: { showsOf: [{ name: p, shows: falso }], references: [{ ref: $b, value: false }] } }
```
