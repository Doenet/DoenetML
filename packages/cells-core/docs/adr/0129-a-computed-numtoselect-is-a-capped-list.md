# A computed numToSelect is a capped list

Status: implemented 2026-12-22 for `<selectFromSequence>` of numbers,
`<selectRandomNumbers>` and `<selectPrimeNumbers>` (#3004, #3012).
Builds on ADR 0037 (a load-time choice reads constants, and the check
evaluates them) and ADR 0041 decision 2 (a dynamic sequence is a capped
list). `<select>` keeps its document-constant `numToSelect`, and the
samplers' counts stay literal.

## Context

A selection's `numToSelect` was a `Literal` attribute: a number written,
or a reference to an element whose content is one. Its count was a fact
of the record, so its list held that many entries and nothing else.
`choices.md` keeps "a selection's numToSelect may read another
selection" and "a numToSelect may read a chain of numbers and maths" as
cases the language has. A count read from a selection, a math or an
iteration's index is a constant of its scope (ADR 0037) but not of the
record, so the planner cannot know it.

Two layouts were open: a structural list whose count is a structural
cell, rebuilt when it changes, as `<sequence to="$n">` is; or a capped
list whose live length is the count. A selection's count never changes
after the load, so a rebuild buys nothing, and the capped list needs
no new kind of element.

## Decision

A `numToSelect` the record refuses (`Error::Banned`: a reference that
is not to a number written) is planned as a value instead, read from
the attribute. The selection is then a capped list (`live: numItems`)
of [`MAX_PICKS`] entries, 32. Its live length, which `numItems`
aliases, is the count:

- `VecOp::Draws { counted: true }` reads the count as its last input. It
  draws that many values, the same way it draws a literal count, and
  makes the rest the missing value. A count that is not a whole number
  from 0 to the cap draws none.
- Each entry's row hides past the live length or with the selection
  (`ElemWiring::set_live`).
- The check (`check_sequence`) requires the count to be a constant of
  its scope, as every parameter is (`cells-choice-not-constant`). Its
  range must lie from 0 to the cap. A draw without replacement needs as
  many values as the most the count can be.
- `coprime` with a computed count is decided at the check, by the most
  the count can be. When the count can be more than one, it is refused
  as a literal count is (not positive whole numbers, or `from` and
  `step` sharing a factor). A draw of one value ignores it.

A literal count, or a reference to a number written, is planned as
before, with every entry live. Its rows hide with the selection, since
a capped list must have a hide sequence (`ElemWiring::finish`).

## Consequences

- The perf shapes have no selections, so their counts are unchanged.
- An element with a computed count holds 32 entries' cells whatever its
  count is. A count past 32 is refused at the check.
- `<selectFromSequence>` of letters or math, or with
  `excludeCombinations`, refuses a computed count (`cells-unsupported`),
  as does `<selectPrimeNumbers excludeCombinations>`.
- A capped list read whole inside math (any capped list: a selection,
  a tally, an intersection) is one value of its live entries: a leaf
  shape of its own (`LeafShape::Live`) bound to `SymKind::LiveList`
  over its live length and its entries, none the missing value, one
  that entry, more a list, or a tuple alone in parentheses (`($ta)`).
  `<boolean>$c = 8</boolean>` compares the one value drawn. A capped
  list of texts is read as any list is.
- A reference to a capped list's prop shown where it is written
  (`<p>$c</p>`, `$ci.selectedValues`, an answer's
  `submittedResponses.ci`) is a made value list of its own capped type
  (`CappedNumberList`, `CappedMathList`, `CappedTextList`,
  `CappedBooleanList`): its entries the referent's cells, its live
  length the referent's (`ListShape::live_of`: a capped list's `live`,
  a named sequence's own, a choice input's `numSelectedIndices`, or for
  an answer's recorded places the count of those that hold a value,
  one blank more before its first submission), its rows hidden past it.
- Not done: a capped list among a list's children (`<list>$c 7</list>`)
  still counts as one entry holding its live entries' list, or, for a
  count fixed at load (a tally's), as its cap; that needs the list
  around it to be capped too, its live entries compacted. In brackets
  among other entries (`($c, 7)`) it is spliced at its cap. Coprime
  with a computed count that is always one gives no warning.
- Not done: an index past every count the selection can take is still
  the missing value rather than an error at load, and an index past
  this variant's count gives no info. Both need the check to compare a
  literal index with the count's range.

[`MAX_PICKS`]: ../../crates/cells-core/src/components/structure/select_random_numbers.rs
