# `<matrix>`

What a `<matrix>` holds: its entries, written by rows or by columns or given by a math, and its
size. This is a tag spec ([README](README.md)): each statement has an id from what it says, and
under it the cases that check it, run on the JavaScript core and the cells core.

What it shares with other tags is the principles': one index gives a row, as a vector, and two an
entry, and a change through an index changes that entry (NAMES-1.3); of several maths in it the
last is used, with an info at each other (REFERENCES-1.7); a `<repeat>` or a `<group>` of rows
makes rows (PLACEMENT-1.1); a row's entries are a list's (LISTS-1.6); an entry written in a copy's
row replaces the source's (COPIES-1.10). A result reads as the principle cases do, a matrix as
`\begin{bmatrix} a & b \\ c & d \end{bmatrix}`.

## Its entries

### matrix.entries: rows or columns give its entries, and a math its value

**Statement.** Each `<row>` in a matrix gives one row of it, and its entries are read as a list of
maths (LISTS-1.6); each `<column>` one column, in the same way. The matrix has as many rows, or
columns, as are written, and as many entries in each as the longest has: a shorter one is filled out
with `defaultEntry`, `0` unless written. With no row and no column, its content is a math: one whose
value is a matrix is that matrix, and any other is its one entry, `<matrix>2x</matrix>`. Of
several `<math>`s with nothing around them the last is used, with an info at each other
(REFERENCES-1.7). A `<math>` beside rows or columns is ignored, with a warning at it
(DIAGNOSTICS-2.1), and so is a `<column>` beside a `<row>`, whichever is written first. A matrix with nothing in it and no size has no rows and no columns. A label among
the entries of a row or a column is an error at that row or column, as one is at a list of maths
(LISTS-2.8). Rows or
columns in a `<group>`, or that a selection or a conditional shows, are the matrix's as if written
in its place (PLACEMENT-1.1), and one in a `<setup>` isn't (PLACEMENT-1.4). A reference to a row in the matrix's
own `<setup>` is that row (REFERENCES-1.2). A `<row>` in a `<setup>` outside a matrix is a `<tabular>`'s row, by where it is
written, so a reference to one in a matrix is ignored, with a warning at the reference (DIAGNOSTICS-2.1); a row
of a matrix is written in a `<matrix>` there.

```yaml case
name: a column beside a row is ignored, with a warning at it
principle: DIAGNOSTICS-2.1
doenetML: |
    <p name="p"><matrix><row>1 2</row><column>3 4</column></matrix>|<matrix><column>5 6</column><row>7 8</row></matrix></p>
expect:
    showsOf: [{ name: p, shows: "\\begin{bmatrix} 1 & 2 \\end{bmatrix}|\\begin{bmatrix} 7 & 8 \\end{bmatrix}" }]
    diagnostics: [{ level: warning, marks: "<column>3 4</column>" }, { level: warning, marks: "<column>5 6</column>" }]
expectedFailures:
    cells:
        ref: "#6018"
        reason: "the column is ignored, silently"
        fails:
            - 'after the load: no warning at "<column>3 4</column>"'
            - 'after the load: no warning at "<column>5 6</column>"'
    js:
        ref: "#6018"
        reason: "the column is ignored, silently"
        fails:
            - 'after the load: no warning at "<column>3 4</column>"'
            - 'after the load: no warning at "<column>5 6</column>"'
```

```yaml case
name: a label in a row or a column is an error at it, as in a list of maths
principle: LISTS-2.8
doenetML: |
    <setup><label name="k">3</label></setup>
    <p><matrix><row>$k 1</row></matrix> <matrix><column>$k 1</column></matrix></p>
expect:
    diagnostics: [{ level: error, marks: <row>$k 1</row> }, { level: error, marks: <column>$k 1</column> }]
expectedFailures:
    js:
        ref: "#4976"
        reason: "a warning, and the label is left out"
        fails:
            - 'after the load: no error at "<row>$k 1</row>"'
            - 'after the load: no error at "<column>$k 1</column>"'
            - "after the load: unexpected warning doenet-w0107"
    cells:
        ref: "#4976"
        reason: "the error is at the reference, not at the row or column"
        fails:
            - 'after the load: no error at "<row>$k 1</row>"'
            - 'after the load: no error at "<column>$k 1</column>"'
            - 'after the load: unexpected error doenet-w0203 at "$k"'
```

```yaml case
name: by rows, by columns, one entry, and nothing
doenetML: |
    <p><matrix><row>a b c</row><row>d e f</row></matrix>|<matrix><column>a d</column><column>b e</column><column>c f</column></matrix>|<matrix simplify>2<math>x</math></matrix>|<matrix name="E"/>|$E.numRows $E.numColumns</p>
expect: { shows: "\\begin{bmatrix} a & b & c \\ d & e & f \\end{bmatrix}|\\begin{bmatrix} a & b & c \\ d & e & f \\end{bmatrix}|\\begin{bmatrix} 2 x \\end{bmatrix}|\\begin{bmatrix} \\end{bmatrix}|0 0" }
```

```yaml case
name: a row's entries may come from a sequence whose length is a value, beside others
principle: LISTS-2.2
doenetML: |
    <setup><number name="n">2</number></setup>
    <p><matrix><row><sequence length="$n"/></row></matrix>|<matrix><row><sequence length="$n"/> 5</row></matrix></p>
expect: { shows: '\begin{bmatrix} 1 & 2 \end{bmatrix}|\begin{bmatrix} 1 & 2 & 5 \end{bmatrix}' }
expectedFailures:
    cells:
        ref: "#5988"
        reason: "the sequence's entries are one, NaN"
        fails:
            - 'after the load: shows'
```

```yaml case
name: a shorter row or column is filled out with 0, or the defaultEntry
doenetML: |
    <p><matrix><row>a b</row><row>c</row></matrix>|<matrix defaultEntry="z"><row>a</row><row>c d</row></matrix>|<matrix><column>a b</column><column>c</column></matrix></p>
expect: { shows: "\\begin{bmatrix} a & b \\ c & 0 \\end{bmatrix}|\\begin{bmatrix} a & z \\ c & d \\end{bmatrix}|\\begin{bmatrix} a & c \\ b & 0 \\end{bmatrix}" }
```

```yaml case
name: a math beside rows is ignored, with a warning
principle: DIAGNOSTICS-2.1
doenetML: |
    <p><matrix><row>1 2</row><row>3 4</row><math>x</math></matrix></p>
expect: { shows: "\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}", diagnostics: [{ level: warning, marks: "<math>x</math>" }] }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the matrix"
        fails:
            - 'no warning at "<math>x</math>"'
            - 'unexpected warning doenet-w0194 at "<matrix><row>1 2</row><row>3 4</row><math>x</math></matrix>"'
```

```yaml case
name: rows and columns a group holds are the matrix's, and a math beside rows there is ignored
principle: PLACEMENT-1.1
doenetML: |
    <p><matrix><group><row>1 2</row><row>3 4</row></group></matrix>|<matrix><group><column>1 2</column></group></matrix>|<matrix><group><row>1 2</row><math>5</math></group></matrix></p>
expect: { shows: "\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}|\\begin{bmatrix} 1 \\ 2 \\end{bmatrix}|\\begin{bmatrix} 1 & 2 \\end{bmatrix}", diagnostics: [{ level: warning, marks: "<math>5</math>" }] }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the matrix"
        fails:
            - 'no warning at "<math>5</math>"'
            - 'unexpected warning doenet-w0194 at "<matrix><group><row>1 2</row><math>5</math></group></matrix>"'
```

```yaml case
name: a row a select picks or a case shows is the matrix's, and one in a setup isn't
principle: [PLACEMENT-1.1, PLACEMENT-1.2, PLACEMENT-1.4]
doenetML: |
    <booleanInput name="b"/><p name="p"><matrix><select><option><row>1 2</row></option></select><row>3 4</row></matrix>|<matrix><setup><row>9 9</row></setup>x</matrix></p>
    <p name="q"><matrix><row>1 2</row><conditionalContent condition="$b"><row>3 4</row></conditionalContent></matrix></p>
expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}|\\begin{bmatrix} x \\end{bmatrix}" }, { name: q, shows: "\\begin{bmatrix} 1 & 2 \\end{bmatrix}" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: q, shows: "\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}" }] } }
```

```yaml case
name: a math given by text around maths is one, and rows or a math written in a copy of a matrix given by a math replace it
principle: COPIES-1.10
doenetML: |
    <setup><matrix name="M"><math>x</math></matrix><math name="B">z</math><group name="g">$B</group></setup>
    <p><matrix>1+<math>2</math>+<math>3</math></matrix>|<matrix copy="$M"><row>5 6</row></matrix>|<matrix copy="$M"><math>y</math></matrix>|<matrix copy="$M">$B</matrix>|<matrix copy="$M">$g</matrix></p>
expect: { shows: "\\begin{bmatrix} 1 + 2 + 3 \\end{bmatrix}|\\begin{bmatrix} 5 & 6 \\end{bmatrix}|\\begin{bmatrix} y \\end{bmatrix}|\\begin{bmatrix} z \\end{bmatrix}|\\begin{bmatrix} z \\end{bmatrix}" }
```

```yaml case
name: rows or a math written in a copy replace the source's rows
principle: COPIES-1.10
doenetML: |
    <setup><matrix name="A"><row>1 2</row><row>3 4</row></matrix></setup>
    <p><matrix copy="$A"><row>5 6 7</row></matrix>|<matrix copy="$A"><math>x</math></matrix>|<matrix copy="$A">y</matrix></p>
expect: { shows: "\\begin{bmatrix} 5 & 6 & 7 \\end{bmatrix}|\\begin{bmatrix} x \\end{bmatrix}|\\begin{bmatrix} y \\end{bmatrix}" }
```

```yaml case
name: a matrix made from another, its value or a matrix in it is that matrix
principle: REFERENCES-1.2
doenetML: |
    <setup><matrix name="A"><row>a b</row><row>c d</row></matrix></setup>
    <p><matrix extend="$A"/>|<matrix extend="$A.value"/>|<matrix>$A</matrix>|<matrix>$A.value</matrix>|<matrix><matrix extend="$A"/></matrix>|<matrix copy="$A"/></p>
expect: { shows: "\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}|\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}|\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}|\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}|\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}|\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}" }
```

```yaml case
name: a reference to a row in the matrix's own setup is its row, and one to a row outside a matrix, a tabular's, is ignored, with a warning at it
principle: [matrix.entries, DIAGNOSTICS-2.1]
doenetML: |
    <setup><row name="r"><cell>1</cell><cell>2</cell></row></setup>
    <p name="p"><matrix><setup><row name="s">1 2</row></setup>$s</matrix>|<matrix>$r<row>3 4</row></matrix></p>
expect:
    showsOf: [{ name: p, shows: "\\begin{bmatrix} 1 & 2 \\end{bmatrix}|\\begin{bmatrix} 3 & 4 \\end{bmatrix}" }]
    diagnostics: [{ level: warning, marks: $r }]
expectedFailures:
    js:
        ref: "#5860"
        reason: "the warning is at the whole matrix"
        fails:
            - 'after the load: no warning at "$r"'
            - 'after the load: unexpected warning doenet-w0107 at "<matrix>$r<row>3 4</row></matrix>"'
    cells:
        ref: "#5861"
        reason: "an error in place of the first matrix, and no warning at the second"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "$r"'
            - 'after the load: unexpected error cells-no-default-prop at "<matrix><setup><row name=\"s\">1 2</row></setup>$s</matrix>"'
```

### matrix.size: `numRows` and `numColumns` are its size, whatever is written in it

**Statement.** With `numRows` or `numColumns` written, the matrix has that many rows or columns: those
its content gives, from the first, and the rest filled with `defaultEntry`; so is a matrix whose content
is a matrix. In a matrix with no
content, the one not written is 1, so `<matrix numRows="2"/>` is a column of two zeros. A size written
as text that isn't a number, as `0` or as a negative number, is an error at the attribute, read as not
written (DIAGNOSTICS-2.8); one that isn't whole is rounded to the nearest whole number, with no diagnostic, as a matrix
input's is (matrixInput.size-attribute). There is an info at a size or a `defaultEntry` a reader can clear
(DIAGNOSTICS-2.9).

```yaml case
name: a size with no entries is filled with 0, or the defaultEntry
doenetML: |
    <p><matrix numRows="2"/>|<matrix numColumns="2"/>|<matrix defaultEntry="q" numRows="2" numColumns="2"/></p>
expect: { shows: "\\begin{bmatrix} 0 \\ 0 \\end{bmatrix}|\\begin{bmatrix} 0 & 0 \\end{bmatrix}|\\begin{bmatrix} q & q \\ q & q \\end{bmatrix}" }
```

```yaml case
name: rows and columns past the size are cut off, and those the content doesn't have filled out
doenetML: |
    <p><matrix numRows="3" numColumns="2"><row>a b c</row><row>d e f</row></matrix>|<matrix numRows="3" numColumns="2"><column>a d</column><column>b e</column><column>c f</column></matrix>|<matrix numRows="1"><row>a b</row><row>c d</row></matrix></p>
expect: { shows: "\\begin{bmatrix} a & b \\ d & e \\ 0 & 0 \\end{bmatrix}|\\begin{bmatrix} a & b \\ d & e \\ 0 & 0 \\end{bmatrix}|\\begin{bmatrix} a & b \\end{bmatrix}" }
```

```yaml case
name: a size that is no number, or negative, is an error at the attribute, read as not written
principle: DIAGNOSTICS-2.8
doenetML: |
    <p><matrix numRows="abc"><row>1 2</row></matrix>|<matrix numColumns="-1"><row>1 2</row></matrix></p>
expect: { shows: "\\begin{bmatrix} 1 & 2 \\end{bmatrix}⟦⟧|\\begin{bmatrix} 1 & 2 \\end{bmatrix}⟦⟧", diagnostics: [{ level: error, marks: 'numRows="abc"' }, { level: error, marks: 'numColumns="-1"' }] }
expectedFailures:
    js:
        ref: "#3072"
        reason: "no error, and no error box"
        fails:
            - "after the load: shows"
            - 'no error at "numRows=\"abc\""'
            - 'no error at "numColumns=\"-1\""'
```

```yaml case
name: a size that isn't whole is rounded to the nearest whole number
principle: ATTRIBUTES-1.1
doenetML: |
    <p name="p"><matrix numRows="1.5" numColumns="2"/>|<matrix numRows="1.4" numColumns="2"/></p>
expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} 0 & 0 \\ 0 & 0 \\end{bmatrix}|\\begin{bmatrix} 0 & 0 \\end{bmatrix}" }] }
```

```yaml case
name: a size of 0 is an error at the attribute, read as not written
principle: DIAGNOSTICS-2.8
doenetML: |
    <p name="p"><matrix numRows="0" numColumns="2"/>|<matrix numColumns="0"><row>1 2</row></matrix></p>
expect:
    showsOf: [{ name: p, shows: "\\begin{bmatrix} 0 & 0 \\end{bmatrix}⟦⟧|\\begin{bmatrix} 1 & 2 \\end{bmatrix}⟦⟧" }]
    diagnostics: [{ level: error, marks: 'numRows="0"' }, { level: error, marks: 'numColumns="0"' }]
expectedFailures:
    js:
        ref: "#6018"
        reason: "no error, and no error box"
        fails:
            - 'after the load: p shows'
            - 'after the load: no error at "numRows=\"0\""'
            - 'after the load: no error at "numColumns=\"0\""'
```

```yaml case
name: a content that is a matrix is cut and filled out to the size
doenetML: |
    <setup><matrix name="A"><row>1 2 3</row></matrix><math name="M">$A</math></setup>
    <p><matrix numRows="2" numColumns="2">$A</matrix>|<matrix numRows="2" numColumns="2">$M</matrix></p>
expect: { shows: "\\begin{bmatrix} 1 & 2 \\ 0 & 0 \\end{bmatrix}|\\begin{bmatrix} 1 & 2 \\ 0 & 0 \\end{bmatrix}" }
```

```yaml case
name: a size from inputs follows them, and an entry cut off comes back
principle: ATTRIBUTES-1.2
doenetML: |
    <mathInput name="r" prefill="3"/><mathInput name="c" prefill="2"/>
    <p name="p"><matrix name="A" numRows="$r" numColumns="$c"><row>a b c</row><row>d e f</row></matrix>|$A.numRows $A.numColumns</p>
    <p name="q"><matrix numRows="$r" numColumns="$c"><column>a d</column><column>b e</column><column>c f</column></matrix></p>
expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} a & b \\ d & e \\ 0 & 0 \\end{bmatrix}|3 2" }, { name: q, shows: "\\begin{bmatrix} a & b \\ d & e \\ 0 & 0 \\end{bmatrix}" }], diagnostics: [{ level: info, marks: 'numRows="$r"' }, { level: info, marks: 'numColumns="$c"' }, { level: info, marks: 'numRows="$r"' }, { level: info, marks: 'numColumns="$c"' }] }
steps:
    - { do: typeMath, name: c, value: "3", expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} a & b & c \\ d & e & f \\ 0 & 0 & 0 \\end{bmatrix}|3 3" }, { name: q, shows: "\\begin{bmatrix} a & b & c \\ d & e & f \\ 0 & 0 & 0 \\end{bmatrix}" }] } }
    - { do: typeMath, name: r, value: "1", expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} a & b & c \\end{bmatrix}|1 3" }, { name: q, shows: "\\begin{bmatrix} a & b & c \\end{bmatrix}" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "numRows=\"$r\""'
            - 'no info at "numColumns=\"$c\""'
    cells:
        ref: "#2965, #5180"
        reason: "a size from a reference is refused; no info at load where a reader could cause it"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'no info at "numRows=\"$r\""'
            - 'no info at "numColumns=\"$c\""'
            - 'unexpected error cells-unsupported at "<matrix name=\"A\" numRows=\"$r\" numColumns=\"$c\"><row>a b c</row><row>d e f</row></matrix>"'
            - 'unexpected error cells-unsupported at "<matrix numRows=\"$r\" numColumns=\"$c\"><column>a d</column><column>b e</column><column>c f</column></matrix>"'
            - "after step 1 (typeMath): p shows"
            - "after step 1 (typeMath): q shows"
            - "after step 2 (typeMath): p shows"
            - "after step 2 (typeMath): q shows"
```

```yaml case
name: a defaultEntry from an input follows it
principle: ATTRIBUTES-1.2
doenetML: |
    <mathInput name="e" prefill="q"/>
    <p name="p"><matrix numRows="2" numColumns="2" defaultEntry="$e"><row>a</row></matrix></p>
expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} a & q \\ q & q \\end{bmatrix}" }], diagnostics: [{ level: info, marks: 'defaultEntry="$e"' }] }
steps:
    - { do: typeMath, name: e, value: "k", expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} a & k \\ k & k \\end{bmatrix}" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "defaultEntry=\"$e\""'
```

### matrix.reading-settings: its entries are read with the settings of what holds them

**Statement.** An entry written as text is read as a `<math>` with the matrix's settings reads it:
`functionSymbols`, `referencesAreFunctionSymbols`, `splitSymbols` and `parseScientificNotation`. A `<row>` or a `<column>` that
writes one of them reads its entries by its own. A `<math>` that is an entry is read by those it
writes, and takes the `functionSymbols`, `splitSymbols` and `parseScientificNotation` it doesn't from its row or column, or the
matrix, as a `<math>` in a `<math>` does (INHERITANCE-1.8).

```yaml case
name: functionSymbols on the matrix, a row, a column or an entry
doenetML: |
    <p name="p"><matrix><row>f(x) g(x)</row><row>h(x) a(x)</row></matrix>|<matrix functionSymbols="h"><row>f(x) g(x)</row><row>h(x) a(x)</row></matrix></p>
    <p name="q"><matrix functionSymbols="h a"><row><math functionSymbols="g">h(x)</math> <math functionSymbols="g">g(x)</math> a(x)</row><row functionSymbols="h">h(x) a(x) <math functionSymbols="b">b(x)</math></row></matrix>|<matrix functionSymbols="h a"><column><math functionSymbols="g">h(x)</math> <math functionSymbols="g">g(x)</math> a(x)</column><column functionSymbols="h">h(x) a(x) <math functionSymbols="b">b(x)</math></column></matrix></p>
expect:
    showsOf:
        - { name: p, shows: "\\begin{bmatrix} f(x) & g(x) \\ h x & a x \\end{bmatrix}|\\begin{bmatrix} f x & g x \\ h(x) & a x \\end{bmatrix}" }
        - { name: q, shows: "\\begin{bmatrix} h x & g(x) & a(x) \\ h(x) & a x & b(x) \\end{bmatrix}|\\begin{bmatrix} h x & h(x) \\ g(x) & a x \\ a(x) & b(x) \\end{bmatrix}" }
```

```yaml case
name: a math that is an entry and writes no functionSymbols takes those of its row or the matrix
principle: INHERITANCE-1.8
doenetML: |
    <p><matrix functionSymbols="h"><row><math>h(x)</math> h(x)</row></matrix>|<matrix><column functionSymbols="h"><math>h(x)</math> <math functionSymbols="f">h(x)</math></column></matrix></p>
expect: { shows: "\\begin{bmatrix} h(x) & h(x) \\end{bmatrix}|\\begin{bmatrix} h(x) \\ h x \\end{bmatrix}" }
```

```yaml case
name: parseScientificNotation on the matrix or a row reads their entries, and the maths among them that write none
principle: INHERITANCE-1.8
doenetML: |
    <p><matrix parseScientificNotation><row>1E2 <math>1E2</math></row></matrix>|<matrix><row parseScientificNotation>1E2</row><row>3E</row></matrix></p>
expect: { shows: "\\begin{bmatrix} 100 & 100 \\end{bmatrix}|\\begin{bmatrix} 100 \\ 3 E \\end{bmatrix}" }
```

```yaml case
name: referencesAreFunctionSymbols on a row, a column or an entry
doenetML: |
    <setup><math name="f">f</math><math name="g">g</math><math name="h">h</math></setup>
    <p><matrix><row>$f(x) $g(x)</row><row referencesAreFunctionSymbols="$g">$f(x) $g(x)</row></matrix>|<matrix><column referencesAreFunctionSymbols="$h">$h(x) <math referencesAreFunctionSymbols="$f">$f(x)</math></column><column>$h(x) $f(x)</column></matrix></p>
expect: { shows: "\\begin{bmatrix} f x & g x \\ f x & g(x) \\end{bmatrix}|\\begin{bmatrix} h(x) & h x \\ f(x) & f x \\end{bmatrix}" }
```

```yaml case
name: referencesAreFunctionSymbols on the matrix is its rows' and columns' that write none
doenetML: |
    <setup><math name="f">f</math><math name="g">g</math></setup>
    <p><matrix referencesAreFunctionSymbols="$f"><row>$f(x) $g(x)</row><row referencesAreFunctionSymbols="$g">$f(x) $g(x)</row></matrix>|<matrix referencesAreFunctionSymbols="$f"><column>$f(x) $g(x)</column></matrix></p>
expect: { shows: "\\begin{bmatrix} f(x) & g x \\ f x & g(x) \\end{bmatrix}|\\begin{bmatrix} f(x) \\ g x \\end{bmatrix}" }
```

```yaml case
name: splitSymbols on the matrix, a row, a column or an entry
principle: INHERITANCE-1.8
doenetML: |
    <p name="p"><matrix><row>xy yz</row><row>ab bc</row></matrix>|<matrix splitSymbols="false"><row>xy yz</row><row>ab bc</row></matrix></p>
    <p name="q"><matrix splitSymbols="false"><row>xy <math splitSymbols>yz</math> <math>zx</math></row><row splitSymbols>ab <math splitSymbols="false">bc</math> <math>ca</math></row></matrix>|<matrix splitSymbols="false"><column>xy <math splitSymbols>yz</math> <math>zx</math></column><column splitSymbols>ab <math splitSymbols="false">bc</math> <math>ca</math></column></matrix></p>
expect:
    showsOf:
        - { name: p, shows: "\\begin{bmatrix} x y & y z \\ a b & b c \\end{bmatrix}|\\begin{bmatrix} \\operatorname{xy} & \\operatorname{yz} \\ \\operatorname{ab} & \\operatorname{bc} \\end{bmatrix}" }
        - { name: q, shows: "\\begin{bmatrix} \\operatorname{xy} & y z & \\operatorname{zx} \\ a b & \\operatorname{bc} & c a \\end{bmatrix}|\\begin{bmatrix} \\operatorname{xy} & a b \\ y z & \\operatorname{bc} \\ \\operatorname{zx} & c a \\end{bmatrix}" }
```

## Its properties

### matrix.properties: its size, its value, and how it is shown

**Statement.** `$A.numRows` and `$A.numColumns` are its numbers of rows and of columns, and
`$A.matrixSize` is a list of the two. `$A.value` and `$A.matrix` are the matrix; `$A.text` is its
rows in brackets, `[[a, b], [c, d]]`, and `$A.latex` its LaTeX. `$A.rows` is a list of its rows and
`$A.columns` one of its columns, each a vector (#3495): `$A.rows[2]` is the second row, as
`$A[2]` is, `$A.columns[2]` the second column, and a second index gives an entry. `$A.vector` is the one
column or the one row of a matrix that has only one, as a vector, and a change to it goes to the entries
(INTERACTION-1.2); a vector of another length is refused. With `displayBlanks="false"` a blank in
an entry is shown as nothing, in its text too, as in a `<math>`.

```yaml case
name: the size, the value, the text and the LaTeX
doenetML: |
    <setup><matrix name="A"><row>a b c</row><row>d e f</row></matrix></setup>
    <p>$A.numRows|$A.numColumns|$A.matrixSize|$A.value|$A.matrix|$A.text|$A.latex</p>
expect: { shows: "2|3|2, 3|\\begin{bmatrix} a & b & c \\ d & e & f \\end{bmatrix}|\\begin{bmatrix} a & b & c \\ d & e & f \\end{bmatrix}|[[a, b, c], [d, e, f]]|\\begin{bmatrix} a & b & c \\\\ d & e & f \\end{bmatrix}" }
```

```yaml case
name: rows and columns are lists of vectors, whose index gives an entry
principle: [math.entries, LISTS-1.3]
doenetML: |
    <setup><matrix name="A"><row>1 2 3</row><row>4 5 6</row></matrix></setup>
    <p name="p">$A.rows.numItems|$A.columns.numItems</p><p name="q"><boolean>$A.rows[2] = ⟨4,5,6⟩</boolean>|<boolean>$A.columns[2] = ⟨2,5⟩</boolean></p><p name="r">$A.rows[2][3]|$A.columns[2][1]</p>
expect: { showsOf: [{ name: p, shows: "2|3" }, { name: q, shows: "true|true" }, { name: r, shows: "6|2" }] }
expectedFailures:
    js:
        ref: "#3495"
        reason: "$A.rows and $A.columns are errors, and an entry of one is a matrix"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: unexpected error  at "$A.rows.numItems": Cannot read properties of undefined (reading ''defaultValue'')'
            - 'after the load: unexpected error  at "$A.columns.numItems": Cannot read properties of undefined (reading ''defaultValue'')'
    cells:
        ref: "#3495"
        reason: "an entry of one is a matrix, not a vector, and numItems after either is refused"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'unexpected error cells-path-too-deep at "$A.rows.numItems"'
            - 'unexpected error cells-path-too-deep at "$A.columns.numItems"'
```

```yaml case
name: displayBlanks false shows a blank in an entry as nothing, in the text too
doenetML: |
    <setup><matrix name="A"><row>2+() 3+()</row></matrix><matrix name="B" displayBlanks="false"><row>2+() 3+()</row></matrix></setup>
    <p name="p">$A.text|$B.text</p><p name="q">$A|$B</p>
expect: { showsOf: [{ name: p, shows: "[[2 + ＿, 3 + ＿]]|[[2 + , 3 + ]]" }, { name: q, shows: "\\begin{bmatrix} 2 + ＿ & 3 + ＿ \\end{bmatrix}|\\begin{bmatrix} 2 + & 3 + \\end{bmatrix}" }] }
expectedFailures:
    js:
        ref: "#5375"
        reason: "a reference to the matrix shows its blanks"
        fails:
            - "after the load: q shows"
```

```yaml case
# Pinned: both cores agree, and no principle decides it.
name: vector is a column or a row as a vector, and what is typed for it goes to the entries
doenetML: |
    <matrix name="A"><row>a</row><row>b</row></matrix><matrix name="B"><row>c d</row></matrix><mathInput name="i" bindValueTo="$A.vector"/><mathInput name="j" bindValueTo="$B.vector"/>
    <p name="p"><boolean>$A.vector = (a,b)</boolean> $A[1][1] $A[2][1] $B[1][1] $B[1][2]</p>
expect: { showsOf: [{ name: p, shows: "true a b c d" }] }
steps:
    - { do: typeMath, name: i, value: "(1,2)", expect: { showsOf: [{ name: p, shows: "false 1 2 c d" }] } }
    - { do: typeMath, name: j, value: "(3,4)", expect: { showsOf: [{ name: p, shows: "false 1 2 3 4" }] } }
    - { do: typeMath, name: i, value: "(5,6,7)", expect: { showsOf: [{ name: p, shows: "false 1 2 3 4" }] } }
```

## Changing it

### matrix.change: a change to an entry, through an index, an extend or a matrix made from it, is the matrix's

**Statement.** A change to one entry of a matrix, through an index into it, an extend of it or a
matrix whose content is a reference to it, goes to the matrix (NAMES-1.3, INTERACTION-1.2), and
everything that reads the matrix follows. It may change an entry that no content gives, one filled
with the default; the other entries filled in keep following `defaultEntry`, and the one changed
keeps its value. A `copy`'s entries are its own (COPIES-1.1). A reload keeps the change
(SAVING-2.1).

```yaml case
name: an entry changed through an index into the matrix, its extends and the matrices made from it, and a copy's its own
principle: [NAMES-1.3, INTERACTION-1.2, SAVING-2.1]
doenetML: |
    <setup><matrix name="B"><row>a b</row><row>c d</row></matrix><matrix name="Be" extend="$B"/><matrix name="Bv" extend="$B.value"/><matrix name="Bc">$B</matrix><matrix name="Bm"><matrix extend="$Be"/></matrix><matrix name="C" copy="$B"/></setup>
    <mathInput name="i1" bindValueTo="$B[1][1]"/><mathInput name="i2" bindValueTo="$Be[1][2]"/><mathInput name="i3" bindValueTo="$Bv[2][1]"/><mathInput name="i4" bindValueTo="$Bc[2][2]"/><mathInput name="i5" bindValueTo="$Bm[1][1]"/><mathInput name="i6" bindValueTo="$C[1][1]"/>
    <p name="p">$B|$Bm|$C</p>
expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}|\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}|\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}" }] }
steps:
    - { do: typeMath, name: i1, value: "1", expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} 1 & b \\ c & d \\end{bmatrix}|\\begin{bmatrix} 1 & b \\ c & d \\end{bmatrix}|\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}" }] } }
    - { do: typeMath, name: i2, value: "2", expect: {} }
    - { do: typeMath, name: i3, value: "3", expect: {} }
    - { do: typeMath, name: i4, value: "4", expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}|\\begin{bmatrix} 1 & 2 \\ 3 & 4 \\end{bmatrix}|\\begin{bmatrix} a & b \\ c & d \\end{bmatrix}" }] } }
    - { do: typeMath, name: i5, value: "5", expect: {} }
    - { do: typeMath, name: i6, value: "6", expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} 5 & 2 \\ 3 & 4 \\end{bmatrix}|\\begin{bmatrix} 5 & 2 \\ 3 & 4 \\end{bmatrix}|\\begin{bmatrix} 6 & b \\ c & d \\end{bmatrix}" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} 5 & 2 \\ 3 & 4 \\end{bmatrix}|\\begin{bmatrix} 5 & 2 \\ 3 & 4 \\end{bmatrix}|\\begin{bmatrix} 6 & b \\ c & d \\end{bmatrix}" }] } }
```

```yaml case
name: the one entry of a matrix, from text, a math or a reference, takes a change
principle: NAMES-1.3
doenetML: |
    <setup><math name="m">y</math><matrix name="B">2x</matrix><matrix name="C"><math>z</math></matrix><matrix name="D">$m</matrix></setup>
    <mathInput name="i" bindValueTo="$B[1][1]"/><mathInput name="j" bindValueTo="$C[1][1]"/><mathInput name="k" bindValueTo="$D[1][1]"/><p name="p">$B.text|$C.text|$D.text|$m</p>
expect: { showsOf: [{ name: p, shows: "[[2 x]]|[[z]]|[[y]]|y" }] }
steps:
    - { do: typeMath, name: j, value: "7", expect: { showsOf: [{ name: p, shows: "[[2 x]]|[[7]]|[[y]]|y" }] } }
    - { do: typeMath, name: k, value: "9", expect: { showsOf: [{ name: p, shows: "[[2 x]]|[[7]]|[[9]]|9" }] } }
    - { do: typeMath, name: i, value: "8", expect: { showsOf: [{ name: p, shows: "[[8]]|[[7]]|[[9]]|9" }] } }
```

```yaml case
name: an entry the size alone gives takes a change, kept through a reload
principle: SAVING-2.1
doenetML: |
    <setup><matrix name="A" numRows="2" numColumns="2"/><matrix name="E" extend="$A"/></setup><mathInput name="i" bindValueTo="$A[1][2]"/><p name="p">$A|$E</p>
expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} 0 & 0 \\ 0 & 0 \\end{bmatrix}|\\begin{bmatrix} 0 & 0 \\ 0 & 0 \\end{bmatrix}" }] }
steps:
    - { do: typeMath, name: i, value: "5x", expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} 0 & 5 x \\ 0 & 0 \\end{bmatrix}|\\begin{bmatrix} 0 & 5 x \\ 0 & 0 \\end{bmatrix}" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "\\begin{bmatrix} 0 & 5 x \\ 0 & 0 \\end{bmatrix}|\\begin{bmatrix} 0 & 5 x \\ 0 & 0 \\end{bmatrix}" }] } }
```

```yaml case
name: the entries filled in keep following defaultEntry after an entry is changed, a written one or a filled one, which keeps its value
principle: [ATTRIBUTES-1.2, SAVING-2.1]
doenetML: |
    <mathInput name="e" prefill="q"/><setup><matrix name="A" numRows="2" numColumns="2" defaultEntry="$e"><row>a</row></matrix></setup>
    <mathInput name="i" bindValueTo="$A[1][1]"/><mathInput name="j" bindValueTo="$A[2][2]"/><p name="p">$A.text</p>
expect: { showsOf: [{ name: p, shows: "[[a, q], [q, q]]" }], diagnostics: [{ level: info, marks: 'defaultEntry="$e"' }] }
steps:
    - { do: typeMath, name: i, value: "5", expect: { showsOf: [{ name: p, shows: "[[5, q], [q, q]]" }] } }
    - { do: typeMath, name: e, value: "k", expect: { showsOf: [{ name: p, shows: "[[5, k], [k, k]]" }] } }
    - { do: typeMath, name: j, value: "7", expect: { showsOf: [{ name: p, shows: "[[5, k], [k, 7]]" }] } }
    - { do: typeMath, name: e, value: "m", expect: { showsOf: [{ name: p, shows: "[[5, m], [m, 7]]" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "[[5, m], [m, 7]]" }] } }
expectedFailures:
    js:
        ref: "#5421, #3949"
        reason: "the entries filled in keep what they were when another was changed; no info at load where a reader could cause it"
        fails:
            - 'no info at "defaultEntry=\"$e\""'
            - "after step 2 (typeMath): p shows"
            - "after step 3 (typeMath): p shows"
            - "after step 4 (typeMath): p shows"
            - "after step 5 (reload): p shows"
```

## Open items

- **What a cleared `defaultEntry` gives**: not stated. On the JavaScript core the entries filled in are blanks,
  not `0`.

- **`$A.vector`** of a matrix with several rows and several columns. Not stated: both cores give the matrix.
