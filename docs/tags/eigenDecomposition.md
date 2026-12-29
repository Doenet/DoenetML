# `<eigenDecomposition>`

What an `<eigenDecomposition>` gives, so far only what is decided: how its eigenvalues and
eigenvectors are read, and which eigenvector it gives. This is a tag spec ([README](README.md)): each statement has an id from
what it says, and under it the cases that check it, run on the JavaScript core and the cells core.

## The results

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

- **What else an `<eigenDecomposition>` does** (what it takes, a matrix that isn't square or holds a
  symbol, its display settings): not stated yet.
