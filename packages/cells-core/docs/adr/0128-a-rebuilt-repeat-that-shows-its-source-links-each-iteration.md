# A rebuilt repeat that shows its source links each iteration

Status: implemented 2026-12-22 (`compile/stages/outline/repeat_copies.rs`
`link_rebuilt_iterations`, `compile/stages/outline/copies.rs`
`clone_children`, `compile/stages/plan/mod.rs` `refuse_stateful_extends`).
Builds on #3464 (a copy of a repeat rebuilt from its DoenetML).

## Context

A copy of a repeat, `copy="$r"` or a bare `$r`, is the repeat rebuilt
from its DoenetML where the copy stands (#3464, COPIES-1.10): its body is
outlined again from the source repeat's children, its count read as the
source's. That is right for a `copy`, which makes new iterations on
purpose (COPIES-1.1).

An `extend` of a repeat, and a bare `$r`, show the same repeat again
(REFERENCES-1.9, REFERENCES-1.3). Rebuilt the same way, they were a
second repeat that only looked the same:

- a `<selectRandomNumbers>`, a `<select>`, a sampler or a `<shuffle>` in
  an iteration drew again, so `$r` showed other values than `r`;
- an input in an iteration had state of its own, and so did any
  component a request writes: `bindValueTo="$q.r[3]"` through an extend
  `q` of a paragraph holding the repeat changed the extend's math, not
  the source's.

Each is a silent wrong value. A repeat inside a container copied by
`extend` or `copy` was refused outright (cells-uncopyable-type), because
a clone in a copied container aliases its original's ports and a repeat
has iterations no alias reaches.

## Decision

1. **Each component of a linked rebuild's iteration extends its
   counterpart.** When the rebuilt repeat shows its source again (an
   `extend`, a clone of one in a container copied by `extend`, or a bare
   `$r`), each component of its body written in the same DoenetML (the
   rows are matched by DAST node) gets an `extend` of its counterpart in
   the source's iteration of the same position: the path to the source,
   then `Step::Iter(IndexTerm::Iter(0))`, then the counterpart's element.
   It is planned as a clone of it (a bare copy, every port aliased), so
   the two are one component: one state, the same draws, and a write to
   either is the source's. The repeat's count is the source's.

2. **A repeat in a copied container is rebuilt where its clone stands.**
   `clone_children` no longer refuses a repeat rebuilt on copy: it makes
   the row, rebuilds its body from the original's DoenetML (reading the
   original's attributes, `Elem::attr_node`, as the row has no node of its
   own), and plans it as a copy of the original. Under an `extend` its
   iterations are linked by (1); under a `copy` they are its own.

3. **What can't be linked is refused, not shown with state of its own.**
   A component in a template inside an iteration (a repeat or a choice in
   it) has no counterpart reached by (1). After planning, a linked rebuild
   whose iterations still hold such a component that a reader changes
   (an input, an answer, a draggable object) or that draws is refused
   (`cells-unsupported`), at the written copy for a repeat in a copied
   container.

4. **What an extend writes that would make other iterations is an
   error.** An attribute that decides them (`for`, `from`, `length`, ...)
   is `doenet-e0056`; content of its own is `doenet-e0057`
   (REFERENCES-1.9).

## Consequences

- An extend of a repeat, a bare `$r`, and an extend of a paragraph or a
  group holding a repeat show the source's iterations, follow its count,
  and share its state and draws.
- A repeat in a container copied from a container copy (an extend of an
  extend of a group holding a repeat) stays refused
  (cells-uncopyable-type): rebuilt from a rebuilt clone, its linked
  iterations made a dependency cycle when its count changed.
- A `copyWithState` of a repeat stays refused: its iterations would need
  to start from the source's state, which (1) links instead of seeding.
  (Amended: see the addendum on a `copyWithState` of a repeat.)
- Writes through a linked iteration reach the source by the alias, as an
  extend's always do.

## Addendum: a conditional in a copied container (#3839)

A `<conditionalContent>` (or `<group rendered>`) keeps its cases in its
body, not its children, so a clone of one showed none of them. It is now
rebuilt where its clone stands, as a repeat is: its cases are outlined
again from its DoenetML (`add_choice` on the source node), and its
conditions are read where the clone stands.

- In a `copy`, that is the copy's own conditional, deciding its case from
  the copy's inputs (COPIES-1.1).
- In an extend or a bare `$g`, the conditions read the clones, which alias
  the original's, so it shows the same case. Its cases are made anew, so
  one whose cases hold what a reader changes or what is drawn is refused,
  by the same check as a repeat's iterations (`refuse_stateful_extends`).
  A `copyWithState` is refused the same way. Linking each case's components
  to the original's, as (1) does for iterations, is left for later.
- A `<select>` in a copied container stays refused (cells-uncopyable-type):
  rebuilt, it would draw again.
- An error at a bare `$g` copying a container is now reported at the
  reference. Before, the clone, written nowhere, carried it silently.
- A `<collect>` in a copied container is made again where its clone stands
  as well, gathering from what its `from` names there (#3868). An element
  made again from its DoenetML reads its source's `fixed`, `disabled` and
  their kin (`attr_node`), as it reads its other attributes.

## Addendum: keys of what a copy makes (CORE-REQUESTS row 13)

A repeat or a choice with no DoenetML node of its own (a clone or a
rebuild in a copied container, one outlining made) used to key its count
and iteration scopes by its copy's node, so a copy could hold only one, and
its saved scope levels named no owner (`[null, k]`), so two collided on a
reload. It now owns its scopes by a node made of its element key
(`ir::owner_node`), which sealing registers among the owners a saved level
names. A copy may hold several (a structural `<sequence>` and a repeat
over it), and their state comes back on a reload.

A bare `$s` of a repeat whose items follow its table (a structural
`<sequence>`, a `<lorem>`) is a clone of that table with an item of its
own, as such a repeat in a copied container is. An action in a case or an
iteration no longer counts as state an extend would make anew: it writes
its target, and an extend's is its own (REFERENCES-2.3).

## Addendum: a repeat in an iteration (#3015)

Decision 1 now reaches one level down and further: a repeat written in an
iteration of a linked rebuild links its own iterations to its counterpart's
in the source's iteration of the same position
(`link_rows`), the path to the source, then for each repeat on the way
its iteration (`IndexTerm::Iter` of its depth) and its element, then the
counterpart. An extend of a repeat of graphs of points shows the source's
points, reached through the extend's own name (`$rc[2].s[2].P`), and a
drag of either moves both. A select or a conditional in an iteration is
still not linked, and stays refused when it draws or holds what a reader
changes (decision 3).

## Addendum: a `copyWithState` of a repeat (2026-12-29)

A `copyWithState` of a repeat written as its own tag
(`<repeat copyWithState="$r"/>`) is no longer refused. It is rebuilt from
the source's DoenetML as a `copy` is (COPIES-1.10), and each component of
its iterations starts from the state and draws of its counterpart in the
source's iteration of the same position, the seeding a `copyWithState` of
a container holding a repeat already does (#4433, `link_rebuilt_iterations`
with `seed`). It is its own from then on: what a reader does to the source
afterwards doesn't reach it, nor the other way round (COPIES-1.2,
COPIES-1.3), and a `copy` of it starts as written.

A copy of a repeat (`copy` or `copyWithState`) makes iterations of its own,
so the view no longer takes the `hide` of what one holds from its referent's
component at the same place, as it does for a row a copy of a list makes
(`hidden_by_hide`). A text an iteration writes `hide="false"` on is shown in
the copy, though a reader hid the source's. A `copy` or `copyWithState` of a
name past an extend of a conditional (`$cc2.r`) is no repeat written in the
source (`doenet-e0071`), as one through the conditional itself is. An index
into such a copy named in a conditional (`$cc.rc[1].t`) is still refused
when its iterations hold more than one component (#5616).
