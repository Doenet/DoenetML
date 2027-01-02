# A style number is a prop every type has, and its style is read from the table

Status: accepted 2026-12-22. Approved by the user as a plan (#2983).
Decisions 1 to 4 are in place (`compile/stages/plan/style.rs`,
`Document::style_number`, `style/describe.rs`). Of decision 5, a 0 written
on a graphical object is an error (`doenet-e0108`, the lint), and a 0 a
reference gives that the DoenetML decides (a constant, or a given value
the check finds nothing writes) is a warning at the attribute
(`Planning::warn_style_zero`, `compile::style_zero_warnings`); a
`<styleDefinition styleNumber="0">` error is still to do (#4198).
Decision 2's words are English only (see "Decision 2, as built"). Amends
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
reference to one is `doenet-e0106`.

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
   `styleNumber` fills in what an entry's source doesn't set, for a row,
   for a reference to an entry or an extend of one, and for what a collect
   gathers, before the collect's own (#5782, #5783). A 0 that a reference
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

## Decision 2, as built

- The props are derived (ADR 0127) and read up the tree
  (`Up::Style`): `textColor`, `backgroundColor` and
  `textStyleDescription` of every type; `styleDescription` and
  `styleDescriptionWithNoun` of the types the current core describes;
  `borderStyleDescription` and `fillStyleDescription` of the closed
  shapes. Unread, they cost nothing (decision 3).
- Where a reference to one is built, the build makes the words of every
  style the table of the component's scope can give (style 0, the
  table's styles, the default), with the style attributes the component
  or its referents write over them (`StyleTexts`). One `StyleText`
  instruction picks among them by the `styleNumber` cell, and, for a
  closed shape, its `filled` and a regular polygon's `numSides`, so a
  `styleNumber` that changes changes them. The table is not a cell per
  key: the words live in the program (`Program::style_texts`), as a
  tape does.
- A reader's styles (`set_style_overrides`) make the words again and the
  instructions run again. A `StyleText` is never folded into a constant.
- The words are composed as the current core composes them in English
  (`@doenet/utils`' `styleDescriptions`), in the light theme. The host
  gives no words for them yet, so a document in another language shows
  English: the bridge would render the catalog's templates for them as
  it does a section's name (`cells_core::words`).
- `<text>`'s `anchor` (CORE-REQUESTS row 67) is no style prop: not here.

## Decision 1, writes (added 2026-12-25)

A `styleNumber` a reference names (`$c.styleNumber`, which may be the
target of an `<updateValue>` or bound to an input) is a value a write
changes. Only a document with such a reference plans it so
(`style::named_styles`); in any other each number is still a constant.

- A literal is a given value of the element that writes it, in a hidden
  port saved by the attribute's name. What takes its style from that
  element (what is inside it, an extend of it) reads that element's
  `styleNumber`, so a write to either changes both, as in the current core.
- A named element that nothing gives a style starts at its type's default
  and takes a write. If it is a container, what is inside it reads it.
- A copy (`copy="$c"`) has a value of its own (INHERITANCE-1.7).
- Writing 0 to what draws in a style's colors does nothing, as style 0
  draws no graphics; the current core shows style 1.

## Consequences

- `$P.styleNumber`, `$t.textColor` and the other style props read as the
  principles say, through references, copies, lists and labels.
- The perf gate's exact counts and the wasm session should not move where
  nothing reads a style prop. Any that do are recorded in the same change.
- A `styleNumber` written as a reference now changes the style as the
  document runs, both in the view and through a reference.
