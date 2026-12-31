# Plan: one `<list>` for every list (LISTS-1.8, NAMES-1.7, LISTS-1.7)

Status: proposed 2026-12-02; steps 1 to 7 done (2026-12-03). Follows the DoenetML principles on
Doenet/DoenetML's branch `claude/wizardly-cray-9tas6j` at `7deb68b`
(LISTS-1.8, one `<list>` for every list, and the rules it rests on,
NAMES-1.7 and LISTS-1.7), which `main` implements from #2708 to #2755. Builds on
ADR 0041 (every list is a sequence), ADR 0063 (a list over a math value
is settled late), ADR 0076 (a type is what an author can name) and the
math entries plan (a `<math>` is always a math).

## What the principles now say

- **One tag.** `<list>` replaces `<mathList>`, `<numberList>`,
  `<textList>`, `<booleanList>`, `<pointList>`, `<vectorList>`,
  `<intervalList>` and `<tupleList>` (a math list). The typed tags still
  load on `main`; a converter removes them later (LISTS-1.8; lists.md's Tier 3 note).
- **Its entry type is decided at load:** from a literal `type` (`math`,
  `number`, `text`, `boolean`, `point`, `vector`, `interval`; another
  letter case applies with a warning; anything else is `doenet-e0099`
  and ignored), else from the components in it (`<list>$P $Q</list>` is a
  list of points, text beside them read as points), else math. An empty
  untyped `<list>` written in a list takes that list's type (LISTS-1.8).
  Kinds that don't match are `doenet-e0076`; an attribute of another
  type is `doenet-e0004`; `<list>` counts only with `numItems`.
- **A math is one value (LISTS-1.7):** each math in a list is one entry,
  whatever its value; `mergeMathLists` is gone; a `<math>` child with a
  comma outside brackets is `doenet-e0098`. `<mathInput list>` is the
  input whose value is a list.
- **An index reads one entry (NAMES-1.7)**, placed by the counts before it, not
  their values.
- **Brackets around a list are its items (LISTS-2.9):** `($l)` a tuple.
- **A list is set as a whole (ACTIONS-1.4)**; one entry is one target.
- **An answer's responses are a record reached by name (ANSWERS-1.2).**
- **A `<list>` of objects or content is a collection of them** (LISTS-2.5, LISTS-2.8).

## What the cells core does today (probed 2026-12-02)

| DoenetML                                  | today                       | the principles             |
| ----------------------------------------- | --------------------------- | -------------------------- |
| `<list name="l">1, 2, 3</list>`           | `doenet-e0002`, no such tag | a math list `1, 2, 3`      |
| `<mathList><math>1, 2</math></mathList>`  | two entries                 | `doenet-e0098`             |
| `<mathList>$m 4</mathList>`, `m` is `1,2` | three entries               | two                        |
| `<mathList>$mi</mathList>`                | over the value (ADR 0063)   | one entry                  |
| `<tupleList>`, `<vectorList>`             | `doenet-e0002`              | a math list, a vector list |
| `<list>$P.xs</list>`                      | `doenet-e0002`              | a math list                |

## Steps

Each step leaves the suite passing.

1. **`<list>` of values.** A `<list>` settles at load as the typed list of
   its entry type: the type a literal `type` names, else the type its
   element children and references share, else math. The reference case
   settles once names resolve, beside ADR 0063's late settle. Its type is
   then the typed list's (`MathList` …), so everything a typed list does
   it does; an author still sees a `<list>` (its tag, `numItems`).
   `doenet-e0099` for a `type` naming no list, `doenet-e0076` for kinds
   that don't match. `<tupleList>` loads as a math list.
   **Done** (2026-12-02). `<list>` (`ComponentType::UntypedList`,
   `components/values/list.rs`) declares `Settle::ListByEntry`; outlining
   settles every `<list>` before container copies (`settle_lists`),
   again until none changes, since one may name another. Its items are
   its element children's author types and what its references and its
   `extend` name (`ref_type`), joined (a number beside a math is a math).
   Another letter case of a `type` is `doenet-w0197`. Every typed list
   counts with `numItems` too. A list's text with a comma outside
   brackets is split at those commas only (`x + 1, y` is two entries).
   `<tupleList>` is a math list (a second tag of `<mathList>`). Not yet:
   `<vectorList>` (no vector list in the core; `type="vector"` is
   unsupported), `$P.xs` (no such prop in the core).
2. **A math is one entry (LISTS-1.7).** A math child or a reference to a
   math in a list is one entry: no merging, ADR 0063's over-a-math-value
   case retired (a list over a `<mathInput list>`'s value or a list prop
   stays). `doenet-e0098` for a `<math>` written in a list with a comma
   outside brackets.
   **Done** (2026-12-02): `mergeMathLists` is gone, a `<math>` child with
   a comma outside brackets is `doenet-e0098`, and a reference to a math
   or a math input, or to its value, is one entry (`names_math_value`).
   A list over a function's extrema stays over the value. Also done
   (2026-12-02): LISTS-1.7 outside lists, a comma outside brackets in a
   type's one math value `doenet-e0098` (`components/one_value.rs`, read
   by `parse_record`), and item 3, a plain `<mathInput>` refusing one
   typed, so an operator over a math input reads one operand
   (`an_operator_reads_a_math_input_as_one_operand`). Not yet:
   `<mathInput list>`.
3. **The hints and the warnings:** `doenet-i0062` (words read as
   products), `doenet-i0063` (tuples in a graph), `doenet-w0212` (an `<li>`
   in a `<list>`), `doenet-w0213` (an untyped list the load can't read).
   **Begun** (2026-12-02): the two hints (`list::hint`, given by
   `settle_lists` for a `<list>` with no `type` written as text alone).
   Open: `doenet-w0212` (an `<li>` in a `<list>` is replaced by an error box today, not left
   out) and `doenet-w0213`.
   **Done** (2026-12-02): an `<li>` written directly in a `<list>` is left
   out with `doenet-w0212` (outlining and the record both skip it,
   `list::leaves_out`); an untyped `<list>` with an item whose type the
   load can't read (a reference the typing stage reads as `Unknown`, a
   choice whose branches are of no one type) is a list of maths with
   `doenet-w0213`. Every such reference the core accepts today is refused
   for another reason first, so `w0213` has no document that reaches it
   yet.

4. **Lists of objects and content** (LISTS-2.5, LISTS-2.8): a `<list>` of
   components with no typed list is a collection of them.
   **Done** (2026-12-02), in part. A `<list>` whose items have no typed
   list (lines, `<p>`s, a group kept whole, which counts as content)
   settles as `ComponentType::ItemList` (`components/values/item_list.rs`,
   role `ItemList`): shown as a `<group>` is, its tag the renderer's;
   `numItems` its count of items; `$l[k]` with a literal `k` its `k`-th
   element child, `cells-no-entry` past them (DIAGNOSTICS-2.7). Content beside a
   value is `doenet-e0076`. Not yet: an index only the run decides, an
   item written as a reference (`<list>$a1 $a2</list>`), a list of
   components in a list flattened (LISTS-2.5), a `<sort>` or `<shuffle>` of
   one, and LISTS-2.8's `type` naming any tag.
   **Done** (2026-12-02), but for `<sort>` and `<shuffle>`: items written
   as references (`<list>$c1 $c2</list>`, its `$ref` children added in
   order when it settles, `$l[2]` the referent); a list of components in
   it flattened into its items (`list_items`); `$l[$k]` an item by an
   index the run decides (`Collection::Items`, over its children, where
   none is a nested list); and `type` naming any object or content tag
   (LISTS-2.8), `doenet-e0099` for an input, a composite or a group.
   **Done** (2026-12-03): a `<sort>` or `<shuffle>` of components, written
   in it (`<shuffle><p/>…</shuffle>`) or given by reference (`$a $b`, a
   list of components `$l`, its items, LISTS-2.5). Its rows are the
   components themselves, written or copied (`ElemPlan::keeps_children`;
   outlining adds its `$ref` children, `add_ordered_refs`); its order,
   drawn for a shuffle and by `sortByProp` for a sort (which a sort of
   components must name), is its `componentOrder`, which the core's text
   and the worker's bridge draw them in (`inOrderOfComponents`); `$s[k]`
   is the component it shows `k`-th, through `componentOrder[k]`
   (`Collection::Items`, a copied list flattened into its items);
   `numItems` counts them. A point is a value a sort compares, never such
   a component. The cells viewer still draws them as written.

5. **Writes (ACTIONS-1.4):** a list target set as a whole; another count only
   where the entries are the list's own.
   **Done** (2026-12-02), in part. `<updateValue target="$l">` reads
   `newValue` as a list (its text split as a list's, or another list's
   entries) and plans both as tuples (`list_tuple`), so the tuple's
   inverse writes each entry, through what an entry reads, when the
   counts agree, and nothing when they don't (the request is dropped).
   `target="$l[2]"` was already one entry. Not yet: another count where
   the entries are the list's own (a list's count is static in the core,
   ADR 0041, so this needs a structural count), `doenet-w0223` at the
   click, `<mathInput list>` (INTERACTION-1.7), an object's dimension
   (INTERACTION-1.6), `maxNumber` and a list whose whole content is one list.
   **Done** (2026-12-02), but for item 8. A list of its own literal pieces
   (with no attribute but `name`, `type`, `asList`) that an element
   writes as a whole (`target="$l"`, a `<mathInput list>`'s
   `bindValueTo`) is laid out over a value of its own, an essential math
   cell holding the list of its pieces (`settle_written_lists`,
   `plan_over`), so a write takes any count (item 2). `<mathInput list>`
   (literal): its value a list, `Document::parse_math_for` reading what is
   typed as one (the worker and the viewer parse through it); a `<list>`
   over it takes its items (LISTS-1.7); bound to a list it writes the
   list whole, entry by entry through `SymKind::ListOf` where the entries
   come from elsewhere, any count where it is over a value (items 5, 7);
   bound to one value it sees a list of one (item 9). A press whose write
   is dropped warns `doenet-w0223` (since step D a refusal, not a
   diagnostic: `TickOutcome::refusals`, the wasm's `last_refusals_json`). An edit giving a point another dimension already
   snapped back (item 6).
   **Done** (2026-12-03), item 8: a list over a value with `maxNumber`
   reads it through `SymKind::ListAtMost`, which shows at most that many
   items and whose inverse writes a value of at most that many and drops
   one of more, so the edit snaps back (with `doenet-w0223` from a press);
   a list of its own pieces with `maxNumber` may now be written as a
   whole.

6. **An answer's responses as a record (ANSWERS-1.2)**, when the core has
   `currentResponses`.
   **Done** (2026-12-02), in part. `$a.submittedResponses.mi` and
   `$a.currentResponses.mi` reach the response the answer records for
   the input the field names, resolved from the answer as a reference
   is (`response_at`): the `response` it made for an input its whens
   read, else its own response when it reads its one input itself.
   `$a.submittedResponse` (and the record alone) names its one response;
   of several, `doenet-e0102`. A field naming none is `doenet-e0101`; an
   index after the record is refused. Not yet: a field that is a path
   (`sec1.m`, `r[2].mi`), a response for every input written in the
   answer (ANSWERS-1.2; today only those its whens read, or its one
   input), and the submitted event naming each source (item 6).
   **Done** (2026-12-02), but for an index in a field. A field is a path
   of names from the answer (`$a.submittedResponses.sec1.m`); an answer
   that makes responses makes one for every input written in it (item 8),
   planned after those its awards read; `Document::answer_response_names`
   (and the wasm's) names each response's input for a host's submit event
   (item 6).
   **Done** (2026-12-03): an answer takes content, a group and a
   `<repeat>` among its children (`inputs_inside`), the inputs inside
   them its own; an input in a repeat has a response in the repeat's
   template, one per iteration (`iteration_responses`), which a `<when>`'s
   `$r[1].mi` reads and the answer's submit reaches (`responses_below`);
   a field may hold an index (`$a.submittedResponses.r[2].mi`), the path
   walked from the answer as a reference is and the response of the input
   it ends at read; `answer_response_names` names such an input
   `r[2].mi`.

7. **The typed tags go** when `main` removes them.
   **Done** (2026-12-02, by the user's decision, ahead of `main`, which
   still loads them at `bec101e`). The typed lists are internal types a
   `<list>` settles as: their tags (`mathList`, `tupleList`,
   `numberList`, `textList`, `booleanList`, `pointList`,
   `intervalList`) are `doenet-e0002`, naming the `<list>` to write
   (`list::retired`). A `<list>` takes `asList` itself, and one that
   reads as one reference with `type` beside its name is still settled
   over a value (ADR 0063). Every test, spec, golden document and fixture
   was rewritten to `<list>` (a `<mathList>` holding a boolean, a text or
   a number among its items now writes `type="math"`, since `<list>` types
   itself by them, LISTS-1.8). The renderers still see the
   typed lists' names (`mathList`, …), which the contracts key on.

## Earlier open items, against the principles

- ADR 0076 step 6's "an answer's responses as a tuple" is replaced by
  ANSWERS-1.2 (step 6 here).
- ADR 0063's `<mathList>$mi</mathList>` over a math value is replaced by
  LISTS-1.7 (step 2 here).
- Unchanged: an extend of a reactive choice whose branches join, a
  `<when>` in a text answer's award, ADR 0064 §3's conversion table, a
  text read as a number over an extend, and ADR 0076's three open
  questions.
