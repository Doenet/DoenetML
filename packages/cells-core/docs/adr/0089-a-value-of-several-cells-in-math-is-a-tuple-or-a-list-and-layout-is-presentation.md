# A value of several cells in math is a tuple or a list, and layout is presentation

Status: proposed 2026-11-26. The user's decisions of sweep 4 on a
reference inside math that names several cells, on a call over numbers
in a `<math>`, and on the layout attributes. Follows ADR 0005 (a
`<math>` lowers when its leaves are numeric), ADR 0043 (an operator is
numeric or symbolic by its operands' types), ADR 0041 (every list is a
sequence), ADR 0083 (math text is read as the current core reads it) and
ADR 0021 (an attribute nothing reads is refused).

Amended 2026-12-18: a list outside brackets in a `<math>` is a type mismatch
(LISTS-1.7); see the amendment below.

## Context

A reference inside math text (`$P` in `<math>$P + x</math>`) is a leaf
of the expression: one cell, a number or the handle of an expression.
One that named several cells was refused at load, "a reference inside
math must name one cell": a point (`<math>$P</math>`, `<boolean>$P =
(1,2)</boolean>`), a vector, a list (`$numberList`, `$mathList`,
`$pointList`), a sequence, a `<math>` that is a tuple. The current core
reads each as one value of the expression: a point adapts to its
coordinates, a tuple (`(1, 2)`); a list to the list of its entries
(`1, 2.5, 3`), shown in parentheses where it is an operand (`(x, y +
1) + 1`); a list of one entry to that entry (`2 $one` is `2 * 7`); an
empty list to the blank (`＿ + 1`). Ten parity tests met the refusal.

ADR 0083 kept a `<math>` calling one of the engine's functions as
written (`<math>sin($n)</math>` showed `sin(1)`), and named extending
ADR 0043's rule for `$n + 1` to calls as the user's call.

A side-by-side's `widths` was the one layout attribute a renderer read;
`width`, `margins`, `valign`, a tabular's, a row's and a cell's alignment
and borders, `colSpan` and `<col>` were refused as attributes nothing
reads (ADR 0021), so `sidebyside.test.ts` and `tabular.test.ts` passed
none of their 38 tests.

## Decision

1. **A reference inside symbolic math that names several cells is one
   value of the expression: a tuple of a point's or a vector's
   coordinates, a list of a list's entries.** How its cells sit is the
   reference's *leaf shape* (`LeafShape`), which the type pass settles
   from what the reference names (`Types::shaped_leaf`), so its arity is
   settled after the type pass, where every referent's type and list
   length is: a point's or a vector's coordinates (`PropSel::Parts`) or
   an entry of a list that is several cells (`$pl[2]`) are a tuple, of a
   tuple-valued type's entries only (its constant count, not its spare
   cells); a list's entries (`PropAt::List`, `PropAt::Sequence`) a list
   of entries, each a tuple when the list's entries are several cells (a
   point list's). A list whose length only a build knows (a copy of a
   list) has its shape all the same, and the build settles its count.
   The checks record each shaped leaf in `Plans::leaf_shapes`; where the
   build binds the leaves (`Builder::bind_leaves`) and where the
   template graph does (`Stamp::bind_leaves`, with the shape and count
   per leaf in `TemplateOp::shaped`, which the signature reads), the
   leaf is the tuple or the list of the cells (`LeafShape::tree`). A
   list of one entry is that entry, and a reference that names nothing
   or a list of none is the missing value, the blank.
2. **Such a leaf makes the math symbolic**, as a value with entries
   written in the text does (ADR 0041, decision 8): the type pass types
   the math's `expr` math, its value evaluates it (NaN for a tuple or a
   list, as for any value with entries), and no request writes through
   it (ADR 0008). A list whose length only a build knows makes it
   symbolic even when the build finds one entry.
3. **Numeric math still refuses it.** Text that only lowers (a
   `<number>`'s, a point's coordinate, a numeric attribute: `Flow::Math`)
   has no tuple: `<number>$P + 1</number>` and `<point>($P, 1)</point>`
   are refused as before. A text list inside math stays refused ("a text
   value inside math"): the current core parses each text as math, which
   is reading text as math in a tick.
4. **A call over numbers is a number** (the user's decision): ADR 0043's
   rule that `<math>$n + 1</math>` over numbers is a number extends to a
   call of a function numeric lowering knows (ADR 0083's `Func`):
   `<math>sin($n)</math>` lowers, as `<number>sin($n)</number>` does,
   where ADR 0083 kept the call as written (`sin(1)`). A constant call
   (`sin(1)`, `sqrt(2)`) stays as written, as constant text that is no
   number as written does, and a call over a symbol is symbolic. ADR
   0043's Migration records it.
5. **Layout attributes are presentation** (the user's decision): a
   `<sideBySide>`'s and an `<sbsGroup>`'s `width`, `widths`, `margins`,
   `valign` and `valigns`; a `<tabular>`'s `width`, `height`, `halign`,
   `valign` and four borders; a `<row>`'s `header`, `halign`, `valign`,
   `startBorder` and `bottomBorder`; a `<cell>`'s `halign`, `bottomBorder`,
   `endBorder` and `colSpan`; and a new `<col>`'s `width`, `halign`,
   `topBorder` and `endBorder` (a tabular's column, which draws nothing
   itself) are each type's `presentation`, no state: the bridge resolves
   them from the attributes as written and hands the renderer what the
   current core's state variables would be (`cells/layout.ts`: a panel's
   width, margins, gap and alignment, with an sbsGroup's for what a
   side-by-side gives none of; a cell's alignment and borders from the
   cell, its row, its column and the tabular, in PreTeXt's order), and
   the parity adapter reads the same. So an attribute never silently does
   nothing (ADR 0021):
   - A reference in one of them would do nothing, as the renderer reads
     only what is written: it is refused on its element (`cells-banned`,
     in the unread check). No reference names
     them either: `$sbs.width1` or `$c.halign` names no prop
     (`doenet-e0106`, the missing value), so an input bound to one
     writes nothing.
   - A size in absolute units (`100px`, or a number with no unit) is read
     as relative, with the current core's warnings (`doenet-w0018` for
     the widths, `doenet-w0019` for the margins), which lint gives
     (`layout::absolute_sizes`).

   *Amended (#4032, ATTRIBUTES-1.2):* every layout attribute of a
   `<tabular>`, a `<row>`, a `<column>`, a `<cell>` and an `<sbsGroup>` may
   hold a reference. The text it reads is a private text prop of the element
   (`hAlignRead`, `colSpanRead`; `table_layout::read_prop`), not made where
   the setting is written as a literal, which the view, the public
   properties and what is around the element read by the rules a literal is
   read by, each falling back while it is no value the setting takes. A
   `colSpan` or a `colNum` so written moves the cells after it, and which
   `<column>` a cell takes its settings from is worked out as the document
   runs (`SymKind::TableSetting`). An `<sbsGroup>`'s layout is laid out as
   its side-by-sides' is (`SymKind::PanelLayout`). A `<sideBySide>`'s layout
   and a `<row>`'s `header` follow a reference too.

   Still refused with a reference in it (`cells-banned`,
   `layout::places_in_a_sheet`): a `rowNum` or a `colNum` inside a
   `<spreadsheet>`, whose grid is laid out at the compile (ADR 0134).
   The sizes, `colSpan`, `rowNum` and `colNum`, and an `<sbsGroup>`'s
   layout are still read as written, and a reference in one is refused.

## Considered options

- **Spelling the cells into the math's text when compiled** (`$P` as
  `(cellN<a>, cellN<b>)`). Rejected: the cells a reference names are
  known only once the type pass has followed it, and a copy's only when
  built; the text is parsed before both.
- **A symbolic instruction that makes the tuple or the list from its
  cells**, read as one math leaf. Rejected: an instruction more per
  reference, where the template already instantiates its leaves; the
  shape is a fact of the compile, not of the tick.
- **Comparing two points in a condition (`$P = $Q`)**. Not done: a
  condition decides at planning, before the type pass, that two lone
  references compare as numbers, and its numeric operands are numeric
  math. It stays refused; a side written with entries (`$P = (1,2)`)
  compares in the engine, and now reads the point as a tuple.
- **Layout attributes as state**, one prop per panel or cell, so a
  reference and a bound input work (`$(sbs.width1)`), as in the current
  core. Rejected by the user: what they say is the renderer's, and a
  side-by-side's widths are resolved together (scaled to fit, the gap
  between panels), which would be one more aggregate for no value a
  computation reads. The tests that bind inputs to them stay gaps.

## Consequences

- `<math>$P</math>` shows `(1, 2)` and follows the point; `$nl + 1`
  shows `(1, 2.5, 3) + 1`; `<boolean>$P = (1,2)</boolean>` compares the
  coordinates.
- A math over a point or a list costs an `Instantiate` and an
  `Evaluate`, where it was refused.
- `tests/principles.rs` (DIAGNOSTICS-2.1) now compares a point in a condition
  where it checked the refusal; `tests/template_graph.rs` loads a
  collected point inside symbolic math.

- `sidebyside.test.ts` and `tabular.test.ts` bind inputs to the layout
  state in most of their tests, and a reference in a layout attribute is
  refused: those stay gaps.

## Migration

Done 2026-11-26. Decisions 1 to 3 tested by `math.spec.rs`,
`number.spec.rs`, `tests/math_multi_cell.rs` and `tests/principles.rs`,
decision 4 by `tests/math_functions.rs`,
decision 5 by `components/containers/layout.rs`'s tests and the bridge's
(`bridge.test.ts`).

2026-12-01 (sweep 5, inputs): one reference alone to a value of several
cells, read as the tuple of them with nothing applied (`<mathInput
bindValueTo="$P">`, an `<updateValue>` whose target is a point), is
built as the tuple of its cells, `SymKind::Tuple` (ADR 0064 §1), not a
template, so a request for a tuple writes each coordinate; the template
graph makes the same. A math input or an `<updateValue>` bound to a
point reads it so (it was an arity mismatch). Still refused by the
refusal analysis (`program/refuse.rs`): a point whose two coordinates
come from one vector operator's shared inputs (a ray's `through`),
where the tuple counts each shared source twice
(`tests/bound_math_input.rs`).

2026-12-03 (sweep 6, the user's decision): **a presentation setting
written as a text is a prop**, not presentation the bridge resolves
alone, because the current core reads it from a reference too
(`labelPosition="$pos"`) and changes it each tick. A point's, a line's,
a segment's, a ray's, a vector's, a curve's, a function's and an
input's `labelPosition`, and a graph's `xLabelPosition`,
`yLabelPosition`, `yLabelAlignment` and `grid` are text props declared
`choice(name, choices)` (`PropDef::choices`), planned as the display
settings are (`PropFrom::Display`, `plan/display.rs`), whatever the
type's planner:

- Read as the current core reads an attribute with valid values: the
  text trimmed and lower-cased; a synonym mapped (`left=start`,
  `right=end` for an input, the physical sides it takes as the logical
  ones, which the shared deprecation pass warns of; `true=medium`, `false=none` and the bare attribute for a grid);
  a value it does not take is its default (the first choice). A literal
  is mapped when compiled, a value it does not take warned
  (`cells-invalid-attribute-value`, the current core's message).
- A reference to a text is mapped each tick by a new instruction,
  `SymKind::TextChoice { n }` (inputs: the text, the default, and `n`
  pairs of a written text and the value it gives), whose output is a
  text cell; a reference to a boolean is the text `true` or `false`
  (`Choose` over two given texts) mapped the same way; a reference to
  anything else is refused (`cells-unsupported`).
- Without the attribute it is its default, a given text: an author's
  value, which the writable census counts. A copy of a prop
  (`$p.vertex2`), a point a point list makes and an extend of itself
  hold none: its default (the missing value for a made point).
- The bridge sends a point's and an input's `labelPosition` from the
  prop (`pointLabelPosition`, `inputPresentation`); the parity adapter
  reads every one from its prop.

Left: a legend's
`position` (a `<legend>` has no props yet); `labelPosition="$ci"` over a
choice input (a `$choiceInput` reads its selected index, a number, where
the current core reads its selected value, a text: refused); and a
cycle of two or more text-valued extends (`<text name="P"
extend="$Q"/><text name="Q" extend="$P"/>`), which trips the seal's
type assertion, as it did before this change. Tested by
`tests/settings.rs`.

## Amendment: a list outside brackets is a type mismatch, 2026-12-18

Decision 1 read a list anywhere in a `<math>` as the list of its
entries, and a list of one as that entry (`2 $one` was `2 * 7`). LISTS-1.7
of the principles decides otherwise: a `<math>` holds one value, so a list
in its own text outside brackets is a type mismatch, whatever its count.
It is the blank in its place, with a warning at the reference
(`doenet-w0203`, "a list, not one value"), as a boolean read as a number
is (VALUES-1.4). In brackets it is still the list of its entries, as
decision 1 says (LISTS-2.9): `($l)`, `($one)`, `$$f($l)`. Following the
principle makes the core simpler, with no exception for a count of one.

- Only a `<math>`'s own text, which is one value, is checked
  (`MathText::read`). A function's input and an attribute read as math
  keep decision 1: `$$f($l)` takes the list's items as its arguments
  (LISTS-1.7).
- A reference names a list when it names a value list, a list over a
  value or an untyped `<list>`, with no prop and no index
  (`SourceReader::names_a_list`). An entry (`$pl[2]`) and a prop
  (`$P.xs`) are not lists here.
- Whether a reference sits in brackets is read from the tokens, only when
  it names a list (`placeholder_bracketed`), so other math is not slowed.

Tested by the component specs "a list outside brackets is a type mismatch,
whatever its count" and "a list in brackets is a list of its entries", and
by the LISTS-1.7 principle case.

## Amendment: a list in brackets is its items written there, 2026-12-21

The amendment above kept decision 1 in brackets: `($l)` was the list of
its entries, `1, 2`, and `($l, 7)` a type mismatch. LISTS-2.9 of the
principles reads brackets around a list as its items written there:
`($l)` is the tuple `(1, 2)`, `[$l]` an array, `{$l}` a set, `⟨$l⟩` a
vector, and `($l, 7)`, `{$l, 7}` and `⟨$l, 7⟩` append to the items. As the
text written out reads, a tuple, an array or a vector of one item is the
item, and of none the blank; a set is a set of any count.

- Where a reference sits among brackets is read from the tokens of the
  math it is written in (`placeholder_bracket`) into
  `Arenas::list_brackets`, for every reference directly inside a pair:
  alone between them, or one entry among others. The type pass gives a
  list leaf there its place (`LeafShape::List { bracket }`, `Bracketed`).
- Alone between parentheses, square brackets or angle brackets, which the
  engine's parse drops around one value, the leaf is the value they make
  of the items (`Bracketed::around`). Among other entries, and alone in
  braces, which the parse keeps as a set, the leaf stays a list whatever
  its count, and the build splices its items into the shape around it
  (`splice_lists`, in `Builder::bind_leaves`).
- A `<math>` written as a tuple holds its entries in cells of its own
  (ADR 0064 §1), whose count is fixed at the compile. One with a list
  among its entries is read as one expression instead (`parse_math`).
- Not yet: a list whose count only a build knows reached through a
  reference with no default prop (a `<sequence>` of a computed length),
  and the info `doenet-i0064` at an empty list in brackets.

Tested by the component spec "a list in brackets is its items written
there" and by the LISTS-2.9 principle cases.

## Amendment: a vector's coordinates in angle brackets

A `<vector>` with `displayWithAngleBrackets` is `⟨1, 2⟩` wherever math
reads it (#3428), and the setting may follow an input. Unless a plan has it
off for good, a reference to its displacement is one value made in the tick
(`LeafShape::Live`, `Bracketed::Angled`): `SymKind::LiveList` over the
count, the coordinates and, last, the flag. It is written back entry by
entry as the tuple is, never to the flag. A vector whose setting nothing
writes or names holds it as a constant and is read as before.
