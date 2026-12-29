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

**Owner** (routed 2026-12-28): 1a (a composite decided at run time, read as one value) C7; 1b (a collection as a typed list) C6; 1c (rectangle/triangle → polygon) C12.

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

## 2. A property or name after an index, or a path three deep (3 markers)

**Owner:** C8.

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

- `principles/copies.md#where the reader dragged an entry of a sort copied with state as texts is kept, as a repeat before it grows, through a reload` (#4378) — needs made rows with state: a sorted row has no essential key, so a dragged anchor has nowhere to live (`build/expand/rows.rs` `rows_of`) and saving it touches the saved state; queued with C3
- `principles/lists.md#a property after an index into a list operator's results is the result's, and after the operator its own` (#4176, #4378, #3822)
- `principles/lists.md#hidden content between an entry and its list hides the entry there and in a reference to the list, while a reference to the entry shows it` (#2982: a choice's text over a hidden collect, a list's splice of a gathered collect; #5391: spec, a group of one list in a sort)

**Touches:** `compile/read/refs.rs` (`walk_ref`, `walk_ref_upto`, `point_part`, the
`walk_entry_*` family), and the matching `build/expand/resolve.rs` (`resolve_one`).
**Estimate:** M for a prop after a static entry, plus M for a switch over a
sort's or a shuffle's entries.

## 3. An extend or copy whose path names no one element at compile (11 markers)

**Owner:** C2.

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

**Owner:** C1.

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

**Owner:** C5.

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

**Status (C5, 2026-12-28).** Done:
- #4654: a33c1c38, via the `math_in_math` flag read in `parse_math_text` and `extend_as`.
- #4034, its math and number part: a33c1c38. The text part is open, and the case's `7+1` is on #5169.
- #4698: 80c5ee0f.
- #4717, its two cases: 44e163c0. A sort by a prop of objects of one type, in a list that says no other type.

Parked:
- #4719 (3 cases): refused on purpose until a list's declared item type reaches its objects (`$l[1].width` reads the rectangle's width too).
- #4443: the parser rewrites `<numberList>` to `<list type>` before any core sees it, so the core can't apply list.typed-tags' group exception. Options are on #5169; the planner guard is ready.
- #5093 (L), in three parts:
  1. outline types a child only by its direct parent (`add_elem_inner` → `child_type`), so a `<row>` in a group or a repeat body is the tabular `Row`. A `typing_parent` that walks past a group or repeat, and from an iteration template to its repeat, fixes this.
  2. `matrix.rs` builds a static grid, but `repeat_object_refs` gives per-iteration refs only for `<repeatForSequence>`'s literal count. `for="1 2"` gave no text through `attr_text` or the attr's children, and a live count would need a live-sized matrix.
  3. a group of rows: `item_refs` is None, so the group needs its own accessor.
- #5017 (M+): `<math>$cc</math>` of all-math or all-text cases works; mixed doesn't. Relaxing `reactive_choice_of_ones` to treat math and text as one type doesn't reach it, so the math path that resolves conditionals needs tracing first.
- #4273 (L): a list through a conditional, with writes from a list input over 14 steps.


## 6. `fixed` doesn't flow through derived values (3 markers)

**Owner:** C8.

**Symptom.** Either the drag or the typing does nothing, or there is an unexpected
`cells-request-lands-nowhere`.

- `fixed="false"` on a repeat, a chooser (selectRandomNumbers, selectFromSequence),
  a sequence or a group around them is ignored, so the value takes no change
  (#4848, #4847, #4999/#3803).
- A tag made from an entry of a list, a collect or a sort isn't fixed, or fixed in
  place, as its source is (#3844, 8 markers in lists.md).

**Mechanism.** Whether something is fixed is decided at compile from what is
written: `compile/stages/plan/ctx.rs` `fixed_written` and `target_writes_false`
(~4105), and `compile/stages/plan/lists.rs` `fixed_target`/`fixed_target_in` (~640),
which read `attr_peek(n, "fixed")` along the extend chain.

What is derived from a value or an entry (an iteration's value, a pick, a sorted
entry) has no inherited `fixed` cell for its source to give it. So a derived
value is either always constant (picks, iteration values) or always writable
(entries).

The fix has two parts. First, give derived values their source's (or the
container's) fixed as a value, the way PROPERTIES/INHERITANCE describe. Second,
let a `fixed="false"` written on a repeat or a chooser make its values writable,
with an inverse into the chooser's essential value. The essential value already
exists for a reload.

- `principles/inheritance.md#fixed="false" on what a repeatForSequence repeats doesn't unfix its value` (#5164)
- `principles/interaction.md#a math that adds a repeat's value to another number takes what is typed only where the value is fixed` (#5164)
- `principles/lists.md#an entry of a list or a sort of another list's entries follows its source's fixed, and which entry an index picks` (#3844: `$l[$i]`, an index from a value; `$l[$i].fixed` is `cells-path-too-deep`, cluster 2)

**Deferred: a vector entry kind for sorts and shuffles of vectors** (1 marker,
`principles/copies.md#a copy of an entry of a sort of vectors is a vector with the
entry's tail and head`, #4917). A sort's rows are points, its operands'
displacements (`EntryKind` has no vector), so no row has a tail or head to choose
by `componentOrder`. Until rows can be vectors, `<vector extend="$s[1]"/>` of a
sort of vectors is a `cells-unsupported` error (C8, bb28648e), not a vector from
the origin.

**Touches:** `compile/stages/plan/ctx.rs`, `compile/stages/plan/lists.rs`, the
chooser components (`components/structure/select_*.rs`, `sample_*.rs`,
`repeat_for*.rs`), and `tick/invert` for the new inverses. **Estimate:** M (fixed of
an entry from its source) plus M (a chooser's or a repeat's values unfixed).

## 7. Variant counting stops or overcounts (15 markers)

**Owner:** C10.

**Symptom.** The document has 100 variants where the spec counts 3 or 6, a later
variant repeats an earlier one, or the wrong variant is loaded. Examples:

- a selection of nothing stops the count (#5049, 7 markers)
- a selection of primes isn't counted (#2942)
- numVariants that is empty or not a number gets no diagnostic (#5053, #5055,
  #5065)
- a shuffle of items written as text isn't counted (#5068)
- one error per selection, at the whole tag (#3896)
- over 70% left out is an error (#4636)

**Mechanism.** `compile/variants.rs` `analyze` / `gather` count each variant
component's unique variants from literal attributes. A component it can't count
(a `Stop`, `is_variant_stop`) makes the whole document "draws independently"
(`MAX_UNIQUE`, 100 variants). The spec counts these exactly:

- a selection of nothing is 1;
- a selection of primes is C(primes in range, k);
- an item written as text is one item to a shuffle.

So each gap is a missing case in the per-type count, plus a few of the control
diagnostics (`control_diagnostics`, `limit_diagnostics`).

- `principles/choices.md#each parameter of a selection that reads an input is an error, at that parameter` (#3896)
- `principles/choices.md#a selection finds its one valid combination, though most combinations are left out` (#4636)
- `principles/choices.md#a numVariants that is empty or only spaces is read as not written, with a warning at it, and the other attributes are followed` (#5055)
- `principles/choices.md#a numVariants that is no number is an error at it, and the other attributes are followed` (#5053)
- `principles/choices.md#the orders of a shuffle, of a pretzel's problems, of a matching's items and of a card sort's cards are counted` (#5068)
- `principles/choices.md#several primes are counted in every order, each prime once` (#2942)
- `principles/choices.md#a select with numToSelect 0 adds no variants, whatever its options hold` (#5049)
- `principles/choices.md#a selectFromSequence with numToSelect 0 and an empty range adds no variants` (#5049)
- `principles/choices.md#an extend of a select with numToSelect 0, a reference to it and an extend of a group holding one add no variants` (#5049)
- `principles/choices.md#a selection with numToSelect 0 adds no variants, and has no info, though it has a weight or reads a reference` (#5049)
- `principles/choices.md#a selection from a sequence or of primes with numToSelect 0 adds no variants where withReplacement reads a boolean that cannot change` (#3004, #5049)
- `principles/choices.md#a selectPrimeNumbers with numToSelect 0 adds no variants, whatever its range` (#2942, #5049)
- `principles/choices.md#a selection with a numToSelect below 0 adds no variants` (#3921, #5049)
- `principles/choices.md#a selectRandomNumbers of nothing, or in error, adds no variants` (#5061)
- `principles/choices.md#a selection in error from a coprime that no two of its values can meet adds no variants` (#5060)

**Touches:** `compile/variants.rs` only (the per-type count in `gather`/`product`, and
`control_diagnostics`). **Estimate:** S–M. It is self-contained, so it is a good
first cluster for a new stream.

## 8. Module attributes and lists given to a copyWithState of a module (10 markers)

**Owner:** C9.

**Symptom.** The cases expect a warning when a module attribute written on a
copyWithState reaches a select (because the copy keeps its picks), and the core
gives none (#4941, 5 markers). Other symptoms:

- an attribute reaching an index into a list is taken for a list a reader can
  change, `doenet-e0070` (#4945)
- a list given as what a selection excludes fails with "prop 'args' … expects 1
  cell(s) but the reference supplies 32" (#4944)
- a copy of a select in a repeat is refused inside a copy of what holds the
  repeat (#4950)

**Mechanism.** A copyWithState keeps the picks it copies (COPIES-1.1). The
outline treats a module attribute on it as rewiring the select, not as
something that "does nothing here, with a warning" (w0186 is given for choices
but not for selects). Separately, an attribute's list value is not reshaped to
the exclude list, which is cluster 4's cell-count check again.

- `principles/copies.md#a copy of a copyWithState of a module, or of an extend of one, chooses again by the attribute written on it, while a copyWithState or an extend of either keeps the source's choices, through a reload` (#4941)
- `principles/copies.md#numToSelect and withReplacement are an error on a copyWithState of a select, the source's own number and a reference too, and none on a copy` (#4941)
- `principles/copies.md#a module attribute written on a copyWithState and reaching a choice inside, directly, through a number or as a range, is a warning and takes the written value while the choice stays; a copy chooses again, through a reload` (#4941)
- `principles/copies.md#a module attribute written on a copyWithState and reaching a choice inside through an index is a warning, and the choice stays; a copy chooses again, through a reload` (#4945)
- `principles/copies.md#a list of numbers or maths given to a copyWithState of a module, and reaching what a choice of numbers inside leaves out, is a warning, and the choice stays, through a reload` (#4944)
- `principles/copies.md#a list given to a copyWithState of a module, and reaching what a choice of letters or maths inside leaves out, is a warning, and the choice stays, an entry holding a space too, through a reload` (#4944)
- `principles/copies.md#a module attribute written on a copyWithState and reaching a select in a repeat inside is a warning, and each iteration's choice stays; a copy chooses again, through a reload` (#4941)
- `principles/copies.md#a module attribute written on a copyWithState and reaching a copy of a select in a repeat inside is a warning, and each iteration's choice stays; a copy chooses again, through a reload` (#4950, #4941)
- `principles/copies.md#a list of texts given to a copyWithState of a module, and reaching what a choice in a repeat inside leaves out, is a warning, and each iteration's choice stays, through a reload` (#4944)
- `principles/copies.md#a copyWithState of a module holding a copy of a select whose count the module's attribute gives keeps its picks, with a warning, and a copy of it picks again, through a reload` (#4941)

**Touches:** `compile/stages/outline/copies.rs` and `compile/stages/outline/choice.rs`
(module attributes on a copyWithState, w0186), `compile/stages/plan/remap.rs` (a
clone's references into a module), and the exclude reading in
`components/structure/select_*.rs`. **Estimate:** M.

## 9. A drag or a typed value that should invert through an entry or a derived shape (19 markers)

**Owner:** C1, after cluster 4.

**Symptom.** Nothing moves. Examples:

- the tail or head of a vector that is a list entry over a value never takes a
  change (#4850, #4856, 9 markers)
- a rectangle with a center, a circle through two points, or a non-rigid
  rectangle doesn't move (#4845)
- a shape reading a math written as a fraction or a LaTeX tuple doesn't move
  (#4844)
- a vertex at `x = 1/3 + 0y` has no x (#4846)
- a whole list of points keeps a sum of tuples as written (#4857)

**Mechanism.** `document/request.rs` `inverted` uses `tick/invert` to invert a
request over the formulas that made the value. It inverts only a fixed set of
forms. A vector entry's head and tail come from `displacement` + tail (an
inverse it doesn't plan for an entry). A shape's derived points (a center plus
width and height, through-points) and a value written in a non-normal form
(a fraction, LaTeX) have no inverse, so the request lands nowhere. #4106 is the
diagnostic side: a refused click doesn't name the entry.

- `principles/interaction.md#a list of points set to points of another dimension is an error at load naming the entry the DoenetML decides, and an info when clicked only when a value decides every one` (#4106)
- `principles/interaction.md#arithmetic on tuples, typed or a newValue, is written as the coordinates it gives, or refused when it gives another number of them` (#4857, #2989)
- `principles/interaction.md#arithmetic on tuples written to a list of vectors, to an entry, to its tail or to the whole list, is written as the coordinates it gives` (#4850)
- `principles/interaction.md#an entry of a collect, one of two coordinates and one of three, keeps its point's dimension` (#4850, #4120)
- `principles/interaction.md#a drag of an entry of a list of vectors of two and three components keeps its vector's dimension` (#4856)
- `principles/interaction.md#once a list of vectors written in it is set as a whole, the tail of an entry still takes a change, from an action or an input` (#4850)
- `principles/interaction.md#a list whose points come from elsewhere, set to an entry of another dimension, keeps every one: an error at load, or an info when clicked where an input gives the point's coordinates` (#4106)
- `principles/interaction.md#a vector whose content or displacement is an entry of a list of vectors has the entry's dimension` (#4120, #4850)
- `principles/interaction.md#the tail of an entry of a list of vectors keeps the entry's dimension` (#4850)
- `principles/interaction.md#an entry of a collect of a list of vectors keeps the entry's dimension` (#4120, #4850)
- `principles/interaction.md#a list of vectors of one, two and three coordinates, written in it, keeps each entry's own, shown, referred to, dragged and written` (#4856)
- `principles/interaction.md#a list of vectors of one, two and three coordinates, of vector tags, keeps each entry's own, shown, referred to, dragged and written` (#4856)
- `principles/interaction.md#an entry of a list of points or vectors of one, two and three coordinates, dragged, keeps its own dimension` (#4856)
- `principles/interaction.md#a vertex of a polygon, a polyline, a triangle or a rectangle, or a whole polygon, whose coordinates read one value` (#4845)
- `principles/interaction.md#a circle's center or a point it goes through, and a point's coords or content, whose coordinates read one value` (#4845)
- `principles/interaction.md#a rigid polyline, polygon or triangle whose vertices' writes disagree doesn't move, and the value they read stays as it was written` (#4846)
- `principles/interaction.md#writes that differ by rounding alone, to a math written in LaTeX, agree: the shape moves rigidly, rigid or not` (#4844)
- `principles/interaction.md#a shape reading a tuple written in LaTeX whole and by its x moves rigidly by where its attracted vertex lands, rigid or not` (#4844)
- `principles/interaction.md#a whole rectangle whose corners' writes disagree deforms, and a rigid one doesn't move` (#4845)

**Touches:** `tick/invert`, `document/request.rs` (`inverted`), and
`components/geometry/vector.rs`, `vector_list`, `rectangle` and `circle` (their
inverses). **Estimate:** M (a vector entry's head and tail) plus M (inverses of
derived shapes) plus S (a fraction or LaTeX normalized before inverting).

## 10. Content written in a copy: replace, merge or refuse (15 markers)

**Owner:** C3.

**Symptom.** What is written in the copy is added to the source's content, or
ignored, or makes the whole tag an error, where the spec says it replaces the
value (or follows the source's entries). Examples:

- a copy of a sum, product, mean or max adds to the source (#4948)
- a matrix row or column, or an m, adds (#4966)
- content in a copy of a property is ignored (#4521)
- a copy of a vector property is refused (#4358)
- a mathInput copy with a prefill ignores the math written (#4951)
- considerAsResponses drops the source's response (#4965)
- controlVectors/bezierControls copies are refused (#4967)
- what a tag can't take replaces its value with no warning (#4968, #4969)
- a point in a textInput is refused (#4979)
- an m or a label in a copy of a typed list is a type mix (#4970)
- a copy of a list of points given a value or an interval (#4971, #4972)
- an extend's label is left out (#4974)

**Mechanism.** COPIES-1.x has one rule for children written in a copy: for a
value tag they replace the value; for a list they come after the source's
entries; what the tag can't take is a warning at the copy. The core has no
single place for it. Each component's planner decides on its own, and the
generic path either appends the children (operators, matrix, m) or plans them
as if no copy were there.

- `principles/copies.md#content written in a copy of a property replaces the value it held` (#4521)
- `principles/copies.md#content written in a copy of a sum, a product, a mean or a max replaces the source's` (#4948)
- `principles/copies.md#math written in a copy of a math input is what the copy is bound to, as on an input written on its own, and typing in the copy writes through a formula` (#4951)
- `principles/copies.md#a response written in a copy of a considerAsResponses comes after the source's, through a reload` (#4965)
- `principles/copies.md#entries written in a copy of a matrix's row or column replace the source's, a point too, as the coordinates of one row do` (#4966)
- `principles/copies.md#vectors written in a copy of a controlVectors or a bezierControls replace the source's controls, as on the tag written alone, a math or a reference to a vector too` (#4967)
- `principles/copies.md#a point written beside a math in a copy of a bezierControls, which takes none, is a warning and is ignored` (#4967)
- `principles/copies.md#a point, a circle or a label that a copy of a number, a text or a point doesn't take is a warning and is ignored, the label by reference too, through a reload` (#4968)
- `principles/copies.md#a number, a text, a reference in a tuple, a math or a point written in a copy of a point, a line, a function or an m makes its value, as on the tag written alone` (#4969, #4966)
- `principles/copies.md#a reference to a point written in a copy of a text or a text input reads its coordinates` (#4979)
- `principles/lists.md#an m or an ion in a copy of a list of texts is its text after the source's, written there or by reference, as beside a reference to it in a list` (#4970)
- `principles/lists.md#a function or a label in a copy of a list of booleans is false with a warning, written there or by reference, as beside a reference to it in a list` (#4970)
- `principles/lists.md#an interval in a copy of a list of points is a blank with a warning, written there or by reference, as beside a reference to it in a list` (#4971, #4972)
- `principles/lists.md#an interval in a copy of a list of vectors is a blank with a warning, written there or by reference, as beside a reference to it in a list` (#4971, #4972)
- `principles/lists.md#what a list can't read, written in an extend of it, is an error at the extend, a label or a description too, and its source keeps its entries; a list of texts reads a label` (#4974)

**Touches:** `compile/stages/plan/copies.rs` (`inherit`, the added-children path)
and the operator, matrix, m, mathInput, considerAsResponses and bezierControls
planners. **Estimate:** M for a shared "children written in a copy" rule, then S
per component.

## 11. copyWithState of what changes after load (11 markers)

**Owner:** C8, after cluster 2.

**Symptom.** One of these:

- In a copyWithState of a group, a repeat starts from its source as written, not
  from what the reader did (#4433).
- A copyWithState with children of its own, in a repeat or a case, is refused
  (#5033).
- A copyWithState of a pretzel is refused (#5035).
- A copyWithState of a sampler whose numSamples a conditional gives is refused
  (#3011).
- A copyWithState of an extend of a list starts an entry from what was written
  (#4439).
- A point copied with state from a conditional follows the case shown, with no
  info, where the spec says it holds the case shown when it was made (#4957).

**Mechanism.** A copyWithState's clone is planned by
`compile/stages/plan/remap.rs` (ADR 0056) from its original's plan, and its state
is seeded from the original's essential state. State that lives in what is
made at run time has no essential slot that the clone's seed can name. That
covers a repeat's iterations, a conditional's case, a sampler whose count
comes from a value, and a list entry written as text. So the clone starts
fresh or is refused.

- `principles/copies.md#a point copied with state from what a conditional shows keeps the math it was made from as the case changes, through a reload` (#4957)
- `principles/copies.md#a copyWithState of a group holding a repeatForSequence and extends of its points, made after the extends are dragged, holds them where they were left, and stays there as they are dragged on` (#4433)
- `principles/copies.md#a copyWithState of a group holding a repeat keeps what was typed when it was made, though more is typed in its source, through a reload` (#4433)
- `principles/copies.md#a copyWithState of a pretzel keeps the number drawn in each problem` (#5035)
- `principles/copies.md#a copyWithState of a sampler whose count a conditional written after it gives, in a group or not, shows its draws, which a reload keeps` (#3011)
- `principles/copies.md#a point copied with state from a math that is no tuple is missing, with an info, and stays so when the math becomes one, through a reload` (#4957)
- `principles/references.md#a point from an entry of a list that holds a math input or a math of one stays missing, with an info, while each value typed is no tuple, through a reload` (#4592, #4480, #4957)
- `principles/references.md#a point from a group or a conditional holding a math, and an extend of its paragraph, stay missing, with an info at the point, while each value typed is no tuple, through a reload` (#4957)
- `principles/references.md#a point from a conditional of tuples and a math from it follow the case shown, a drag writes that case, and a copied point keeps the case it was made from, through a reload` (#4957)
- `tags/callAction.md#a copyWithState of a group holding a repeat that addChildren adds to a graph holds the points where they were left when it acted, and stays there as extends of them are dragged on` (#4433)
- `tags/sampleMultivariateRandomNumber.md#a resample and a reload sample nothing again, and keep the error` (#3914, #3074, #3011)

**Touches:** `compile/stages/plan/remap.rs`, the seed path in
`compile/stages/plan/copies.rs`, and the repeat's and conditional's essential
state. **Estimate:** L.

## 12. Groups inside collections (9 markers)

**Owner:** C6, after 1b.

**Symptom.** One of these:

- `<collect componentType="group|section">` is "not a known tag" (`doenet-w0073`;
  #4716, #4346).
- A collect of annotations is refused (#3846).
- A list made from iterations that hold a list is an error (#3853,
  cells-list-of-lists).
- A reference into an iteration of two maths in a math list is refused
  (`cells-bad-math`, #4586).
- An index into a group of several names nothing, where the spec passes it on
  (#4732, w0188).

**Mechanism.** A collect's componentType is checked against the value tags.
`compile/stages/plan/lists.rs` (`ListOfLists`, `CollectOfLists`, ~2245–2320) and
`compile/stages/outline/lists.rs` refuse any list whose item is a composite.
LISTS-2.x and ADR 0041 want a group collected as a component, and a group's
sequence spliced where a list reads it.

- `principles/copies.md#a copy of an annotations holds the source's annotation, then the one written in it, and no more` (#3846)
- `principles/diagnostics.md#an index past the iterations or picks the DoenetML fixes is an error, in a repeat and through groups` (#3853, #4586)
- `principles/interaction.md#a list holding a select whose numToSelect is a reference, or a copy of it, is a collection, written entry by entry, and another count snaps back; a select that picks one by its tag passes any count` (#3893, #4531)
- `principles/lists.md#an index after every form of a group of several is an error, whatever the index: an extend, a copy, picks, an extend of an iteration, a collected group, a group in an iteration, one reached by name, past an iteration's content` (#4716, #4714)
- `principles/lists.md#an index after a group of one passes into its component, which decides what it means, written there, by reference, made by an extend, a copy or a collect, and through groups of references; a scalar, a text, a paragraph and a group of several take none` (#3853)
- `principles/lists.md#in a list of maths, a reference to an iteration of two maths is an error at it` (#4586)
- `principles/names.md#a section's number that decides how many sections come before it is an error, through a collect of what is made after the section` (#4346)
- `principles/references.md#a math from a group holding an entry of a collect of groups, a group of two maths, is an error` (#4716)
- `tags/collect.md#a tag built on componentType is collected` (#3846)

**Touches:** `components/structure/collect.rs` (componentType),
`compile/stages/plan/lists.rs` and `compile/stages/outline/lists.rs`. **Estimate:** M.
Check #4057 (a group of several as one item, parked with the maintainer) first:
part of this waits on it.

## 13. An attribute the core reads at load, written as a reference (11 markers)

**Decided (2026-12-28).** A `type` written as a reference keeps its loud
`doenet-e0090` for 0.8. Spec issue #5170 discusses an amendment, and its one
marker (copies.md "a copyWithState of a sampler whose type a text written after
it gives…") now cites `#5170 (decided 2026-12-28)`. The rest of the cluster
follows the spec and gets implemented.

**Owner:** display settings from a reference (displayDigits, styleNumber: #4307,
#4419, #4418, #5030): C7. C11, after rows 29 and 205: simplify, allowPermutations and
the matchesPattern settings written as references (#3010, #4903), numToSelect
written as a sum (#5085), and withReplacement written as a reference (#3004). The
layout attribute (`hAlign`, cells-banned, #4032) is presentation and is not in
this decision.

**Symptom.** `doenet-e0090`: "The attribute `simplify` (`type`, `allowPermutations`)
can't be written with a reference: it is read when the document loads". There
are also these variants:

- a layout attribute is `cells-banned` (#4032)
- numToSelect written as a sum (#5085)
- withReplacement with a reference (#3004)
- a styleNumber or displayDigits from a reference stays as loaded, or is ignored
  (#4307, #4419, #4418, #5030)

**Mechanism.** Raised in `compile/stages/link/unread.rs` (~323, ~364),
`compile/stages/plan/ctx.rs` (~8611) and `style/mod.rs` (~662). These attributes
pick a plan at compile (which simplifier, which type of list, a layout). The
spec (#3010) wants them to follow the value. The way the core already handles
a value it can't plan around is to plan every case and switch on the value at
run time. That is cheap for a boolean or an enum (simplify, allowPermutations)
and real work for `type`. displayDigits and styleNumber from a reference are
the display side: `compile/stages/plan/display.rs` reads them once.

- `principles/attributes.md#a cell's alignment that is one reference reads it, and follows it` (#4032)
- `principles/copies.md#a copyWithState of a sampler whose type a text written after it gives shows its draws, which a reload keeps` (#3010)
- `principles/copies.md#a copied group's tag made from a property of a point in it takes the copy's own point, with its display settings; an extend's, the source's` (#4419)
- `principles/copies.md#an attribute reading a text input in a group, on a math and on an extend, reads the copy's own in a copy of the group and in a copy of that` (#3010)
- `principles/copies.md#a copy of a math's value keeps the referent of the math's simplify, where its own section has that name too and where it doesn't` (#3010, #4554)
- `principles/copies.md#a point's coordinates as a list, a vertex, and a number collected from a property follow their source's display settings; a copy of that number keeps them` (#4419, #4418)
- `principles/copies.md#an attribute written on a copy of a math and on an extend of it, given by an input, is their own, as each of the three values is doubled by a button` (#3010)
- `principles/copies.md#the displayDigits of a copy of an extend is the source's, or the one the extend writes, also in a copied paragraph` (#5030)
- `principles/diagnostics.md#a number of picks written as a sum is read at load, so a select that can't make its picks is an error there, and one that can makes them` (#5085)
- `principles/inheritance.md#a style 0 from an input falls back to the style around a graphical object, or its default, and a text takes it` (#2983, #4307, #4227)
- `tags/matchesPattern.md#an attribute that says what matches follows a reference` (#4903)

**Touches:** `compile/stages/link/unread.rs`, `compile/stages/plan/ctx.rs`,
`compile/stages/plan/display.rs` and `style/mod.rs`. **Estimate:** M for the
boolean/enum attributes switched at run time, M for display settings from
references, and L for `type`. A maintainer may prefer to accept the load-time
read as a divergence (it is loud, an error at the attribute). That would be a
decision, not a fix.

## 14. Not core work: the case and a rule disagree (41 markers)

**Owner:** the maintainer. The decisions are in #5169, with options and a recommendation for each, parked in #4057. The markers stay until then.

These markers say the cells core does what a rule (or another case) says, and
the case expects something else. The core is not where they get fixed: each
needs a maintainer decision and then a spec edit (a case change or a rule
change), which only the maintainer's spec sessions make. The main groups:

- **An error box follows a tag whose attribute or child is in error**
  (DIAGNOSTICS-1.2/2.7/2.8, LISTS-1.7; #4797, #4795, #4785, #3798, #4669, #4773).
  The cases leave out the box, or put the error at the tag.
- **The warning for an entry name** (PROPERTIES-1.5; #3448, #4786, 7 markers).
  The cases read an entry name and list no warning. Being compile-stage, the
  warning also stays through the steps.
- **The info for a blank a value decides** (VALUES-1.2; #4776, #4600, #4799,
  #4592).
- **Commas between a list's items** (LISTS-1.1/2.1; #3312, #4791).
- Single conflicts: TYPES-2.1 (#5162), LISTS-2.4 (#4796), LISTS-2.11 (#4822),
  LISTS-1.3 (#4823), REPEATS-2.1 (#4787), tags/label.md against diagnostics.md
  (#4779), a list over a repeat of points (#4783), and a collect with no
  componentType (#3872).

- `principles/actions.md#a property, and a property of a property, is a target, and the change passes back to its source` (#3448, #4786)
- `principles/answers.md#an index right after the record is an error made into a tag, on the current record, and for an input with no name` (#4797)
- `principles/answers.md#what is no response of the answer is no field, and a response of one value has no entry` (#4806)
- `principles/answers.md#a list warning for a list written to hold maths, or whose entries aren't known` (#4785)
- `principles/choices.md#the move of a line that makes another case shown is kept` (#3448, #4786)
- `principles/choices.md#in a list, a name of different tags through an iteration or a copy, a name a branch lacks and an input its choices don't type are each one error at the reference` (#5162, #4626)
- `principles/choices.md#on a tag, with no else, a name is a blank while no case is shown` (#4776)
- `principles/choices.md#on a tag, with no else, a name is missing while no case is shown and made again each time one is, in a select in the case too` (#4600, #4017, #4776)
- `principles/choices.md#a name after a tag made from a select is its property; after a group made from it, a name in the options` (#4796)
- `principles/choices.md#an index after a conditional whose cases hold texts is an error, bare and on a tag, through a change and a reload` (#4799)
- `principles/diagnostics.md#a label for an input names it; one placed in a graph doesn't` (#4779)
- `principles/diagnostics.md#a repeat in a branch whose for is an error has only that error` (#4787, #3840)
- `principles/diagnostics.md#a type a repeatForSequence doesn't take is an error at the attribute, and its values are numbers, as with no type` (#3798)
- `principles/inheritance.md#a fixed cell refuses a change written to its math` (#3178)
- `principles/interaction.md#a number times a tuple snaps back; a number times a number runs backward` (#4805)
- `principles/lists.md#a list of what aren't values given to a function is a blank with a warning at the reference, beside another argument, in an evaluate and in brackets, and one object is the same` (#3312)
- `principles/lists.md#a list of points, vectors or m's given to a function gives their values, a point is one argument` (#3312)
- `principles/lists.md#a hidden entry reached through a reference, a sort, a group or a list written in a typed list isn't drawn, and keeps its hide and its place` (#4822)
- `principles/names.md#an index into a scalar entry of a list the DoenetML fixes is an error, and a point it writes is blank and takes no drag` (#4773)
- `principles/names.md#an attribute on a module's definition that names its own attribute is an error` (#4797)
- `principles/names.md#an attribute on a module's definition that names its own attribute is an error, though one is written beside it` (#4797)
- `principles/names.md#a math in a repeat extending the repeat is an error at the extend, once, and the rest is shown` (#4791)
- `principles/properties.md#an input bound to a coordinate of a point read from a spreadsheet's cell changes the cell, through a reload too` (#3448, #4786)
- `principles/properties.md#an input bound to a coordinate of a point read from a spreadsheet's cell holding a math changes the cell` (#3448, #4786)
- `principles/properties.md#a polygon's entry name is still read, with a warning` (#3448, #4786)
- `principles/properties.md#a line segment's entry names are still read, with a warning` (#3448, #4786)
- `principles/references.md#an input under a tag that reads its children is an error at any depth` (#4797)
- `principles/references.md#an input that is the one component of a group, a repeat's iteration, a case or a nested list in a list is an error at the input; a group of several is content` (#3312)
- `principles/references.md#a math made from an iteration, a case or a group holding a list is an error at load, whatever the list holds, one entry, none or a count an input decides, in a case not shown too, through a change and a reload` (#4795)
- `principles/repeats.md#a property after the value, when each item holds several components, is an error at load` (#4791)
- `principles/types.md#math choices a repeat makes give the choice input math values, decided at load` (#4592)
- `principles/values.md#a word beside texts in a boolean is a type mix, and an input bound to it snaps back` (#3540)
- `tags/answer.md#a list of points from a repeat in a repeat` (#4783)
- `tags/answer.md#a list of maths made of the points of a repeat in a repeat` (#4783)
- `tags/answer.md#the settings that apply are properties, and what was written isn't` (#4669, #3886)
- `tags/circle.md#a comma outside brackets in a circle's center is an error, less-than and greater-than signs around it or not` (#4797)
- `tags/image.md#a code that isn't a license code is an error, and the image has no license` (#4669)
- `tags/mathInput.md#the value has a math's properties` (#4823)
- `tags/repeat.md#a written type types every item though the load can't read the for` (#3872, #3826)
- `tags/sort.md#sortByProp naming a property no item can have keeps the written order, with an error at the attribute, in a sort and a sortIndices` (#4797)
- `tags/vector.md#a comma outside brackets is an error` (#4797)

**Route:** to the maintainer as a batch, grouped as above. Each group is one
decision, so the 41 markers take about 6 decisions.

## 15. Diagnostics decided at compile, and the steps that list none (22 markers)

**Owner:** P2 (the marker refs are done). The #4120 case text is in #5169.

Three kinds, none of them a core build gap:

- **Decided, but the marker still cited only an issue (7).** The reason said
  "decided 2026-12-21; ADR 0013", but the `ref` cited only #4315, #4176, #3796
  or #4179. Six now cite `#3949 (decided 2026-12-21; ADR 0013)`. The seventh,
  lists.md "a sequence among a point's coordinates…", keeps #4315, because its
  marker also records a real gap: a point of four coordinates is blank.
- **A compile-stage diagnostic stays through the steps** (ADR 0013; #3949,
  #4173, #4773, #4120, #4017). The steps list none. The case or a decision has to
  move, as in cluster 14.
- **Bridge and runner side (3).**
  - #3770 (2): a click's info stays through the steps after it. That is what
    the maintainer's ruling asks for: diagnostics are of the compile stage only,
    and don't come and go as values change (#3949, decided 2026-12-21; ADR 0013).
    A lifetime that follows the condition is what it rules out. Both markers now
    cite the decision.
  - #4120 (2), with #4189 (1): these cases write only the start of a multi-line
    tag in `marks`, where the README asks for the exact source text, so the exact
    comparison fails although the diagnostic is the one expected. The runner is
    right. The cases need their text corrected (#5169, group G).

- `principles/actions.md#an action whose target is a component named in a case the DoenetML never shows is an error at load, an error box in its place` (#4017, #4120)
- `principles/actions.md#a fixed target is an error at load; a target fixed by a value that can change is an info when clicked` (#4120, #4101)
- `principles/actions.md#a newValue from a value that can change that the target can't hold is an info when clicked, and nothing changes` (#3770)
- `principles/answers.md#an ignored weight is an info while an input decides aggregateScores, and goes when it aggregates` (#3949)
- `principles/copies.md#a copy of a sequence's entry isn't fixed, takes what is typed, and no longer follows the sequence` (#3949)
- `principles/interaction.md#an updateValue of another dimension is an error at load for a point, a vector, a line's point, a vertex or an entry written with it, and an info when clicked for a point whose coordinates a math gives` (#4120, #3480)
- `principles/lists.md#a list among an interval's endpoints, its count from an input, makes it a blank with a warning at the math while it has two items, and leaves a blank endpoint with an info while it has none` (#4176)
- `principles/lists.md#a repeat of points in brackets is a tuple of them, and an empty one a blank` (#3796)
- `principles/lists.md#a repeat over a list input gives each bracket its iterations' maths, none while the input is empty` (#4315)
- `principles/lists.md#a sequence written in the brackets is its items, none while its length is 0, with the info at the sequence, through a reload` (#4315)
- `principles/lists.md#a sequence among a point's coordinates, referenced or written there, is its items as its length changes, none with the infos, through a reload` (#4315)
- `principles/lists.md#a sequence and a collect of a repeat counted by an input give each bracket their items as the count changes, none with an info at each blank, through reloads` (#4315)
- `principles/references.md#an extend of a list takes the attributes written on the list that it doesn't write, through a path decided as the document runs too, and an extend of a point as a list takes the point's; fixed="false" on it can't unfix the list` (#3212, #3949, #4597, #4747)
- `principles/values.md#a point's content whose value has one coordinate is overridden by x, an info while it is, and gives y when it has two` (#4608, #4853, #3949)
- `principles/values.md#a vector's content whose value has one coordinate is overridden by x, an info while it is, and gives y when it has two` (#4608, #4853, #3949)
- `tags/animateFromSequence.md#an animationInterval of 0 or less written in the DoenetML is an error at it, and is read as not written` (#4173)
- `tags/animateFromSequence.md#an animationInterval that a value gives as 0 or less is read as not written, with an info while it is` (#4173)
- `tags/choiceInput.md#an updateValue naming no choice, where a choice's text can change, is an info when clicked, and chooses it once it is there` (#3770)
- `tags/polygon.md#reflectPolygon on a polygon with allowReflection="false" written is an error at load, an error box in its place, rigid or not` (#4120)
- `tags/polyline.md#a polyline flipped, and one with allowReflection="false" that is an error at load` (#4120)
- `tags/searchSorted.md#items from an input that are none for now are an info` (#4179)
- `tags/slider.md#a step of 0 or less is an error, and the slider's step is 1` (#4773)

## 16. A compile-stage info for a condition a value can make true is missing (15 markers, then #3798's 121)

**Owner:** C9.

**Since main's #5194 (merged as 47131fb85, 2026-12-29):** #3798, a sequence's or another
tag's parameter from a value that can be invalid for now, cites 121 markers on 8e1e481e,
most of them former `#3949 (decided)` divergences. They are to-do now: by #3949 the info is
at the attribute at load, and it stays (DIAGNOSTICS-2.2, 2.4, 2.9). Some of this cluster's other
cases now cite #5180 too (the legend's index, #4697, and the index after an iteration, #4642),
so they also belong to cluster 20.

**Symptom.** "no info at …", most often after the load, where the case expects the
info a value-decided condition gets (DIAGNOSTICS-2.2), given at compile and kept
(ADR 0013). Examples:

- a sequence parameter from an input that can be invalid (`to="$n"`, #3798)
- an index past an end that can change (`$pl[3]` for a legend, #4697; `$r[1][2]` after
  an iteration that is one reference, #4642; `$n[$five]` in a boolean, #1499)
- a point or a vector whose content from an input gives one coordinate where its
  attributes give the rest (#4608, #4853)
- a point from `$a.submittedResponses` (#4592, #4480)
- an angle or a math from a text of LaTeX without `isLatex` (#4336, #4515)
- an anchor whose value isn't a point (#3488)

**Mechanism.** The core gives these infos from its compile-time range analysis:
`compile/graph/eval.rs` `check_draw_indexes` (~808) gives `doenet-i0054` for an
index past what a count can be. The point and angle planners
(`components/geometry/point.rs`, `angle.rs`, `compile/stages/plan/entries.rs`) give
`doenet-i0053` for a point that can be missing. Each condition above is a case that
analysis doesn't reach yet:

- a parameter's validity, beyond its range
- an index through an iteration, a legend or a boolean's operand
- a point's arity from attributes plus content
- a reference into an answer's responses
- a text read as LaTeX
- an anchor's type

So this is not one fix but one place to extend, check by check, each S.

- `principles/lists.md#a repeat of points in brackets over a sequence whose length and step come from inputs, and a repeatForSequence of them, are a blank while either is blank` (#3798)
- `principles/lists.md#a legend's label for an entry the list grows to is drawn once the entry is there, with an info while it isn't` (#4697)
- `principles/names.md#an index after an iteration that is one reference to a sequence selects its term, bare and through an extend, as terms are added and all taken away` (#4642)
- `principles/references.md#an angle from a text of LaTeX without isLatex is missing, as a math from it is, with an info, and with isLatex is its measure` (#4336, #4515)
- `principles/references.md#a point from the submitted responses of an answer with one response is missing, with an info, before a submission, and one from its current responses is that response` (#4592, #4480)
- `principles/repeats.md#a repeat over a sequence whose end is an input that starts empty has no iterations, beside one over a sequence of two` (#3798)
- `principles/values.md#a point's content from an input, of one coordinate, is overridden by x, an info while it is; of two, it gives y` (#4608, #4853)
- `principles/values.md#a vector's content from an input, of one coordinate, is overridden by x, an info while it is; of two, it gives y` (#4608, #4853)
- `principles/values.md#content of a point or a vector its attributes give every coordinate of is a warning naming them, whatever its form; content that gives another is used` (#4853)
- `tags/boolean.md#a blank entry from an index past the end counts, so a list holding one doesn't equal the list without it` (#1499)
- `tags/math.md#an anchor whose value isn't a point is an info, and the last point is kept` (#3488, #3293, #4253, #4414)
- `tags/sequence.md#a parameter from an input shows nothing while it is invalid, with an info` (#3798)

Three more cases expect the info only after a step, where the value makes the
condition true, and none at load:

- `tags/functionIterates.md#a formula, variables and an initial value from math inputs, blank with an info until all three have one size` (#4404, #4299)
- `tags/repeatForSequence.md#a letters from that stops being letters shows nothing, and the iterations come back, of one component or of several` (#3798)
- `tags/sequence.md#a length no whole letters step can honor is an error at length, or an info when read from a value` (#3862)

By the maintainer's ruling (#3949, decided 2026-12-21; ADR 0013), diagnostics are of
the compile stage and don't come and go as values change. These three cases may
then be decided against: the info at load and kept. That is the orchestrator's
call.

**Touches:** `compile/graph/eval.rs` (the range checks),
`components/geometry/point.rs`, `angle.rs`, `compile/stages/plan/entries.rs`,
`components/values/sequence.rs` (its parameters), and the
anchor planning. **Estimate:** S per check, M in all.


## 17. Geometry leftovers (C12)

To-do markers on the graph and geometry pages, and on principle cases about
shapes, that no cluster above covers (taken on 1b9c8f73, 2026-12-29). C12 owns
them, silent wrong values first. C11's parabola #4959 and point #4240 are
left out.

Silent wrong values:

- tags/curve.md, both #4778 cases: the unwritten range added a tenth of
  the graph's width, and a written range was drawn past the function's
  domain. Fixed in 3f191002.
- interaction.md "a point with a coordinate that isn't a number isn't moved
  by a drag" (#4775): the drag moves it and loses the coordinate.
- inheritance.md "an action on the styleNumber a circle takes from its
  graph changes the circle alone…" (#4819): the write goes to the graph.
- lists.md "one drag of a sorted point past its neighbor keeps moving the
  point it started on" (#4314): JS's behavior, where the neighbor moves. Blocked: a
  move carries no drag start or end, so the core can't tell one drag from
  several (asked of the maintainer).
- diagnostics.md "an array among a shape's points…" (#3327, #4868): read
  as a point with no warning. Fixed in e3ef1b4d.
- inheritance.md "a copy of a property, and the entries of a property, have
  no label" (#2984).

Loud, but not as the case says:

- tags/regionBetweenCurveXAxis.md and tags/regionBetweenCurves.md, "a
  reference to the region in another graph is a region there" (#4960): an
  error box.
- tags/graph.md "fixAxes=\"false\" on a fixed graph is ignored, with a
  warning" (#4080): the steps leave out the warning.
- diagnostics.md "an attribute that can't be honored is reported beside a
  reference in error…" (#3072).
- diagnostics.md "a constraint inside an unknown tag in a point…" (#3295,
  #5077).
- names.md "a point held to a line, or drawn to a polygon, that goes
  through the point…" (#5137): the error is at the constraint.
- references.md "content written in an extend of a list's entry or of a
  polygon's vertex…" (#3959): the error quotes the reference without its
  index.

Probably a case for the spec owners, not core work: tags/vector.md "an entry
of a list of vectors written as an array is blank, with a warning at the
list" (#3445). The marker says REFERENCES-2.2 makes it an info.

## 19. Copies and references leftovers (C2)

To-do markers on `principles/copies.md` and `principles/references.md` that no
cluster above covers (taken on 154bffabdf, 2026-12-29). C2 owns them, silent
wrong values first. Left out: "no info at load where a reader could cause it"
(#3798, #5180, #3494: cluster 16), #3840 (cluster 14), #4554 (cluster 13) and
#3694 (cluster 4).

Silent wrong values:

- copies.md "chains of extends and copies of a group keep the source's
  referents in a repeat, a conditional and a select in it" (#4953): a
  reference in them reads the nearest component where the extend or copy is
  written.
- references.md "a reference to the root's own part sees the extend's"
  (#3163): the extend's `$s.title` is the source's.
- copies.md, four #5031 cases (`variable` and `derivVariable` written on a
  copy or an extend of a function or a derivative): the source's variables
  are kept where the copy writes the other spelling.
- copies.md "a sequence copied from what names nothing, a value of a
  sequence, is an error at the reference" (#4900): the sequence of the
  default values is made.
- references.md "a point extending the vertex an input picks, with a label
  of its own naming the index, follows it…" (#4902): a label made from a
  missing point's is that point's label. Parked: `$P.label` names P's
  `<label>` child itself (REFERENCES-1.7), so gating P's `label` property
  doesn't reach its readers; the child's own content has to be blanked
  while P is missing.
- references.md "in a value tag's content, a line, a function, a label or
  an m a tag can't read is a blank with a warning…" (#4513): a function in
  a number is NaN with no warning, and a label in a math is read as math.
- copies.md "a copyWithState of an extend of a repeat as a list pastes the
  repeat, not linked to the repeat's values…" (#3015): the copy aliased
  the repeat's entries, so a write to it reached the repeat. Now refused
  loudly (`cells-unsupported`), as is a list's copyWithState of the repeat
  itself, which showed nothing; the real fix is the copy pasting its own
  repeat (COPIES-1.9).

No error where the case has one:

- copies.md "a choice added to a copyWithState of a shuffled choice input
  is an error…" (#4943).
- references.md, three #4987 cases (with #4985): only the first problem of
  an extend of a repeat, a sampler, a select or a conditional is reported,
  and the sampler takes the attributes.

Loud, but not as the case says:

- copies.md "a copy of a substitute written with another type…" (#4754):
  refused (e0065).
- copies.md "in a copy of a group, a repeat over an input in the group goes
  over the copy's own…" (#3825): refused.
- copies.md, two #3244 cases: `initialValue` is an unsupported attribute.
- copies.md "a copy of a select in error that writes a number of picks it
  can make picks…" (#5079): the copy is refused too.
- references.md "a wrapper of several under a tag that shows its items is
  content, inputs and all" (#3163): a `<shuffle>` of a `<group>` is refused.
- references.md "a child added to the extend of a graph each case has its
  own of…" (#4898): refused.
- references.md "`type` on an extend of a list with a type…" (#4988): e0065
  at the tag, not an error at the attribute.
- references.md "a case, an else or an option extended in a section…"
  (#4990): an else is no tag, and an option's name is unknown.
- references.md "a label shown by a conditionalContent is a text…" (#4513):
  a reference to the conditional is an error in each boolean.
- references.md "a repeat made from a reference that can name different
  written repeats…" (#4730): the error is at the reference, not the repeat.
- references.md "a line in a text's content is its equation as text…"
  (#5187): the line is a blank with a warning.

## 20. No info at load where a reader could leave something unusable (#5180, 121 markers)

**Owner:** C6 leads; C7 takes the function arguments.

**From main's #5194** (merged as 47131fb85), counted on 8e1e481e. By #3949 there is an info
at load wherever a value a reader can set could leave something missing or ignored,
whatever the value is at load, and it stays (DIAGNOSTICS-2.9). The core does this for an
index from an input, a graph's bounds and grid and a style definition's values, through the
range analysis of cluster 16 (`compile/graph/eval.rs`). It gives none for:

- an index into what a case shows, or into a list, a repeat or a collect whose length
  changes with a case or an input (`$cc[2]`, `$c[3]`, `$mi[2]` of a `<mathInput list>`);
- a function or an `<evaluate>` whose number of arguments follows a value (C7);
- a `<collect>` whose source may not be there;
- a list in brackets, or among an interval's endpoints, that may be empty or have another
  count;
- a tag made from an input whose value may not convert (`<point extend="$mi"/>`);
- a setting from an input that may not be usable: `maxNumber`, a function's `domain`,
  `numIterates`, a side by side's `width`, `startOpen`, `weight`, and a binding to a graph
  with `fixAxes="$b"`.

Settings with an issue of their own keep it: `labelPosition` (#4210), a sequence's
parameters (#3798, cluster 16), a slider's (#4270, #4261), `positionFromAnchor` (#4238), an
award's `credit` (#3734). The cases are spread over 41 pages, one or two each.

**Estimate:** S per check, as in cluster 16; L in all.

## 21. An action a value could make refuse has no info at load (#5179, 15 markers)

**Owner:** P2, with step D.

**From main's #5194** (merged as 47131fb85). By #3949 every diagnostic is there at the first
load and stays, and a refused click adds none (DIAGNOSTICS-2.9, ACTIONS-1.2 to 1.5,
INTERACTION-1.6). Where a value that can change could make an `<updateValue>` or a
`<callAction>` do nothing, the info is at it at load. The core gives none at load, and a
refused click adds one (`doenet-w0223`). The kinds: a `newValue` the target may not hold, a
target fixed by a value, a target that may not be shown, a count of entries or a
`maxNumber` a value decides, the coordinates an input gives, a choice whose text can change,
and a `<callAction>` whose target may lack the action or refuse it (`allowReflection="$b"`).
The cases are in principles/actions.md, diagnostics.md, interaction.md, inheritance.md and
tags/choiceInput.md and polygon.md. Related: #4101 (what the info quotes), #3770.

## 22. A misplaced tag's warning is at the tag that holds it (#5232, 39 markers)

**Owner:** C5.

**Decided on #3250** (first group). A tag placed where no parent uses it is marked at that tag,
one warning for each (DIAGNOSTICS-2.1). A misplaced reference is marked itself. Loose text has
no tag, so its warning stays at the tag it is in. The core marked the holder in four places,
each now moved to the misplaced tag:

- an owned type standing free (`plan_owned`, `doenet-w0107`);
- children only their owner uses, left out at outline (`warn_misplaced`, `doenet-w0107`);
- lint's strays: an `<answer>` in math, a non-block in a `<sideBySide>`, a block in a `<p>`
  or a list (`cells-answer-in-math`, `cells-side-by-side-not-a-block`, `doenet-w0107`);
- a `<cascadeMessage>` that isn't drawn (`cells-misplaced-cascade-message`), and the cells of
  a `<column>` in a `<tabular>` (`doenet-w0266`).

The cases are in principles/diagnostics.md, copies.md, answers.md, and 17 tag pages.

**Status: done** (cells side, all 39 markers cleared). Further sites: lint's tags in a
`<p>` that draw only in a graph (and a `<pre>`, which had no warning), what a graph, a
legend, a polygon or a polyline doesn't draw, a slider in a graph or a paragraph, a style
definition or palette, a description or short description, blocks in a label, what a
tabular, a row or a spreadsheet doesn't use, a table in a paragraph, points in a number,
a `<when>` in a `<p>`, and what follows an answer's run. An award's `<p>` stays at the award,
as its case asks. The JavaScript core's markers stay.

## 23. An attribute value that can't be used is an error at the attribute (#5234, 63 markers)

**Owner:** C7.

**Decided on #3250** (item 9 of the first group, and the third, fourth and last groups). An
attribute value the attribute can't use is an error at the attribute: the tag is made as if
the attribute weren't written, and an error box follows the tag (DIAGNOSTICS-2.1, 2.8). Two
exceptions: a `credit` that isn't a number gives no credit, and a case whose `condition` is in
error isn't shown. The core gives a warning, a diagnostic at the tag, or none. Kinds: an
answer's `type`, `credit`, `hide` and `condition`, `preselectChoice`, `maxNumber`,
`feedbackCodes`, a line's `equation`, a polygon's `vertices` and a circle's `center`, a
`width` or `height`, an evaluate's `input` count, a vector's `head`, a repeat's `for`, an
indexOf's `target`, `for` and `forAnswer`, a premise's `matches`, a block's `indent`,
`boundaryValues`, a parabola's `through` and `vertex`, a matrixInput's `prefill`, and a chart's
`barWidth`. Reuse C3's bare text/list attribute error (`doenet-e0072`, 75ac3085) and C11's
load-time attribute infos. The cases are in principles/values.md, lists.md, answers.md,
repeats.md, diagnostics.md and 16 tag pages. Pushed by family.

**Estimate:** L.

## 25. Matrix input resizing, errors as boxes, and whitespace (#5249, #2825, #21, 18 markers)

**Owner:** C3.

Three groups in the answers and inputs lane, done in this order:

1. **#5249 (5, tags/matrixInput.md).** Resizing a `<matrixInput>`: one bound to a vector or
   a matrix, by a tuple as an `<updateValue>`'s `newValue`, by a matrix of another size typed
   into a math input bound to it, and with its size controls (a row added holds
   `defaultEntry`; the info that its size controls aren't drawn).
2. **#2825 (6: principles/answers.md, inheritance.md, tags/mathInput.md, textInput.md).**
   Every error shows as a box (DIAGNOSTICS-1.2): an attribute in error (an answer's `type`
   that disagrees with its input, `styleNumber="0"`, a `minWidth` or size that can't be read).
   It touches `document/error_boxes.rs`, where C2 is landing #4943; tell C2 first.
3. **#21 (6, principles/values.md).** Whitespace: a text's runs of spaces are one space, one
   kept at an end that has any, and an attribute taking one word ignores the spaces at its ends.

**Estimate:** M.

## 26. Split: graph bounds and global extrema to C12; C11 keeps #5250

Two groups were moved off this cluster to C12 (2026-12-29) while C11 works on
the position infos. C11 keeps #5250.

- #4079 (graph.md, 3 cells markers): reversed bounds are an info, equal ones
  an error with a box in place of the graph. Fixed in d1172fac.
- #5269 (function.md 4, piecewiseFunction.md 1): global extrema where the
  domain has no end or a pole are infinite, not numbers from a sample, and
  `globalMinimumLocation`/`Value` (and the other three) are numbers, a blank
  where there is none. Fixed in the commit that adds this note.

## 27. A parabola or region given too much, or written outside a graph; displayDigits and displayDecimals neither a number (#5247, #3494)

**Owner:** C5.

**#5247, decided on #3250** (fourth group).

- A parabola given more than three points, or a vertex and more than one, uses the first ones,
  with a warning at `through`.
- Outside a graph, a parabola shows its equation, as a line does.
- A region in a paragraph has a warning at the region; at the top level it is silent.
- A third function of a `<regionBetweenCurves>` is ignored, with a warning at it.
- `boundaryValues=""` is read as not written (0, 1), with a warning at it.
- A point with a coordinate that isn't a number, constrained to a region, keeps its coordinates.

The cases are on tags/parabola.md, regionBetweenCurves.md and regionBetweenCurveXAxis.md. The
wrong-count `boundaryValues` errors in the last one are #5234's.

**#3494, decided December 17:** where neither `displayDigits` nor `displayDecimals` is a
number, the math uses the default rounding, as if neither were written, with a warning at each
attribute written as a non-number (DIAGNOSTICS-2.8, DIAGNOSTICS-2.4). The cells core
already did this; its 18 markers wanted the info at load where either setting reads an input
(DIAGNOSTICS-2.9).

**Status:** done (cells side). #5247 has 5 markers cleared and 1 narrowed to #5234. #3494 has
17 cleared; its one combined marker in lists.md stays for its other issues.

## 28. Functions and geometry: points at one x, the domain info, a square dragged by a corner (#5193, #5334, #5285)

**Owner:** C5.

- #5193: a function given two points at one x is a blank everywhere, with no extrema; its
  derivative is a blank too. Written so for good, there is a warning at the attribute that holds
  both, or at the `<function>` when they are in two attributes. There is an info, by
  DIAGNOSTICS-2.9's table, where a reader can bring them together: a slider that can reach, a
  number a button writes, a point held to a grid, or points at one x at load that a drag can part.
- #5334: no cells work. The core gives the info. The cases need it added, which is a spec
  edit.
- #5285, decided on #3250 (item 10): for a square whose sizes read one value, the width's write
  wins and the opposite corner stays (`PairBy::Square`).

**Status:** #5193 and #5285 done: 5 and 6 markers cleared. #5334's 5 markers wait for the
cases to add the info.

## 29. Geometry: missing points, held coordinates, degenerate shapes, cycle marks (C12)

**Owner:** C12 (taken 2026-12-29), in this order:

1. #4592: a missing point shows as `(＿, ＿)`, where the case expects `＿`. The
   cases other streams hold stay theirs: types.md's choices (cluster 14, the
   maintainer), references.md's list entry (cluster 11) and submitted responses
   (cluster 16). C12 takes names.md "names in the iteration an input picks…"
   (#4592, #3798) and the shown value under them all.
2. #4886 (interaction.md, 3): a segment, polygon, line, polyline, circle or
   triangle with one coordinate held by a fixed number isn't moved by a drag of
   the whole; it should move in the free coordinate.
3. #4168 (circle.md 2, line.md 2): no info at load for a line through one point
   twice or a circle through three points in a line, where a reader can cause it.
4. #5130 (names.md, 5): a cycle's error is at the tag, not at the reference.

## 30. A spreadsheet's cells by address and its grid properties (#3367, 3 markers)

**Owner:** C1 (claimed 2026-12-29). Done (899ef488f): a whole row or column by an index follows it, and isn't there past the end; the third is a divergence.

- ~~`tags/spreadsheet.md#what a reader types is read through the cell as its text, its math and its number`~~: a divergence naming #5567 (a number of a blank is ＿ by VALUES; the spacing of `1 + ＿`).
- ~~`tags/spreadsheet.md#a cell copied by an index from an input follows the input, and is missing while the index is past the end`~~: an extend of a cell by an index, and of a whole row or column by an index, is refused.
- ~~`tags/spreadsheet.md#a cell extended from a place of a grid that empties is missing while the place isn't there, and back when it is`~~: a spreadsheet has none of its grid's properties.

## 31. An index past a collected entry (`$c[1][2]`, 1 marker)

**Owner:** C8 (claimed 2026-12-29). Done: an index after an item of a collect whose source says what it gathers reads into that item where it is written. The copy of a collected group is parked (maintainer ranking, #4019).

- `principles/lists.md#an index after a group of one passes into its component, which decides what it means, written there, by reference, made by an extend, a copy or a collect, and through groups of references; a scalar, a text, a paragraph and a group of several take none` (#3853, step 4): `$c[1][2]` of a collect of groups is `cells-not-indexable`. It is refused for every collect, a collect of points too (`$c[1][2]`), so the index after a gathered item must read into it. The copy of a collected group (`$c[1]`, references.md, #4716) is close by.

## Not clustered yet

About 200 markers are left, almost all with one marker per cause. The ones
that share a little:

- #4315 (points of four coordinates, 7)
- #3694 (a repeat among a choice input's choices, 4)
- #5031 (`variable` spelled one way on a copy or an extend, 4)
- #4900 (an extend of what names nothing still made, 3)
- #4583/#4653 (the retired typed-list tags named `<list>` in messages, 5)
- #4987 (only the first problem of several is reported, 3)

- #5184 (a derivative's `derivVariables` read whole, 1): parked. It needs per-tag
  props: Function and Derivative share one `component!`, which has no
  `extends`. Don't add `$f.derivVariables`; JS lacks it.
