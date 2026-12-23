# A style number is a prop every type has, and its style is read from the table

Status: accepted 2026-12-22. Approved by the user as a plan (#2983).
Decisions 1, 3 and 4 are in place (`compile/stages/plan/style.rs`,
`Document::style_number`); decision 2 (the style's text props) and the
diagnostics of decision 5 are still to do. Amends
ADR 0084 (its "Not done": a `styleNumber` given by a reference, and the
style descriptions). Builds on ADR 0087, ADR 0122 and ADR 0123.

## Context

INHERITANCE-1.5 and INHERITANCE-1.11 say what style a component is in.
For a reference, the order is: what is written on the reference, then
what is written on its source, then the container the reference sits in.
With nothing written, the default is the tag's: style 1 for what draws in
a style's colors (graphical objects, a `<function>`, charts, buttons),
and style 0, the page's text, for everything else. A 0 around a graphical
object stops at it. A label takes its object's style.

These rules also say what `$P.styleNumber`, `$t.textColor`,
`$P.backgroundColor` and `$P.textStyleDescription` read. About 33
principle cases, in INHERITANCE, COPIES, LISTS and PROPERTIES, read one of
them.

ADR 0084 settled the style tables from the source and reads a
component's style at view time (`Document::style_number`,
`Document::selected_style`). Nothing in the cell graph holds either, so a
reference to one is `cells-unknown-prop`.

## Decision

1. **`styleNumber` is a trailing prop of every type**, planned as `fixed`,
   `fixLocation` (ADR 0087) and `disabled` (ADR 0122) are, in
   INHERITANCE-1.5's order. The source is the first of these:
   - what the element writes, a literal or a reference;
   - for a copy, what its referent writes (its own attribute, not what it
     inherits);
   - the nearest container that writes one, where a 0 stops at a type that
     draws in a style's colors;
   - the type's default, 1 or 0 by its declaration (`draws_in_style`).

   A label's default is its object's `styleNumber`. A list's
   `styleNumber` fills in what an entry's source doesn't set (not yet:
   a reference to an entry reads its source's). A 0 that a reference
   gives on a type that draws in a style's colors gives way, as the
   document runs, to the rest of the walk (`ZeroTo`). A copy's clones
   are planned where the copy puts them, not where their originals sit.
2. **A style's text props are computed from the table.** `textColor`,
   `textColorDarkMode`, `backgroundColor`, `backgroundColorDarkMode`,
   `textStyleDescription` and the other descriptions are text props of
   every type. Each is one op over the component's `styleNumber` cell and
   the table of its scope (ADR 0084, decision 1). The table is compile
   data, so the op holds a reference to it, not a cell per key.
3. **Unread, they cost nothing.** A `styleNumber` planned as a constant (a
   literal, or the default) is a value of its own, so an unread one is
   elided (ADR 0123). The text props are computed, so the template graph
   drops them where nothing reads them. Only a `styleNumber` bound to a
   reference keeps a slot when unread, as a flow does (ADR 0123,
   decision 3).
4. **The view reads the cells.** `Document::style_number` reads the
   component's `styleNumber` cell where it has one, and the walk of ADR
   0084 otherwise. `selected_style` is unchanged.
5. **Diagnostics are the compile's.** A `styleNumber="0"` written on a type
   that draws in a style's colors is an error, and so is a
   `<styleDefinition styleNumber="0">`. A 0 that reaches such a type
   through a reference is decided by the compile where it can be. Infos
   that would follow a value as the document runs are not made: only the
   compile emits diagnostics.

## Consequences

- `$P.styleNumber`, `$t.textColor` and the other style props read as the
  principles say, through references, copies, lists and labels.
- The perf gate's exact counts and the wasm session should not move where
  nothing reads a style prop. Any that do are recorded in the same change.
- A `styleNumber` written as a reference now changes the style as the
  document runs, both in the view and through a reference.
