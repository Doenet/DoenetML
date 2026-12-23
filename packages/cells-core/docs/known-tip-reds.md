# Known reds on the tip of `claude/cells-exit`

The integrator (stream 14) keeps this list. There is one line for each test or case that is red on
the current tip, and one for each regression that a cells marker currently hides. The integrator
updates it every hourly pass, and when a stream reports a fix. Before you push, check your red
against this list: a red listed here is not yours to chase.

**Status** is one of: _routed_ (sent to the owner, no reply yet), _owned_ (the owner has taken it),
_fixing_ (a fix is in progress), _fixed in `sha`_ (fixed, to be confirmed on the next pass) or
_decided_ (an accepted divergence, with its reference).

**Confirmed** is the time (UTC) and tip of the last integrator pass that saw the red.

## Red on the tip

| Test or case | Since | Owner | Status | Confirmed |
| --- | --- | --- | --- | --- |
| cargo `components::tests::the_core_names_no_type`: `compile/ir/record.rs:749` (`planned_as == ComponentType::Text`) | e3fe4e585 | stream 2 | fixed in the commit that adds this note (a contract query) | reported by stream 21, 2026-12-23 17:06, tip 254c9af36 |
| `principles/screening.test.ts`: `propertyTypesAtLoad.md` lists every test it covers (`:38`, tagged TYPES-2.6, test is TYPES-2.5) | main merge 592d64ab9 | stream 6 | routed | 2026-12-23 16:50, d24e284c9 |
| `principles/screening.test.ts`: `select.md` lists every test it covers (`:72`, the test now starts on line 2783) | main merge 592d64ab9 | stream 6 | routed | 2026-12-23 16:50, d24e284c9 |
| `principles/runCase.test.ts` (cells): "an edit typed and not entered" (`mi shows "[x + 1]"`) | e69079684 (#3627) | prototype team | owned: the core is right, and the two-line expectation change is posted on #4042 | 2026-12-23 16:50, d24e284c9 |
| `lists.md` "a point in a list of points keeps its properties" (`$l[1].styleNumber` shows ＿, expected 2) | unknown | unassigned | reported by stream 3, to bisect | not yet confirmed by the integrator |

## Regressions a cells marker hides

The integrator re-recorded these cases' cells markers before this list existed, so that the tip
would stay clean. Each is a regression routed to its owner. When the fix lands, the marker shows
an unexpected pass, or the lines below drift, and the integrator clears them.

| Case | Since | Owner | Status |
| --- | --- | --- | --- |
| `tags/conditionalContent.md`: "a condition beside cases is ignored, with a warning at it" and "a condition that is one reference, ignored beside cases, is a warning at the condition" (`cells-unsupported-attribute` on `condition`) | e7bb441eb | stream 3 | fixing (in stream 3's next push) |
| `lists.md` "a property after an index into a list operator's results is the result's…" (`cells-path-too-deep` at `$c[2].value`) | fc9420adf | stream 11 | routed |
| `lists.md` "a list operator's results are read as its entries by each kind of parent…" (`cells-arity-mismatch` at `<list type="number">$which</list>`) | 5477df1d0 | stream 11 | routed |
| `lists.md` "hidden content between an entry and its list…" and "in a shuffle, a hidden repeat around an item…" (`cells-arity-mismatch` at a sort or shuffle of a hidden `repeatForSequence`) | likely 5477df1d0 | stream 11 | routed |
| `answers.md` "each written list award compares with the list input entry by entry…" (`$q30.creditAchieved` is 0, for an unordered math list award) | older: a literal relation in a math list was blank, exposed once an award's list was read as its entries | stream 2 | fixed in bedb08078 (marker re-recorded to q17) |
| `tags/repeat.md` "in an award, isResponse designates each iteration" (`$v` unknown, w0104; shows 0) | older than that range: a when read an iteration's names from outside it | stream 2 | fixed in the commit that adds this note (marker retired) |
| `copies.md` "a copy made as its source's case changes…" (`cells-unsupported`: a `<p>` in a branch interface) | likely f9d36313e (#3840) | stream 21 | routed via stream 2 |
| `tags/polygon.md`, `tags/lineSegment.md` "an index from an input reaches…" and `tags/conditionalContent.md` "what is entered in an extend's case…" (shows `( ＿, ＿ )` where ＿ is expected) | likely 7b3196d15 or f63ea24c3 (#3447, #2989) | unassigned | to bisect |
| `lists.md` "what is typed in an entry of a reference to a group holding a collect of inputs…" (`cells-unsupported` at `$al1b`) | surfaced by 9d22872b3; cause is #3868 linking | stream 3 | owned (handed over by stream 9; stream 9's 7a3e384d8 records the marker) |
| `values.md` "a reference past a repeat's end among a list's items…" (`cells-request-lands-nowhere` at `bindValueTo="$a[2]"`) | 24ba977fa or 30307ce53 (#3178) | stream 4 | routed |

## Fixed, to clear on the next pass

| Case | Fixed in | Note |
| --- | --- | --- |
| `types.md` "responses a select in an award makes are not typed…" and "a tag made from an answer whose responses aren't typed…" (`cells-uncopyable-type`) | bc78c5492 (stream 2) | stream 2 pruned the marker lines |
| `inheritance.md` "a paragraph's style colors its own words…" (textColor `#2963FF`) | 2d6e90f52 (stream 13) | drop the cells marker if it passes |
| `tags/choiceInput.md` "with selectMultiple, an entry of the lists replaces the choice it held" (lands-nowhere warning) | ba5585c85 (stream 1) | drop the warning lines; #3695 remains |

## Decided, not regressions

- `tags/repeat.md` "a value from literal text takes a change": the `cells-request-lands-nowhere`
  warning is deliberate until #3819 lands (stream 4).
- `answers.md` "one value, a tuple, a set…": cells emits no run-time info for a list typed into a
  non-list answer, because its diagnostics are compile-stage (stream 2).
