# Cells markers by root cause

The to-do `cells` markers on the spec cases, grouped by the mechanism in the core
that probably fails, not by the issue each one cites. It is meant for routing:
one fix in the core can clear a whole cluster. Many of the issues have only one
marker, so a stream that fixes them one at a time keeps going back to the
same code.

**How it was made (on 9be1a9d721, 2026-12-28).** Read-only; nothing changed in
the core or the spec.

- `scripts/cells-markers.mjs` counts 474 to-do markers (a `ref` citing only
  issues), out of 660 cells markers.
- Each marked case was loaded once on the cells core (`pkg-test` wasm, through
  `DoenetDocument.load`, variant 1, seed 1), and its diagnostics were recorded.
  Those were grouped by code and message.
- That was checked against each marker's `reason` and recorded `fails`. A full
  principles run on this tip has no drifts, so the recorded `fails` are the
  current failures.
- For each cluster, the code that raises the diagnostic was read.

**Read with care.**

- A case can fail for more than one reason. A cluster's fix clears a marker only
  when every reason that case has is fixed, and a few cases sit in two clusters
  (each is listed once, under the first).
- The estimates are rough: S is about a day, M a few days, L a week or more.
- A probe that loads only once sees what goes wrong at load, not in the steps
  after it. The interaction clusters (later) were read from the recorded `fails`.

Clusters 1–5 cover the three files with the most markers: lists.md, copies.md
and references.md, which together hold 203 of the 474. More clusters follow.

## 1. An extend across types that `extend_as` marks NotBuilt (30 markers)

**Symptom.** `doenet-e0065`: "cannot extend a <X> (extend=…) as a <Y>: … this core
cannot make one of it yet". The spec (REFERENCES-2.2) allows the conversion, but
the core has no build for the pair.

**Mechanism.** `components/types.rs` `extend_as` returns `ExtendAs::NotBuilt` for a
`Fit::StandsIn` pair (line ~1000). `compile/stages/outline/copies.rs` `plan_extend`
then refuses it (the `NotBuilt` arm, ~2637). It also refuses, in the `ExtendAs::Copy`
arm at ~2570, a value copied from a conditional or a group that stands for no one
component, because "planned from their records, it would be a blank". The
build's `build/expand/mod.rs` `extend_referent` (~3300) makes the same check.

The pairs seen fall into three groups, which can be built separately:

- **A composite whose content is decided at run time, read as one value.** This
  covers conditionalContent → math/point/text, select or pick → math,
  group → text/mathList, and the document → math. It needs a value that switches
  with the case shown, which `copy_iface_cases` already does for a copy of a
  component. That is about 14 markers (#4896, #5015, #5017, #4457, #5018, #3894,
  #4747), size **L**.
- **A collection read as a typed list.** This covers collect, repeat, sequence,
  sort, shuffle or select → mathList/numberList, and math → mathList (#4975,
  #4747), size **M**.
- **A shape that stands in as another.** This covers rectangle/triangle → polygon
  (#5109, 3 markers), with the vertex binding back for the drag, size **M**.

The four "a group made from …" cases (the last four keys) refuse X → group the
same way. Their markers also cite #4795: a group in error in a case not shown is
drawn as a box. That part is a disagreement between the case and
DIAGNOSTICS-1.2 (see the spec-conflict cluster, later), not a build gap.

- `principles/attributes.md#a change to the fixLocation of a polygon made from a rectangle goes to the rectangle` (#5109)
- `principles/copies.md#a copy of a list, of a copy or an extend of it, or of a group as a list, takes the attributes written on its source, a reference in them followed, and a later change to the source's attribute doesn't reach it` (#2982, #4597, #4747, #4749, #4766)
- `principles/copies.md#a repeat, a select, a collect, a sort, a sequence, a chooser or a sampler made from what isn't the same written tag is an error at load, in a case not shown too, the same after a reload; one made from its own kind is not` (#4795, #3250)
- `principles/copies.md#a sequence made from an iteration picked by an input that holds an index past the end is a blank, with an info` (#3811, #3794)
- `principles/names.md#a math extending a conditional whose case names a second one, whose case names the math, is a cycle, an error at each reference on it; the rest is shown, and a text from a third one, of the second or a math, is its own error` (#5013)
- `principles/names.md#a math extending a conditional whose case names a second one, whose case names the math, with nothing else made from either, is a cycle, an error at each reference on it` (#5013)
- `principles/references.md#a list from a conditional with no else is empty while no case is shown, and holds the case's math while it is, through a reload` (#4457)
- `principles/references.md#a list from a group of a math and a text, or from an iteration of them, is one item and no error` (#4747, #4586)
- `principles/references.md#a list from a group of several is one item, the group` (#4057)
- `principles/references.md#a list from a select whose numToSelect is a reference is its picks` (#5018)
- `principles/references.md#a list made by extend from a sequence, a sort, a shuffle, a collect, a repeat or a property of several values adds the entries written in it, and a sequence's entry typed through it snaps back` (#4975)
- `principles/references.md#a math from a conditional whose case names an extend, or an entry of a list, in an extend of a module is what the name gives` (#4896)
- `principles/references.md#a math from a pick holding a conditional follows the case shown, through a reload` (#5015)
- `principles/references.md#a math from a pick holding a select that picks one is the pick within` (#5015)
- `principles/references.md#a math from a select whose options each name the next select is the innermost pick` (#5015)
- `principles/references.md#a math made from an iteration, a group, a case or an option holding a list is an error at load, whatever the case shown, through a reload; an index into it is an entry, and a list made from iterations holding a list is their entries` (#3853)
- `principles/references.md#a point from a conditional of references, or from a group of it, stays missing, with an info at the point, while each value typed is no tuple, through a reload` (#4896)
- `principles/references.md#a point from a conditional whose case holds a math's value follows the tuples written to the math, through a reload` (#4896)
- `principles/references.md#a point or a vector from a conditional of references, from a group of it, or from a group holding a point made from it, follows the math the case names, and a drag writes that math, through a reload` (#4896)
- `principles/references.md#a polygon made from a rectangle, a triangle or a regular polygon has its vertices, and a whole drag moves its source` (#5109)
- `principles/references.md#a single tag from a group of two named through a select, or from a group holding a reference to it, is an error` (#3894)
- `principles/references.md#a text from a conditional whose cases hold bare text is the text of the case shown` (#5015)
- `principles/references.md#a text from a group holding bare text is that text` (#5015)
- `principles/references.md#a vertex of a polygon made from a triangle drags the triangle's vertex` (#5109)
- `principles/types.md#a slider's value and items are texts with type text and numbers without, and an animation's letters are texts` (#2997)
- `tags/functionIterates.md#a point whose content or source is an iterate` (#4287)
- `principles/references.md#a group made from a chooser that makes its values and picks one, or from one pick of one that picks several, is an error at load, in a case not shown too, the same after a reload; a group holding one is not` (#4795)
- `principles/references.md#a group made from a collection, by extend, copy or copyWithState, is an error at load, through a name, an index and a case not shown, the same after a reload` (#4795)
- `principles/references.md#a group made from a module or a substitute is an error at load, by extend, copy or copyWithState, the same after a reload; a group holding one, and a group made from a repeat's value that is a group, are not` (#4732)
- `principles/references.md#a group made from one component that isn't a composite is an error at load, by extend, copy or copyWithState, through a name, with children inside, and in a case not shown, the same after a reload` (#4795)

**Touches:** `components/types.rs` (`extend_as`, `Fit`),
`compile/stages/outline/copies.rs` (`plan_extend`, `copy_iface_cases`),
`build/expand/mod.rs` (`extend_referent`), and `compile/stages/plan/copies.rs`
(`plan_extend_prop`). **Estimate:** L for all of it. Split along the three groups
above to route it in parts.

## 2. A property or name after an index, or a path three deep (15 markers)

**Symptom.** `cells-path-too-deep`: "reference path '…' is too deep; only $name and
$name.prop are supported". Examples are `$c[2].displayDigits`, `$s[1].fixed`,
`$m3[1].hide`, `$pg.vertices[3].coords.x`, `$t.p1.n1` (through an extend of an
iteration), `$P[1][1]`, and `<group extend="$m.value"/>`. Some reasons say the
same thing in other words: "a property after an index … is refused", "is too
deep".

**Mechanism.** `compile/read/refs.rs` `walk_ref` (~2815) plans a reference with
`walk_ref_upto`. On `PathTooDeep` or `UnknownProp`, it falls back to an allowlist
of special cases: `walk_value_text` (value/text/latex/number), `walk_entry_coordinate`,
`walk_entry_hide` (hide/hidden) and `walk_entry_words`. Every other property after
an index (fixed, anchor, draggable, displayDigits, a shape's width, a vertex's
coords) has no planner. `point_part` (~2361) refuses any second index. The
property an entry has depends on its source's type, which is known at compile
when the list's source is static. So a general "entry's own prop" step
(index, then the prop of the component at that entry) would replace the
allowlist. Where the entry's component can change at run time (a sort or a
shuffle), the prop is a switch over the candidates, which is what #2982(b) asks
for.

A name after an index, or after an iteration's name (`$t.p1.n1`), is the same
step one level down. So is the case where the target is the source of an
`<group extend>` / `<sort extend>` (`plan_extend` gets the same error from
`ref_target`).

- `principles/actions.md#a name after a repeat, and a property after that name, name nothing as targets; an index reaches one iteration's input` (#3854)
- `principles/copies.md#where the reader dragged an entry of a sort copied with state as texts is kept, as a repeat before it grows, through a reload` (#4378)
- `principles/diagnostics.md#a tag made from an index into a line's points that names nothing, or from a name after one, is a blank and an error, and a list made from a point's property after the line's points is an error` (#3075)
- `principles/diagnostics.md#an index into a line's points that names nothing, alone or with a name after it, and a point's property after the line's points or a list made from them, are errors, before and after the line is dragged` (#3075)
- `principles/lists.md#a property after an index into a list operator's results is the result's, and after the operator its own` (#4176, #4378, #3822)
- `principles/lists.md#a sorted or shuffled point has its source's fixed` (#4430, #2982)
- `principles/lists.md#an entry has its source's anchor, draggable and fixed, and a fixed list's fixed fills in its entries'` (#3508, #4378)
- `principles/lists.md#hidden content between an entry and its list hides the entry there and in a reference to the list, while a reference to the entry shows it` (#2982, #4178, #4278, #4502)
- `principles/lists.md#in a shuffle, a hidden repeat around an item hides it, while a reference to the item shows it` (#4178, #4502)
- `principles/names.md#an input bound to an index that names nothing in a value is an error at the reference, and an entry in it changes nothing` (#4797)
- `principles/properties.md#a chain is read in an attribute, in a math, and on a tag whose own properties follow` (#4417, #2987)
- `principles/references.md#a group made from a property, a coordinate, a vertex, or an entry of a list, a sequence, a collect, a sort or a shuffle is an error at load, in a case not shown too, the same after a reload` (#4795, #4444, #4731)
- `principles/references.md#a repeat, a select, a collect, a sort or a conditional made from a property, or from an entry of one or of a list, is an error that names both` (#4992)
- `principles/references.md#an extend of the iteration an input picks shows its paragraphs, their extends and an extend of a section in it, whose names follow the input` (#3811)
- `principles/references.md#names inside an extend of the iteration an input picks, in a paragraph, a section and an extend, follow the input` (#3811)

**Touches:** `compile/read/refs.rs` (`walk_ref`, `walk_ref_upto`, `point_part`, the
`walk_entry_*` family), and the matching `build/expand/resolve.rs` (`resolve_one`).
**Estimate:** M for a prop after a static entry, plus M for a switch over a
sort's or a shuffle's entries.

## 3. An extend or copy whose path names no one element at compile (11 markers)

**Symptom.** One of these:

- `cells-uncopyable-type`: "cannot copy a <p> from where its path cannot name one
  element" (`<p extend="$r[$n]">`, `<group extend="$r[$n]">`, `$sh[1]`, `$pl[1]`).
- `cells-unsupported`: "attributes or children on an extend of '$r', which names no
  element; a bare extend of it works".
- The reasons of #3811/#3794: "an iteration picked by a value is refused", "an
  extend of a paragraph through an index is refused".

**Mechanism.** A container (p, group, graph, div) extended through an index read
at run time, a shuffle's entry or an entry of a list of points has no single
element to clone. `compile/stages/outline/copies.rs`
`expand_container_copy_inner` (~380–395) accepts only a path that ends at
`Step::Elem`. `compile/stages/plan/copies.rs` `made_from_a_value` (~1993) refuses
attributes or children on such an extend.

The core already builds a container copy that switches between cases for a
conditional (`copy_iface_cases`). An index read at run time into a repeat, or a
pick, is the same shape: one case per iteration, plus the "missing" case, which
is a blank. It can come back (REFERENCES-1.1), keeping the extend's own
children. Children added on an extend of what an extend made (#4897), and a
copyWithState with children in a repeat (#5033), hit the same refusal.

- `principles/copies.md#a copyWithState of a div keeps the child written in a copyWithState in each iteration of a repeat inside it, and what is after that, through a reload` (#5033)
- `principles/copies.md#a copyWithState of a div keeps the child written in a copyWithState in the case a conditional inside it shows, and what is after each, through a reload` (#5033)
- `principles/copies.md#a sequence made from an iteration picked by a written number past the end is a blank, with a warning` (#3811, #3794)
- `principles/copies.md#a text copied by an index that names nothing when it is made stays missing, with an info, once the index names an iteration, through a reload` (#3794, #3811)
- `principles/copies.md#coordinates written in a copy of a list's entry replace the entry's, and the list keeps its own` (#3844)
- `principles/references.md#a group made from a group, an iteration, a name in one, a pick, a one-pick select, a conditional or an item of a shuffle is no error` (#4176, #4732)
- `principles/references.md#a missing container is a blank, and comes back with its own children` (#3163)
- `principles/references.md#an extend in error stays the same error as its source's content, or the entry its index picks, changes, and through a reload` (#3794, #3811)
- `principles/references.md#an extend of a paragraph by an index a button writes, with a child of its own, follows the index and keeps the child, through a reload` (#3811)
- `principles/references.md#an extend of a paragraph with a child of its own is a blank, without the child, while no index or one past the end is typed, through a reload` (#3811)
- `principles/references.md#children added at each level of extends of groups in groups read each other and what is beside them, and move together` (#4897)

**Touches:** `compile/stages/outline/copies.rs` (`expand_container_copy_inner`,
`copy_iface_cases`) and `compile/stages/plan/copies.rs` (`made_from_a_value`).
**Estimate:** L.

## 4. A value of several cells given where a fixed number of cells is taken (24 markers)

**Symptom.** One of these:

- `cells-arity-mismatch`: "prop 'coords' of <point> expects 2 cell(s) but the
  reference supplies 1". This happens for `<point x="3">$m</point>`, `<vector z="7">$Q</vector>`,
  `<point extend="$P.x"/>`, and a list of points given a number.
- The same message for 'operand' of <floor>/<setSmallToZero> given a list.
- `cells-unsupported` "a copy of '$P.coords', a prop that is not one value, as a
  <math>". This happens for a point copied as a math, a list prop (`$n.numbers`,
  `$poly.vertices`) copied as a list, `$s[1]` of a sort of vectors copied as a
  vector, and `$V.displacement` with content.

**Mechanism.** The planner and the build give each prop a fixed number of cells
and check a reference against it:

- `build/expand/resolve.rs` `resolve_one` / `arity_error` (~1198–1232)
- `build/expand/math.rs` `one_ref`
- `compile/graph/mod.rs` `arg_node` / `one_cell`
- `compile/stages/plan/copies.rs` `plan_extend_prop` → `copies_no_value` (~158, ~919)

The spec reshapes instead, in four ways:

- A math's tuple value is a point's coordinates, and a point's coordinates are a
  math's tuple (REFERENCES-2.2).
- A coordinate written as an attribute merges with the content (`x="3"` beside
  `$m`).
- One number given for a point is a point missing, with an info (#3444/#4480).
- An operator on one value maps over a list (#1954).

None of these four reshapes is in the arity check, so each refuses. Separately,
a multi-cell prop copied as a component of that kind (a list prop as a list, a
displacement as a vector) needs `copies_no_value`'s callers to copy it entry by
entry.

- `principles/copies.md#a copy of a list with no type written has the type written on its source, and reads the entries written in it with that type` (#4964)
- `principles/copies.md#a copy of an entry of a sort of vectors is a vector with the entry's tail and head` (#4917)
- `principles/copies.md#a copyWithState of an extend of a list, or of a property, made after the reader changed it starts from its values, through a reload` (#4439, #2989, #4467)
- `principles/copies.md#a math copied from a point, and a point from a math whose value is a tuple, holds its coordinates` (#5001, #4957)
- `principles/copies.md#a point and a math copied from a choice input whose choices a repeat makes keep the choice they were made with, through a reload` (#3694)
- `principles/copies.md#content written on a copy of a property that is a point or a vector replaces its value` (#4358)
- `principles/diagnostics.md#a copy of a point doesn't report again what the point's content gives` (#4855, #3444, #2989)
- `principles/diagnostics.md#a copy of a vector doesn't report again what the vector's content gives` (#4855, #3444, #2989)
- `principles/inheritance.md#a copy of a point as a math or a vector has the fixLocation written on its source, false too, and with none that of the paragraph, group or graph it sits in` (#5001)
- `principles/inheritance.md#a copy of a point as a math or a vector has the fixed written on its source, false too, and with none that of the paragraph, group or graph it sits in` (#5001)
- `principles/inheritance.md#what a selectFromSequence or a select picks, and a sequence's entries, take a drag with fixed="false"` (#4849, #3892, #3799)
- `principles/interaction.md#a drag writes a point's source only the coordinates it gives, and keeps the others as the point's own, through a reload` (#2989)
- `principles/interaction.md#a rigid polygon one of whose vertices reads how many vertices it has doesn't move` (#4852)
- `principles/interaction.md#a vector whose content is a point drags, writing the point only its own coordinates` (#2989)
- `principles/interaction.md#a vector with a z of its own whose content is a math writes the math only its own coordinates when dragged` (#2989)
- `principles/lists.md#a point made from an entry of a list or sort of another list's entries, of a list or sort of that, or of its extend or copy, is fixed, and fixed in place, as the first entry's source is` (#3844, #4717)
- `principles/lists.md#a value, an angle or a group in a copy of a list of points is an entry after the source's, written there or by reference, as beside a reference to it in a list` (#4971, #4541)
- `principles/lists.md#a value, an angle or a group in a copy of a list of vectors is an entry after the source's, written there or by reference, as beside a reference to it in a list` (#4971, #4541)
- `principles/lists.md#an index reads an entry of an operator's list` (#1954)
- `principles/lists.md#an operator on one value applies to each entry of a list` (#1954)
- `principles/references.md#a point from a coordinate, which is one number, is missing, with an info` (#3444, #4480)
- `principles/references.md#a point from the categories of a tally of numbers, or of one with none, is an error at load, through a reload` (#4735)
- `principles/types.md#the categories a tally finds have its items' type, also when it has no items` (#3444)
- `tags/setSmallToZero.md#given a list, each entry` (#4934)

**Touches:** `build/expand/resolve.rs`, `build/expand/math.rs`, `compile/graph/mod.rs`
(`arg_node`, `one_cell`), `compile/stages/plan/copies.rs` (`plan_extend_prop`,
`copies_no_value`), and `compile/stages/seal/types.rs` (the arity seal).
**Estimate:** M for tuple ↔ coordinates plus merging attribute coordinates, S for
mapping an operator over a list, and M for copying a multi-cell prop as a
component.

## 5. A bare reference in content to something with no default prop (13 markers)

**Symptom.** `cells-no-default-prop`: "'l' has no default prop, so a bare reference
to it cannot supply a value". This happens for:

- `<sort sortByProp="width">$l</sort>` over a list of rectangles or polygons (#4717,
  #4719)
- a sort over an empty list of content (#4698)
- `<shuffle><repeat>…` whose iterations hold two
- `<matrix><repeat><row>` (#5093)
- `<list>$cc</list>` of a conditional (#4273)
- `<math>$mixed</math>` of a conditional (#5017)
- `<math>$a</math>` of an atom (#4654)
- a tabular cell read as a value (#4034)
- a typed list of a group (#4443)

**Mechanism.** In `build/expand/resolve.rs` `targets_of` (~431) and
`compile/graph/walk.rs` `targets_of` (~1422), a reference in content whose
target has no default prop is refused. The spec instead takes the target's
components:

- its items, for a list of shapes in a sort, a repeat's rows in a matrix, or a
  group's components in a typed list;
- the case shown, for a conditional;
- what it stands in as, for an atom's symbol or a cell's text.

The sort part is narrower: `sort` reads a value prop of each item, so a list of
shapes needs per-item `sortByProp` reads (width), not a list value.

- `principles/interaction.md#a list holding a conditional passes a list input's entry to the list its case shows, whose own rule decides, and keeps an empty count while it shows none; a one-pick select's pick likewise; through a reload` (#4273)
- `principles/lists.md#a rectangle beside a polygon with no type is a list of polygons, so an entry's width read in a repeat, by index or by a sort is an error at load` (#4719, #4717)
- `principles/lists.md#a rectangle beside a triangle with no type is a list of polygons, so an entry's numVertices is read, and its width read in a repeat, by index or by a sort is an error at load` (#4719, #4717)
- `principles/lists.md#a shuffle moves groups, a repeat's iterations of two and references to groups whole, and another variant draws another order` (#3163)
- `principles/lists.md#an empty list of content in a sort holds nothing to compare, and beside a math in a repeat's for is an error, typed or taking the type of the list it is in` (#4698)
- `principles/lists.md#an entry of a list of polygons has only a polygon's properties, so its numVertices is read in a repeat, and a rectangle's width read in a repeat, by index or by a sort is an error at load` (#4719, #4717)
- `principles/lists.md#an entry of a list of rectangles has a rectangle's properties, so its width is read in a repeat, by index and by a sort` (#4717)
- `principles/lists.md#two rectangles with no type are a list of rectangles, so an entry's width is read in a repeat, by index and by a sort` (#4717)
- `principles/placement.md#a repeat of rows in a matrix makes its rows, each read with the row's splitSymbols` (#5093)
- `principles/references.md#a math written around a conditional of a math or a text reads the one shown` (#5017)
- `principles/references.md#an atom or an ion in a math, or a math made from one, is its symbol, an entry of a list of atoms too` (#4654)
- `tags/list.md#a typed list tag reads a group's components as its items, and a piece beside an interval as an interval` (#4443)
- `tags/tabular.md#a cell where a value is read is read as its text, math or number` (#4034)

**Touches:** `build/expand/resolve.rs` and `compile/graph/walk.rs` (`targets_of`), the
sort component (`components/…/sort.rs`, its item reads), and `plan_extend` for the
conditional case shown (shared with cluster 1). **Estimate:** M (sort over shapes)
plus M (a bare reference to a composite gives its components), and S each for an
atom's symbol and a cell's text.

