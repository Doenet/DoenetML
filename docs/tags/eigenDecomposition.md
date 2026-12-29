# `<eigenDecomposition>`

What an `<eigenDecomposition>` gives: the eigenvalues and the eigenvectors of the matrix in it, how
they are read, and which eigenvector it gives. This is a tag spec ([README](README.md)): each statement has an id from
what it says, and under it the cases that check it, run on the JavaScript core and the cells core.

## The results

### eigenDecomposition.values: the eigenvalues and eigenvectors of the square matrix in it

**Statement.** An `<eigenDecomposition>` holds a square matrix, from a `<matrix>` or a math, its entries numbers,
written as fractions too. `eigenvalues` are its eigenvalues, one that
is repeated as many times as it is, complex ones included; and `eigenvectors` an eigenvector for each, in the
same order, so that the matrix times one is the eigenvalue times it. Where a repeated eigenvalue has
fewer independent eigenvectors than times it is repeated, only those are given: `numEigenvectors`, how many there are, is
then less than the size of the matrix. The values are numerical, so they are near the exact ones.

```yaml case
name: the eigenvalues and eigenvectors of matrices of two and three rows, from fractions and from a matrix tag
doenetML: |
    <setup><math name="A" format="latex">\begin{pmatrix}2/2 & 6/3\\8/4 & 5/5\end{pmatrix}</math><eigenDecomposition name="a">$A</eigenDecomposition>
    <matrix name="B"><row>2 0 0</row><row>0 3 0</row><row>0 0 5</row></matrix><eigenDecomposition name="b">$B</eigenDecomposition></setup>
    <p name="v"><sort>$a.eigenvalues</sort>|<sort>$b.eigenvalues</sort>|$a.numEigenvectors $b.numEigenvectors</p>
    <p name="s"><sort><number>$a.eigenvalues[1]*$a.eigenvectors[1].x*$a.eigenvectors[1].y</number><number>$a.eigenvalues[2]*$a.eigenvectors[2].x*$a.eigenvectors[2].y</number></sort></p>
    <p name="z"><sort><number>$b.eigenvalues[1]*$b.eigenvectors[1].x</number><number>$b.eigenvalues[2]*$b.eigenvectors[2].x</number><number>$b.eigenvalues[3]*$b.eigenvectors[3].x</number></sort></p>
expect:
    showsOf:
        - { name: v, shows: "-1, 3|2, 3, 5|2 3" }
        # an eigenvector of -1 is along (1,-1), and one of 3 along (1,1)
        - { name: s, shows: "0.5, 1.5" }
        # of the three, only the eigenvector of 2 has an x
        - { name: z, shows: "0, 0, 2" }
```

```yaml case
name: each eigenvector of a matrix of three rows is one, its eigenvalue the factor the matrix multiplies it by
doenetML: |
    <setup><matrix name="A"><row>1 2 3</row><row>4 5 6</row><row>7 8 9</row></matrix><eigenDecomposition name="e">$A</eigenDecomposition></setup>
    <p name="v"><sort><number displayDecimals="3">$e.eigenvalues[1]</number><number displayDecimals="3">$e.eigenvalues[2]</number><number displayDecimals="3">$e.eigenvalues[3]</number></sort></p>
    <p name="x"><repeatForSequence to="3" valueName="i"><number displayDecimals="3" displaySmallAsZero>$e.eigenvectors[$i].x+2*$e.eigenvectors[$i].y+3*$e.eigenvectors[$i].z-$e.eigenvalues[$i]*$e.eigenvectors[$i].x</number></repeatForSequence></p>
    <p name="y"><repeatForSequence to="3" valueName="i"><number displayDecimals="3" displaySmallAsZero>4*$e.eigenvectors[$i].x+5*$e.eigenvectors[$i].y+6*$e.eigenvectors[$i].z-$e.eigenvalues[$i]*$e.eigenvectors[$i].y</number></repeatForSequence></p>
    <p name="z"><repeatForSequence to="3" valueName="i"><number displayDecimals="3" displaySmallAsZero>7*$e.eigenvectors[$i].x+8*$e.eigenvectors[$i].y+9*$e.eigenvectors[$i].z-$e.eigenvalues[$i]*$e.eigenvectors[$i].z</number></repeatForSequence></p>
expect: { showsOf: [{ name: v, shows: "-1.117, 0, 16.117" }, { name: x, shows: "0, 0, 0" }, { name: y, shows: "0, 0, 0" }, { name: z, shows: "0, 0, 0" }] }
```

```yaml case
name: complex eigenvalues, and their eigenvectors, of matrices of two and three rows
doenetML: |
    <setup><math name="A" format="latex">\begin{pmatrix}1 & 2\\-2 & 1\end{pmatrix}</math><eigenDecomposition name="a">$A</eigenDecomposition>
    <math name="B" format="latex">\begin{pmatrix}0 & -1 & 0\\1 & 0 & 0\\0 & 0 & 5\end{pmatrix}</math><eigenDecomposition name="b">$B</eigenDecomposition></setup>
    <p name="s"><math simplify>$a.eigenvalues[1]+$a.eigenvalues[2]</math>|<math simplify>$a.eigenvalues[1]*$a.eigenvalues[2]</math>|<math simplify>$b.eigenvalues[1]+$b.eigenvalues[2]+$b.eigenvalues[3]</math>|<math simplify>$b.eigenvalues[1]*$b.eigenvalues[2]*$b.eigenvalues[3]</math>|$a.numEigenvectors $b.numEigenvectors</p>
    <p name="q"><math simplify>($a.eigenvalues[1]-1)^2</math>|<math simplify expand>2*$a.eigenvectors[1].y - ($a.eigenvalues[1]-1)*$a.eigenvectors[1].x</math>|<math simplify expand>2*$a.eigenvectors[2].y - ($a.eigenvalues[2]-1)*$a.eigenvectors[2].x</math></p>
    <p name="t"><repeatForSequence to="3" valueName="i"><math simplify expand>$b.eigenvectors[$i].y + $b.eigenvalues[$i]*$b.eigenvectors[$i].x</math></repeatForSequence>|<repeatForSequence to="3" valueName="i"><math simplify expand>($b.eigenvalues[$i]-5)*$b.eigenvectors[$i].z</math></repeatForSequence></p>
expect: { showsOf: [{ name: s, shows: "2|5|5|5|2 3" }, { name: q, shows: "-4|0|0" }, { name: t, shows: "0, 0, 0|0, 0, 0" }] }
```

```yaml case
name: a repeated eigenvalue with one eigenvector is given twice, and its eigenvector once
principle: PROPERTIES-1.1
doenetML: |
    <setup><math name="A" format="latex">\begin{pmatrix}0.9 & 0.1\\0 & 0.9\end{pmatrix}</math><eigenDecomposition name="e">$A</eigenDecomposition></setup>
    <p name="p">$e.eigenvalues|$e.eigenvectors|$e.numEigenvectors</p>
expect: { showsOf: [{ name: p, shows: "0.9, 0.9|(1, 0)|1" }] }
```

### eigenDecomposition.lists: `eigenvalues` and `eigenvectors` are properties of several values

**Statement.** `$e.eigenvalues` is a list of numbers and `$e.eigenvectors` a list of vectors, one for
each eigenvector found, and both do what any property of several values does (PROPERTIES-1.1,
PROPERTIES-1.5): an index picks one, a name after the index is that one's (`$e.eigenvectors[2].x`),
and written in a `<list>`, a `<sort>` or a repeat's `for` they are that many items. The order of the
eigenvalues isn't stated.

```yaml case
name: eigenvalues and eigenvectors in a list, a sort and a repeat, and by an index
principle: PROPERTIES-1.1
doenetML: |
    <setup><math name="A" format="latex">\begin{bmatrix}9 & 2\\2 & 6\end{bmatrix}</math><eigenDecomposition name="e">$A</eigenDecomposition><list name="l">$e.eigenvalues</list><list name="v">$e.eigenvectors</list></setup>
    <p name="n">$e.numEigenvectors $l.numItems $v.numItems</p>
    <p name="s"><sort>$e.eigenvalues</sort></p>
    <p name="t"><sort><repeat for="$e.eigenvectors" valueName="w"><number>$w.x</number></repeat></sort></p>
    <p name="i"><number>$e.eigenvalues[1] + $e.eigenvalues[2]</number>|<number>$e.eigenvectors[1].x^2 + $e.eigenvectors[1].y^2</number></p>
expect:
    showsOf:
        - { name: n, shows: "2 2 2" }
        - { name: s, shows: "5, 10" }
        - { name: t, shows: "-0.447, 0.894" }
        - { name: i, shows: "15|1" }
expectedFailures:
    cells:
        ref: "#2965"
        reason: "a repeat can't run over the eigenvectors"
        fails:
            - "after the load: t shows"
            - 'after the load: unexpected error cells-unsupported at "<repeat for=\"$e.eigenvectors\" valueName=\"w\"><number>$w.x</number></repeat>"'
            - 'after the load: unexpected error doenet-e0106 at "$w.x"'
```

### eigenDecomposition.sign: an eigenvector has length 1, its largest entry positive

**Statement.** An eigenvector is found only up to a factor, so one is fixed: it has length 1, and its
entry largest in size is positive, and real where the eigenvector is complex. Where two entries tie
for largest, the first of them is; entries equal up to rounding tie. So the same matrix gives the
same eigenvectors on every load. Which eigenvectors a repeated eigenvalue gives isn't stated.

```yaml case
name: the largest entry of each eigenvector is positive, wherever it is
doenetML: |
    <setup><math name="A" format="latex">\begin{bmatrix}9 & 2\\2 & 6\end{bmatrix}</math><eigenDecomposition name="e">$A</eigenDecomposition></setup>
    <p name="x"><sort><number>$e.eigenvectors[1].x</number><number>$e.eigenvectors[2].x</number></sort></p>
    <p name="y"><sort><number>$e.eigenvectors[1].y</number><number>$e.eigenvectors[2].y</number></sort></p>
expect:
    showsOf:
        - { name: x, shows: "-0.447, 0.894" }
        - { name: y, shows: "0.447, 0.894" }
```

```yaml case
name: of two entries equally large, the first is positive
doenetML: |
    <setup><math name="A" format="latex">\begin{bmatrix}2 & 1\\1 & 2\end{bmatrix}</math><eigenDecomposition name="e">$A</eigenDecomposition></setup>
    <p name="x">$e.eigenvectors[1].x $e.eigenvectors[2].x</p>
expect: { showsOf: [{ name: x, shows: "0.707 0.707" }] }
```

```yaml case
name: the largest entry of a complex eigenvector is real and positive
doenetML: |
    <setup><math name="A" format="latex">\begin{bmatrix}0 & 4\\-1 & 0\end{bmatrix}</math><eigenDecomposition name="e">$A</eigenDecomposition></setup>
    <p name="x">$e.eigenvectors[1].x $e.eigenvectors[2].x</p>
expect: { showsOf: [{ name: x, shows: "0.894 0.894" }] }
expectedFailures:
    js:
        ref: "#4826"
        reason: "the eigenvector is another multiple of it"
        fails:
            - "after the load: x shows"
    cells:
        ref: "#4826"
        reason: "the eigenvector is another multiple of it"
        fails:
            - "after the load: x shows"
```

```yaml case
name: of two entries tied for largest, the first is positive, also where they differ by rounding
doenetML: |
    <setup><math name="A" format="latex">\begin{bmatrix}2 & 1\\1 & 2\end{bmatrix}</math><eigenDecomposition name="e">$A</eigenDecomposition><math name="B" format="latex">\begin{bmatrix}0.1 & 0.3\\0.3 & 0.1\end{bmatrix}</math><eigenDecomposition name="f">$B</eigenDecomposition></setup>
    <p name="p"><number>$e.eigenvectors[1].x</number> <number>$e.eigenvectors[2].x</number> <number>$f.eigenvectors[1].x</number> <number>$f.eigenvectors[2].x</number></p>
expect: { showsOf: [{ name: p, shows: "0.707 0.707 0.707 0.707" }] }
```

## Open items

- **A matrix that isn't square, or that holds a symbol**: what it gives, and whether it is a warning, isn't stated.
- **Its display settings**: not stated yet.
