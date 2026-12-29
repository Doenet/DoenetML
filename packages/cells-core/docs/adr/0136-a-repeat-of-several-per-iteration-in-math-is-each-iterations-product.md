# A repeat of several per iteration, read in math, is each iteration's product

Status: implemented 2026-12-23 (#3796: `AggOp::Products`, `SymKind::ListOfProducts`, `SourceReader::read_products`). Builds on ADR 0041 (decision 5: a
sequence read where a value is expected) and ADR 0127 (a derived prop is
planned only where the document reads it).

## Context

A `<repeat>` or a `<collect>` read where a value is expected is the list
of its items' values (ADR 0041, decision 5): the `values` aggregate
(`AggOp::Values`, `SymKind::ListOfMath`), one entry per component. A
repeat whose iterations each hold one component reads as the list of
them, and alone in round brackets as their tuple (`LeafShape::ListTuple`,
`SymKind::ListAsTuple`).

A repeat whose iterations each hold several components has no such list
today. The walk refuses it where a value is read (`cells-no-default-prop`,
57a2531bc): read as one entry per component it would make a `<sort>` of
it sort the components apart, and the spec makes that sort an error
(LISTS: "a sort of a repeat's iterations of several … is an error").

In math the current core reads such an iteration as the product of what
it holds, as it reads a `<group>` of several written there
(PLACEMENT-1.1): `<math simplify>($r)</math>` of a repeat whose
iterations hold `<number>$v^2</number> <math>x</math>` is
`(x, 4 x, 9 x)` (lists.md, "a repeat in brackets in a math gives an
entry for each iteration, the product of what the iteration holds").

The reader decides. The walk that resolves a bare reference to a
repeat does not know whether a math leaf or a sort's operand reads it,
so one `values` aggregate cannot serve both.

## Decision

A collection of iterations gets a second derived aggregate, `products`
(`AggOp::Products` over `Iterations`): one entry
per iteration, the product of the values its components hold, built by
`SymKind::ListOfProducts { per }` with `per` the components a stamped
iteration holds (the engine's `reduce_entries(Product)` of each chunk).

- It is derived (ADR 0127): planned only in a document whose math reads a
  bare reference to a repeat whose iterations hold several, so no other
  document pays for it.
- A math leaf naming such a repeat bare reads `products`, not `values`;
  the type pass picks it where it settles the leaf's shape, from the
  reader (a math leaf) and the repeat's iteration shape. Everything else
  that reads a value (a sort, a typed list, a `<count>`) still reads
  `values`, and the one-component rule keeps refusing those.
- Outside brackets it is a list in math, a type mismatch (LISTS-1.7,
  `doenet-w0203`), as any list is there; alone in round brackets, the
  tuple of its entries (`ListAsTuple`).

## Considered options

- One `values` of products everywhere: a sort of the repeat would sort
  products, where the spec asks for an error.
- Products at the walk, chosen by the reader: the walk resolves a
  reference once, for every reader of it.
- Rewriting the math text, a group per iteration inlined as for a written
  group: a repeat's count is known only when built.

## Consequences

- The live census grows by one derived aggregate per repeat-like type
  that iterates (`repeat`, `repeatForSequence`); nothing grows where it
  is not read.
- A one-way operator, `SymKind::ListOfProducts { per }`, reads `ListOfMath`'s pairs; `ListOfMath` is unchanged.

## Left

- A collect of components each holding several (no iteration shape to
  chunk by) stays refused.
