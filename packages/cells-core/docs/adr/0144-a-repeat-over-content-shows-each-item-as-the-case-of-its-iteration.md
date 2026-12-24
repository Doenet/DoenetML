# A repeat over content shows each item as the case of its iteration

Status: partly implemented 2026-12-24 (#3825;
`compile/stages/outline/repeat_items.rs` `content_items`, `item_cases`;
`compile/stages/plan/choice.rs`, `iterates.rs`). A single reference to a
group is an item here only when its children are no values of one type:
whether a group of several values is one item is #4057, parked. Builds
on ADR 0140 (a choice shown
again links to its source's) and on CHOICES-1.5 (a name after a choice is
read in every branch).

## Context

A `<repeat for>` over references whose items are content, not values (a
`<p>`, a `<group>` of several components, a group of components of
different types; REPEATS-2.1), shows each item where `$v` is written, and
`$v.P` names the `P` of the item of the iteration. Its items are known at
load: each reference names one component, or a group, one item.

The core typed such an item as nothing it could plan. `$v` read whole was
`cells-unsupported` ("reads whole an item that holds several
components"), a `for` of a paragraph and a group was refused ("items are
no values of one type"), and `$v.P` over several references was "not read
yet". A value can't carry content: the item has to be the item's
components, shown again in each iteration.

That is what a conditional already is. Its branches are the item's
possible contents, a bare reference to it shows the chosen case again
(linked to its source's, ADR 0140), and a name after it is read in every
branch, an error at load when a branch lacks it or two disagree on its
type (CHOICES-1.5): the rule REPEATS-2.1 states for `$v.P`.

## Decision

1. **The item of a repeat over content is a choice whose case is the
   iteration.** When every reference of `for` names, whole, one content
   component or a `<group>` (empty groups are no items), outlining makes
   the item (`valueName`) a reactive choice of the type `<group rendered>`
   is: branch `k`
   holds an extend of the component reference `k` names, its names lifted
   to the branch's root as a copied case's are (`copy_cases`). Its choice
   is the iteration's position (`ScopeConst::IterIndex`), never a
   condition: in iteration `k` it shows item `k`. It is a child of the
   iteration, so its cases are built, and hidden: only what `$v` shows
   of it is drawn.

2. **The repeat counts its items.** Its count is the number of branches,
   a constant; its item is planned as the choice, not as a value.

3. **`$v` and `$v.P` are read as a choice's.** A bare `$v` in the body is
   a conditional following the item (`copy_cases`), its case `k` linked to
   branch `k`'s component, so it shows the item; `$v.P` names `P` in every
   branch, as `$cc.P` does, with CHOICES-1.5's errors.

## Consequences

- The item is in the tree beside what `$v` shows of it, so a walk that
  counts components (section numbers, scores) skips it:
  `Plans::is_iteration_item` and `AggregateTree::is_iteration_item`
  (stream 21, 615afea36).
- repeats.md "a paragraph and a group of paragraphs are content", "a
  group of components of different types, and a group holding a group,
  are each one item" and the record-set cases whose `$d` is read whole
  are decided by this.
- A group whose conditionals each write `false` as every condition, with
  no else, is an empty group: no item. One that may show nothing, with
  nothing beside it, is an item or none as the run says: refused. Beside
  another component, it is part of one item of content.
- The item of a repeat over objects (points, polygons) is not a choice: it
  is chosen among them cell by cell, of the type they join at (a rectangle
  beside a triangle, a polygon), and a list of the object's own
  (`$v.vertices`) is refused.
- A reference that names a collection (a list, a repeat, a collect) keeps
  the paths it had: splicing its items, or a record set (CHOICES-1.5).
- `for` over sections (#4346) can ride on the same item, a section shown
  in each iteration, once a copied section is numbered among sections.
