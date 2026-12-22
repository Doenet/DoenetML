# A point list lends its points their constraints

Status: implemented 2026-12-22 (`Flags::lends_owned`,
`compile/stages/outline/mod.rs` `read_by_owner`,
`compile/ir/record.rs` `parse_children`,
`components/geometry/point_list.rs` `plan`). Builds on ADR 0080 (a
point's constraints are one operator) and ADR 0041 (every list is a
sequence). Fixes #4255.

## Context

A constraint (`<constrainToGrid>`, `<constrainTo>`, ...) is an owned type:
only its owner, a `<point>`, plans it, from the members of its record. An
owned type has one owner (`ComponentDef::owner`). Anywhere else the
outline leaves it out, with `doenet-w0107`.

`<list type="point"><constrainToGrid/>(1.2,2.1) (3.4,4.4)</list>` writes a
point's constraint among a list's points. The current core constrains
each point of the list. In cells the constraint was left out, with a
warning, and the points weren't constrained.

## Decision

1. **A type may lend its items the owned children it declares.** The
   flag `lends_owned` says so. The type declares those children as a
   group of its own, as the owner does (a point list's `constraints`
   group lists a point's constraints). `owner` stays single: lending
   doesn't make the type an owner, and every other parent still leaves
   the child out with `doenet-w0107`.

2. **The outline leaves a lent child to its holder.** An owned child
   whose parent lends it is neither made nor warned about, just as under
   its owner. A `<list>` settles its type later, so the outline settles
   it here from its literal `type`. A list with no `type` written isn't
   known to be one of points, and still warns.

3. **The holder reads the lent children as members.** A list's record
   takes an element a group names as a member, and any other element as
   an entry (a `<point>` written in it).

4. **Each item is constrained as a point is.** The point list's planner
   runs a point's constraint program (`point::constrain`) on each
   entry's coordinates. A drag on an entry lands where the constraints
   put it.

## Consequences

- `<pointList>` and `<list type="point">` constrain each of their points
  by the constraints written among them.
- A constraint in a list of other values, or in a list whose type isn't
  written, is still left out with `doenet-w0107`.
- Another type can lend owned children by setting the flag and declaring
  the group. Its planner then decides what the children do to its
  items.
