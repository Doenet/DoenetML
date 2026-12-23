# `hide` is a prop every type has, and `hidden` and `disabled` are read up the tree

Status: implemented 2026-12-22 (`components/define.rs` `HIDE`, `trailed`;
`components/derived.rs` `Up`; `compile/graph/walk.rs` `up_node`;
`build/expand/resolve.rs` `up_slot`). #2982. Amends ADR 0071 (a value's
`hide`), ADR 0122 (`disabled` read on a type with no flag) and ADR 0127
(a derived prop of every type). Builds on ADR 0123 and ADR 0124.

## Context

INHERITANCE-1.12 says every component takes `hide`, `false` included,
bound to a boolean that changes or not, and is not drawn while it holds,
with what is inside it. The current core reads it back as `$x.hide` and
answers `$x.hidden` (its own `hide` or an ancestor's), `$x.disabled` and
`$x.isResponse` on every type. In the cells core about 55 types declared
`hide` one by one (ADR 0071, as a display setting), and the rest refused
it as an attribute nothing reads (ADR 0021): 157 tags refused `hide`, and
the property probe (#2981) listed `hide` missing on 149 tags, `hidden` on
241, `isResponse` on 244 and `disabled` on 137, about 1,080 of exit
criterion 2's gaps.

Each of these, as a port on every element, would cost every element at
load whether a document reads it or not (ADR 0122, ADR 0127: about 145
bytes per port and element at the load's peak); `refs-10000` is within
2% of its budget.

## Decision

1. **`hide` is a trailing prop of every type.** The `component!` macro
   ends every table with `hide` (`define::HIDE`, a display setting, ADR
   0071) before the hold flags, unless the type declares a `hide` of its
   own (a point's, a repeat's, a select's, which their planners plan).
   It is planned as every display setting is (`plan_display`): the
   element's own attribute, a literal, a reference or a condition, else
   not given. So every tag takes `hide`, reads it back, and the view
   leaves out what it hides with what is inside (`hidden_by_hide`), with
   no code of the tag's. A case a reactive choice makes has it, not given.
   A type only its owner reads (a point's constraint) takes `hide` as it
   takes `fixed` and `fixLocation` (ADR 0087): accepted, holding nothing,
   as nothing draws it.
2. **`isResponse` is an echo of every type** (ADR 0124, ADR 0127): what
   the element writes, else its extend's referent's, else `false`, made
   where a reference reads it, with no port. A derived row with no type
   (`Derived::of` none) is a prop of every type that has no table prop of
   its name.
3. **`hidden` is read up the tree where a reference reads it.** A derived
   row may read up the tree (`Derived::up`). `hidden` is whether the
   component's `hide` holds or any ancestor's does (INHERITANCE-1.5:
   `hide="false"` can't unhide inside a hidden container): one `Truthy`
   per ancestor's `hide` and a `Max` over them, made in the template graph
   (`up_node`, through a template's repeat or choice) and in the build
   (`up_slot`) alike. The build reads a `hide` that holds a constant as
   one, so a port it elided (ADR 0123) or a case it made is no input; a
   constant that holds makes `hidden` the constant 1. A type that has a
   `hidden` of its own (a `<conditionalContent>`'s) keeps it.
4. **`disabled` of a type with no flag is its nearest ancestor's.** ADR
   0122 gives the flag only to what a reader works and to containers;
   `$m.disabled` of any other type is the flag of the nearest ancestor
   that has one, which already holds what that ancestor inherits, else
   false, read the same way. Its *attribute* stays refused on those types:
   INHERITANCE-1.4 makes it an attribute the tag doesn't have
   (DIAGNOSTICS-2.8), so the 154 tags that refuse `disabled` are an
   accepted divergence from the current core's schema, by that principle
   and ADR 0122, not a gap.
5. **A prop of every type is a choice's own.** `$s.disabled`,
   `$s.hidden` and `$s.isResponse` of a select or a conditional content
   read the choice, not the option it picks: they need no index
   (LISTS-2.3), as its `fixed` and `hide`.

## Considered options

- **`hidden` and `disabled` as trailing table props, planned as the hold
  flags are.** Rejected: a port on every element costs every load,
  including the perf shapes', most of whose elements are numbers and
  points (ADR 0127's measure would put `refs-10000` over its budget).
- **`hide` read up the tree too, with no port.** Rejected: `hide` is
  written and bound (`hide="$b"`), so it needs a cell where it is
  written; an unwritten one is a constant, which ADR 0123 elides where
  nothing reads it.

## Consequences

- Every tag takes `hide` and `$x.hide`, `$x.hidden`, `$x.isResponse`
  and `$x.disabled` resolve on every type: the probe's `hide` refusals
  and the four missing props of #2982 go (the counts are in the change's
  report).
- The perf gate's cells and instructions do not move: its shapes are
  numbers, points and maths, which had `hide`. Its graph and document
  gain a constant port each (a few hundred bytes per load). An unpruned
  load (the specs' cost snapshots) has a constant `hide` cell more per
  element of a type that had none.
- `hidden` costs a document only where a reference reads it: an
  operator per ancestor of what it reads.
- A row a copy of a list makes now has a `hide`, which it never writes:
  the view reads its `hide` of 0 (or not given) as none of its own, so
  the row stays hidden as the copied list's row at its place is
  (LISTS-1.5).

## Left

- `hide` on a `<case>` or `<else>`, which is no element of its own: it
  should hide the branch's content, as a container's `hide` does; it is
  refused (schema-gaps lists `case.hide`).
- `hide` on a curve's `<bezierControls>` and `<controlVectors>`, which
  hides those controls (`hiddenControls`): refused until the curve reads
  it, not accepted and dropped.

- `hidden` of an element a chosen reference reaches (`$r[$n].x.hidden`)
  reads its own `hide` only; its ancestors are the iteration's, which the
  reference does not name.
- `hidden` does not follow an extend's referent's `hide` (the view's
  `hidden_by_hide` does, for drawing).
- `disabled` on the choices and repeats that hold an input
  (`<conditionalContent disabled>`, `<repeat disabled>`): INHERITANCE-1.4
  names "any tag whose content can hold an input"; the cells core gives
  the flag to containers only.
- `doenetML` as a prop of every type (#2982's last part): a candidate to
  drop from the 0.8 schema (probe-status.md).
