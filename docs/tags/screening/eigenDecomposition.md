# Screening: the tests of `<eigenDecomposition>`

Where each of the JavaScript core's tests in `eigenDecomposition.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`eigenDecomposition.test.ts`](../../../packages/doenetml-worker-javascript/src/test/linearAlgebra/eigenDecomposition.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests are screened against the [`<eigenDecomposition>`](../eigenDecomposition.md) spec. They read
one eigenvalue by a name of its own (`$e.eigenvalue1`), which PROPERTIES-1.5 replaces with an index, and
expect the eigenvalues in an order the spec leaves open. They compare the ratio of an eigenvector's
entries; which multiple is given is `eigenDecomposition.sign`'s.

## [`eigenDecomposition.test.ts`](../../../packages/doenetml-worker-javascript/src/test/linearAlgebra/eigenDecomposition.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 45 | 2x2 matrices | tag spec case | `eigenDecomposition.values: the eigenvalues and eigenvectors of matrices of two and three rows, from fractions and from a matrix tag`, `eigenDecomposition.values: complex eigenvalues, and their eigenvectors, of matrices of two and three rows`, `eigenDecomposition.lists: eigenvalues and eigenvectors in a list, a sort and a repeat, and by an index` | A matrix with real eigenvalues and one with complex ones, each of two rows, with the eigenvalues and eigenvectors read as a list and one at a time. | internal |
| 373 | 2x2 matrices, fractions | tag spec case | `eigenDecomposition.values: the eigenvalues and eigenvectors of matrices of two and three rows, from fractions and from a matrix tag`, `eigenDecomposition.values: complex eigenvalues, and their eigenvectors, of matrices of two and three rows` | The same with entries written as fractions. The case has the real one. | internal |
| 700 | 3x3 matrices with real eigenvectors | tag spec case | `eigenDecomposition.values: each eigenvector of a matrix of three rows is one, its eigenvalue the factor the matrix multiplies it by` | The same matrix. | internal |
| 788 | 3x3 matrix, center and spirals | tag spec case | `eigenDecomposition.values: complex eigenvalues, and their eigenvectors, of matrices of two and three rows` | Three matrices of three rows with a pair of complex eigenvalues. The case has one with whole numbers. | internal |
| 936 | incomplete set of eigenvectors | tag spec case | `eigenDecomposition.values: a repeated eigenvalue with one eigenvector is given twice, and its eigenvector once` | The same matrix. | internal |
