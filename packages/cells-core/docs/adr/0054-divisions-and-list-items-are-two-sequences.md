# Divisions and list items are numbered in two sequences

Status: proposed 2026-11-23. Builds on ADR 0028 (counted values), ADR
0038 (the core names no component type) and ADR 0044 (document-wide
counters), whose open item this settles.

A division is numbered among the divisions beside it, looking through a
`<div>`; a `<part>`, a `<task>` and a `<problems>`' problems are numbered
among their parent's list items instead, which a `<div>` bounds. Both are
the section's `number` aggregate; a type declares what it is to each
sequence.

## Context

The current core numbers sections in two sequences
(`utils/sequenceNumbering.js`):

- **Divisions** (`DIVISION_SEQUENCE`): every
  `_sectioningComponentNumberWithSiblings` (the divisions, an aside, a
  part) takes the next number among the divisions beside it. The sequence
  passes through a `<div>` (and `<statement>`, `<introduction>`,
  `<conclusion>`, which are divs), a `<cascade>`, a `<page>` and the
  wrappers an external copy arrives in; every other component bounds it,
  numbering the divisions among its children from 1.
- **List items** (`LIST_ITEM_SEQUENCE`): a section that is a list item (a
  `<part>` or `<task>` always, any sectioning child of a component with
  `asList`, which `<problems>` and `<exercises>` default to) takes the
  next number among every sectioning sibling (an unnumbered `<proof>`
  too), passing through a `<cascade>` and a `<page>` only. It shows no
  parent's number. A list item still takes its place among the divisions.

A composite (a group, a choice, a repeat) is no container there: its
replacements are its parent's children, which is what this core's
structure kinds are to the aggregate.

Until now this core had one sequence, the divisions', through the
structure only: a section inside a `<div>` started over at 1, and a part
was numbered among its sibling divisions.

## Decision

1. **What a type is to the sequences is a declaration** (ADR 0038). A
   numbered type (`numbered: Titled(..)`) is an item of both. Two more
   declarations, both flags on a type that is neither numbered nor
   structure (`Numbering`):
   - `passes_divisions`: the divisions' sequence passes through it (a
     `<div>`, `<statement>`, `<introduction>`, `<conclusion>`); it bounds
     the list items.
   - `unnumbered_division`: a sectioning component with no number (a
     `<proof>`): a place among the list items, none among the divisions,
     and it bounds both.
   Any other type bounds both. `<statement>`, `<introduction>` and
   `<conclusion>` were `structure: Transparent`; they are pass-throughs
   now, as the divs they are in the current core.

2. **A numbered type says which of its sections are list items**:
   `numbered: Titled(include, label, title, listItem, asList)` names two
   constant 0/1 props, `listItem` (always a list item: `<part>`,
   `<task>`, by tag) and `asList` (its sectioning children are list
   items: `<problems>`, `<exercises>` by default, the `asList` attribute,
   a literal since it decides the wiring). A section is a list item when
   its own `listItem` is on, or its parent's (the nearest ancestor that is
   no structure) `asList` is.

3. **One walk, two counters.** The aggregate walk
   (`build/expand/aggregate.rs`, and the template graph's twin
   `compile/graph/aggregate.rs`) counts each component's children in a
   division counter and, when one of them is a list item, a list-item
   counter, each with the gate of the cases between it and the child. A
   pass-through continues the division counter and starts its own list
   items; a list item's `number` is the list-item counter's, and the
   division counter advances past it all the same. A component with no
   list item keeps no list-item counter, so a document without one builds
   the same cells as before.

4. **The full number is the core's**: `Document::section_number` ("2.1")
   leaves out the parent's number for a list item, and the wasm `Core`
   exports `section_number` and `is_list_item`. The bridge sends the
   core's string (reading the `number` cells it is made of, so a count
   that changes recomputes it); the test adapter reads it too.

5. **A heading is composed where it is read.** A section's `title`,
   `titlePrefix` and `sectionName` are the renderer's words around the
   number and the `<title>` child: the test adapter composes them as the
   current core's `composeTitlePrefix` does, in English, from the number
   the core holds, the title child's text and the heading attributes
   (`includeAutoName`, `includeAutoNumber`, their `IfNoTitle` defaults,
   `noAutoTitle`), which a section now accepts as presentation. `renameTo`
   is read on a `<problems>` and an `<exercises>` and refused on the other
   divisions, as in the current core.

## Considered options

- **A `<div>` as `structure: Transparent`.** Numbered right for the
  divisions, but every sequence would pass through it, the list items'
  too, and a part in a div would continue its problem's parts; and it
  would make a div's children a sticky group's members.
- **A second aggregate prop for the list-item number.** Two cells per
  section where one is ever shown; a section is a list item or not by
  constants, so one `number` holds whichever it is.

## Consequences

- Sections inside a `<div>` continue the sequence around them, through
  cases and repeats at runtime (`components/containers/section.spec.rs`);
  parts are numbered as in the current core beside a proof, an aside or a
  div.
- `<cascade>` and `<page>` are pass-throughs of both sequences in the
  current core; the cells core has neither component yet. Each would
  declare it: `passes_divisions` does not cover the list items, so a
  third flag (passes both) comes with the first of them.
- `$sec.title` and `$sec.sectionNumber` as references read a string made
  from a number that can change in a tick; they wait for text joined in
  a tick (the brief's decision 7). The hosting page's
  `initializeCounters` (a division counter's start) is a load option the
  compile does not see yet, and waits too.

## A math's LaTeX, rounded for display

A second decision rides with this ADR, since both make what a reader is
shown match the current core's (this sweep had one ADR number): a math's
`latex`, which the bridge sends a renderer and the tests read, is written
as the current core's `mathDisplayString` writes it.

- **The rounding is the display's, done by the core's engine.**
  `sym::Display` holds the number-display settings (`displayDigits` 3,
  `displayDecimals` 2, `displaySmallAsZero` 1e-14, `padZeros`,
  `avoidScientificNotation`, `displayBlanks`, the current core's
  defaults) and writes an expression, a number or a point's coordinates
  as `round_numbers_to_precision_plus_decimals`, `set_small_zero` and
  `to_latex` with the padding options, the same library calls the current
  core makes. `Document::display_latex` writes a math cell's expression
  so; the wasm `Core` exports `display_latex`, `number_display_latex` and
  `coords_latex`, each taking the settings as six numbers. No cell holds
  the rounded value: the value keeps every digit.
- **The settings are presentation.** `displayDigits`,
  `displaySmallAsZero`, `padZeros`, `avoidScientificNotation` and
  `displayBlanks` join `displayDecimals` among the attributes any element
  accepts, and the reader resolves them (`displaySettings` in
  `cells/contracts.ts`) as `utils/numberDisplay.js` does: digits and
  decimals from the nearest of the element and its referents that gives
  either, the other then off. A setting given by a reference
  (`displayDigits="$n"`) and one taken from a sole child are not followed;
  those wait for the settings as props.
- A math shows its expression as written when its cell holds one, else
  its number; `<m>`'s LaTeX joins its trimmed pieces with spaces, and an
  `<md>`'s rows each follow `\notag `, as in the current core.

## Migration

1. Done (2026-11-23): `Numbering`, `passes_divisions`,
   `unnumbered_division`; `Numbered::list_item` and `as_list`; the
   section's `listItem`, `asList`, `renameTo` and heading attributes; the
   two counters in both walks; `Document::is_list_item`; the wasm
   exports; the bridge's division number; the adapter's `sectionNumber`,
   `enumeration`, `isListItem`, `title`, `titlePrefix`, `sectionName` and
   `level` for the divisions, an aside and a proof.
2. Open: `<cascade>` and `<page>` (pass-throughs of both sequences);
   `initializeCounters`; a section's title and number as references.
   Done 2026-11-24 (ADR 0058): `<page>`, the third flag `passes_both`;
   a section's `title` and `sectionNumber` as text a reference reads,
   made as a join is. Still open: `<cascade>`, whose steps are revealed
   by a derived count no gate the core has can follow (ADR 0058,
   Migration), and `initializeCounters`.
3. Done (2026-11-23): `sym::Display`, `Document::display_latex`, the wasm
   exports; the bridge's math, `<m>`, `<md>` and point LaTeX; the
   adapter's `latex` of a math, an interval, an `<m>`, an `<md>` and a
   point, and an `<m>`'s and `<me>`'s `text` and `renderMode`.
4. Open: the settings as props (a reference, a sole child's); rounding in
   a math's `text`; numbered display math (the `equation` counter, ADR
   0044). Done 2026-11-24 (ADR 0058): the settings as props of a
   `<math>` and a `<number>`, so one given by a reference follows it.
   Still open: a sole child's settings, and the props on a point and the
   operators.

## Amendment (2026-12-18): titled blocks have a counter of their own

PROPERTIES-2.2 numbers the titled blocks apart from the sections: within
a section, the sections inside it (`<section>` and its subsections,
`<paragraphs>`, `<problems>`, `<exercises>`) count among themselves, and
the titled blocks (`<aside>`, `<definition>`, `<example>`, `<problem>`,
`<theorem>`, …) share another counter, also from 1, as PreTeXt numbers
them. The walk keeps a third counter beside the two above, which passes
through what the division counter passes through and is settled after a
repeat the same way. A block takes the next block number, takes no
place among the divisions, and advances the list items as a division
does. `Numbered::block` says, from a type's `label`, whether it is a
block: an `<aside>` always is, and a section's tag decides
(`section::is_block`).

## Amendment (2026-12-31): the host says where the document's counters start

`initializeCounters` is a load option (`LoadOptions::initialize_counters`,
#3996): the number the document's first division on a counter takes, by the
tag of a division it counts. As in the current core, the first entry for a
counter is the one taken, an entry for any tag also starts the list items
counted among the document's own children, and only the document's own
counters start there: a section numbers what is inside it from 1. It is
planned into the compile (`Plans::counters_start`), so the template graph
and the build count from the same numbers. A saved state doesn't hold it:
the host gives it with each load.
