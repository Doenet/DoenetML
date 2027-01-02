# A computed numToSelect is a capped list

Status: implemented 2026-12-22 for `<selectFromSequence>` of numbers,
`<selectRandomNumbers>` and `<selectPrimeNumbers>` (#3004, #3012).
Amended 2026-12-23: the list-making operators over a collection whose
count is a cell (#4176); see "Amendment" below.
Amended 2026-12-31: an option's `selectWeight` (#5805); see the last amendment.
Builds on ADR 0037 (a load-time choice reads constants, and the check
evaluates them) and ADR 0041 decision 2 (a dynamic sequence is a capped
list). `<select>` kept its document-constant `numToSelect` until the
second amendment below; the samplers' counts stay literal.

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
  `CappedBooleanList`, and `CappedPointList` for a cobweb's `vertices`,
  which a `<list>` of points ending with one settles as too): its
  entries the referent's cells, its live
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
- A sampler's `numSamples` may change after the load, so its list grows:
  it holds 32 entries, or as many as it was asked for, up to 1,000,
  drawn in blocks of 250. A change past that is refused.
- An index past every count the selection can take is an error at load
  (`cells-no-entry`, 2026-12-25): the check compares a literal index with
  the count's range. Not done: an index past this variant's count gives
  no info.

[`MAX_PICKS`]: ../../crates/cells-core/src/components/structure/select_random_numbers.rs

## Amendment: list-making operators over a collection (2026-12-23)

`<sort>`, `<shuffle>`, `<sortIndices>`, `<tally>`, the scans
(`<cumulativeSum>`, `<cumulativeProduct>`, `<cumulativeMin>`,
`<cumulativeMax>`, `<differences>`) and an `<indexOf>` or
`<searchSorted>` with a list `target` read their operands as a list
whose count the planner knew. A repeat, a structural sequence
(`<sequence length="$n"/>`, ADR 0041 decision 2) or a collect among
them has a count that is a cell, so they listed NaN or one entry
(#4176). They are capped lists too, by the same layout:

- Each such collection among the operands, read whole by a path of
  names, is [`MAX_LIVE_ITEMS`] (32) references to its items
  (`live_operands`): `$r[k]`, the missing value past its count.
- The live length (`numComponents`, which `numItems` aliases) is the
  other operands' count plus each collection's (`live_count`); NaN, so
  that no row shows, when a count is past the cap. Rows past it hide
  (`ElemWiring::set_live`).
- A sort orders the missing value last, so its live entries come
  first. A shuffle draws over every slot, then moves the drawn entries
  that hold a value first, keeping their drawn order. A tally counts a
  missing value in no category and as no distinct value.
- A scan is no longer strict in a missing input (ADR 0046): each
  output is missing from the first missing input in its prefix on, as
  the current core's are, so the live entries stay.
- `<sortIndices>`, a scan and an `<indexOf>`'s targets take one such
  collection, written last, so the live entries are contiguous; any
  other layout is refused (`cells-unsupported`). A sort and a shuffle
  order numbers, maths, texts and booleans this way, a missing entry
  after every value, a blank among them; a collection of points among
  their operands is refused, and texts beside items that are none.
- An `<indexOf>`, `<argMin>`, `<argMax>` or `<searchSorted>` takes one
  such collection among its operands, written last, so a position is its
  operand's: the missing value equals no target and is neither least
  nor greatest, and an argMin or argMax with no live operand is 0. Of
  booleans it is refused.
- A sort or shuffle of components keeps its order before its hide
  sequence, where the view reads it (`in_order`).
- Outlining settles an `<indexOf>` or `<searchSorted>` whose `target`
  names a repeat or a collect as the list of positions
  (`settle_index_of_lists`).
- A typed `<list>` (and `<numberList>`, `<mathList>`, `<textList>`,
  `<booleanList>`) holding one such collection, written last, beside
  other items or alone, settles as its capped list
  (`CappedNumberList`, ...; `list::capped_of`) and lists the
  collection's items the same way (`plan_list_as`), its element rows
  counted so (`element_rows`). A written `type` keeps the typed list
  where its one child is a repeat or a collect: its entries are the
  iterations' values, not one list of components (CORE-REQUESTS row
  175, where sortIndices over such a list read one entry). A
  collection before other items, or several, is not retyped: it reads
  as it did before, one value each (`<list>$cn 7</list>`).
- Such a list has no count its record tells (`list_len` is None), so a
  reference to it (`<sum>$s</sum>`, `<list>$s 7</list>`) is one value of
  its live entries, as a selection's of a computed count is.

- A capped list read whole among such an operator's operands, or a
  typed list's items, alone too (`<sort>$sh</sort>`, `<list
  type="number">0 $s</list>`, `<list extend="$s"/>`), is read the same
  way: its first [`MAX_LIVE_ITEMS`] entries (`capped_items`), its live
  length its count. This replaces the "not done" above for these
  operators and the typed lists.
- Several capped lists in a typed list, and other items after one
  (`<list>$l 9 $l</list>`, `<list>$r $s</list>` of two repeats,
  `<list>$P.xs $P.xs</list>` of a point a value gives), are the entries
  of each in turn, whatever their type (`packed_entries`): each moved up
  to follow the live ones before it. More than its limit of items is
  refused. This replaces "read as one value each" above for a list
  settled as capped.

Not done: a tally with no categories and no such collection still
splices at its operands' count, so `<sum>$t</sum>` of
`<tally>1 4 1</tally>` reads its missing entry. Giving it no planned
count makes it a capped list, which a list type with no live count
(`<chart>$t</chart>`, `<list>$t 9</list>`) cannot take whole yet (an
arity mismatch), so that waits for those readers. Its `categories`,
read whole, is as long as its counts (`sequence_live`, CORE-REQUESTS
row 178).

[`MAX_LIVE_ITEMS`]: ../../crates/cells-core/src/components/operators/sort.rs

## Amendment: a collect gathers a capped list's live entries (2026-12-24)

A `<collect>` gathers an entry of a list by its row, and a capped list has
a row for each place, past its live length too: a collect counted all 32
(#3849). A build now gathers the rows below the live length, records the
length it used (`Structure::lengths`), and is built again when the length
differs, as a repeat's count and a case a collect gathers through (#3848)
are. The template graph keeps every row, and the collect's count reads the
live length, so a length that reads what is gathered from the list is a
loop. The length, as whether a case is shown, is a root of the live walk, so
that it has a cell where nothing shows the list. A length that is a literal is as
before.

## Amendment: a sampler draws afresh when its count changes (2026-12-24)

A sampler (`<samplePrimeNumbers>`, `<sampleRandomNumbers>`, and the
others with a `resample` action) whose count is read from a value draws
every value afresh when that count changes, as it draws afresh when a
parameter or an exclude it reads changes (#3011): the count is mixed
into its draw (`OpSpec::Remix`), as those are. Before, a draw for a
count of six kept the five values drawn for a count of five and added
one. The draw is still a function of the document seed, the resample
count and what it reads, so it is the same for the same count, and a
save and reload, which restores the count, gives the same values. A
selection (`<selectRandomNumbers>`, `<selectFromSequence>`), which has
no `resample`, keeps its draw as before.

2026-12-24 (#3847): one collection of a computed count may stand before
other items of a typed `<list>`: each entry from it on is the collection's
item while there is one, else the other item as far past them
(`packed_entries`). An untyped `<list>` types what a sequence, a repeat or
a collect written among other items makes, one value each; text beside a
`<group>` of several is `doenet-e0076`, not left out. `<argMin>`,
`<argMax>`, `<indexOf>` and `<searchSorted>` find their position in the
list of every item, wherever the collection is written and however many it
holds. A `<sort>`, a `<shuffle>` and the cumulative operators keep the cap
of 32 items, showing none past it.

2026-12-24: a cap is an error where the DoenetML fixes a count past it.
Each element that reads the first 32 items of a collection records the
port of its count (`ElemWiring::caps`), and the check refuses the element
where that count is a constant past the cap (`check_capped`). A count a
reader's input gives is known only as the document runs, where no
diagnostic is given (ADR 0013): such an element shows no items, or the
missing value, never some of them.

2026-12-25 (CORE-REQUESTS row 239): a `<tally>` with no `categories` has as
many entries as distinct operands, which only the run knows where it has
several, so its record tells no count (`CountedEntries::count`) and what
reads it reads its live entries, whole or by its list's name (`$t`,
`$t.numbers`). It was spliced as one entry per operand, its empty places
among them. A `<chart>` and a `<series>` are capped lists too, no longer
refusing a collection whose count a value gives; a chart's `categories` is
a named sequence, live to the length of its longest series. A list of
numbers may hold several such collections, wherever they are written: one
instruction packs their items (`SymKind::PackLists`), which passes no write
to them. A text read as a number where only the type pass knows it for one
is the number it writes (`Flow::ValueOf`), not its place in the table of
texts.

2026-12-25 (#3847): 32 is how many items an element is first compiled to
read, no longer the most it can. Where a collection has more when the
document loads, the document is compiled again with that element reading as
many (`LiveNeeds`, by node; `PlanCtx::live_cap`), up to 254, or 63 for a
text; an operator's own limits stay (a tally's 64). Three places find it:

- the check, for a count the DoenetML fixes (`check_capped`,
  `Error::MoreItems`), hidden elements and cases not shown among them;
- the load, once the structure settles, for a count an input's prefill, a
  draw or a computed value gives (`Document::settle_load`), again until no
  collection has more, as what reads a capped list learns its length only
  once that list is read whole;
- a state restored (`Document::restore_state`): the document is compiled
  again, loaded afresh and the state applied to it. Saved state names a
  cell by its element's key and prop, so it fits either compile.

Past what an element can be compiled to read it is an error at load. That
is the one diagnostic that can follow from a value and not from the source
alone, so `diagnose` doesn't give it for a count an input holds. A count a
reader changes past what is read is refused as before, now at the element's
own number, which only a load raises. `<tally>`, and `<indexOf>` and
`<searchSorted>` with a list `target`, now give nothing past what they read
of their operands, where they answered from the first 32.

## Amendment: a `<select>` whose count a value gives (2026-12-25)

A `<select>` holds components, not entries, so it is no capped list: it is
built with the picks it has. Its `numToSelect` may be any constant of its
scope (a selection's value, an iteration's index), as a selection's is.

- The check takes the count's range. Without replacement the most it can
  be must be drawable from the options (`doenet-e0073`); with replacement
  it may have no bound (`$i` of a repeat an input lengthens).
- A build picks as many as the select's `numItems` held in the build
  before, none in the first, and lists it among `Structure::lengths`, so
  the load builds again until it picked as many as it says. Each such
  select adds a pass to the structural depth.
- A count that is not whole picks as many as the next whole number, as
  the current core's does.
- What reads the picks as values reads a repeat over them (#4531).
  Outlining makes one beside each such select whose options each hold one
  component, all of one type: hidden, a child of nothing, with no node of
  its own. A `<list>`, an operator (`<sum>`, `<sort>`) and a function
  (`sum($s)`) take it where the select is named or written in them, so a
  list of maths or numbers with one among its items has a live length, as
  with a written repeat. Its label in a message is `<select>`.
- Options of different types make no such repeat, and a `<collect>` reads
  none: those are refused, as before. Options that each hold a list make a
  list of lists, an error (LISTS-2.11).

## Amendment 2026-12-31: a `<select>`'s weights

An `<option>`'s `selectWeight` written with a reference is a document
constant the check evaluates. One that differs by the iteration or the
variant (`<repeat for="0 1" valueName="v"><select><option
selectWeight="$v">`) is known only where it is drawn, so a build draws by
the value the build before found, and is followed by another where it drew by
a value that is no longer the weight (`Structure::weights`), as a count is.
It is kept among the counts as the bits of an `f32`. One that is no positive
number is 0; where all are 0 the last option is picked, as on the JavaScript
core.

## Amendment 2026-12-31: a selection of more than 32

A `numToSelect` that is no literal is held in a list of 32 (`MAX_PICKS`)
until the check finds that it can be more: the element is then compiled
again (`LiveNeeds`) to hold the most it can be, up to the 255 one draw makes
(`DRAWS_AT_ONCE`), past which it is an error as before. One an index with no
end gives (`numToSelect="$i"` in a repeat an input lengthens) holds 255, and a
change to an iteration that selects more, the 256th here, is refused.

Whether such a selection can always be made is told by how its parameters
differ (`Constants::surely_holds`, CHOICES-2.5, #5395): each a sum of the
values it reads, so `from="$i" to="$i+5"` holds 6 whatever `$i` is.
