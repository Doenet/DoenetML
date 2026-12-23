# Known reds on the tip of `claude/cells-exit`

The integrator (stream 14) keeps this list. It has one line for each test or case that is red on
the current tip, and one for each regression that a cells marker hides. The integrator updates it
every hourly pass, and when a stream reports a fix. Before you push, check your red against this
list. A red listed here is not yours to chase.

**Status** is one of: _routed_ (sent to the owner, no reply yet), _owned_ (the owner has taken it),
_fixing_ (a fix is in progress), _fixed in `sha`_ (fixed, to be confirmed on the next pass) or
_decided_ (an accepted divergence, with its reference).

**Confirmed** is the time (UTC) and tip of the last integrator pass that saw the red.

A red you see that isn't here may come from stale builds. For example, the select spec showing
`doenet-w0145` where `doenet-e0099` is expected means a stale parser `dist`. Rebuild the wasm (pkg
and pkg-test) and run `npm run test:before -w @doenet/doenetml-worker-javascript` first.

## Red on the tip

The integrator no longer re-records a regression to keep the tip clean. These cases fail until
their owner fixes them, or re-records the marker if the change is intended.

| Test or case | Since | Owner | Status | Confirmed |
| --- | --- | --- | --- | --- |
| About 17 docs examples (`reference/rectangle.mdx:144/302/340/497`, `polygon.mdx:150`, `polyline.mdx:99`, `triangle.mdx:87`, `lineSegment.mdx:120/395/429`, `line.mdx:415`, `point.mdx:843`, `circle.mdx:340`, `vector.mdx:144`, `curve.mdx:562/589`, `intersection.mdx:24/153/182`, `cobwebPolyline.mdx:177`, `parsons.mdx:167`, `tally.mdx#ca714701f7`), and 8 PreTeXt parity rows of the same examples: `cells-arity-mismatch` "prop 'text' of `<p>` expects 1 cell(s) but the reference supplies N", where a list prop (`$rect.vertices`) is in a `<p>` and one of its entries is also placed | ed4735a2d / e18c645e8 (CORE-REQUESTS row 181, a short description holding math; bisected natively by stream 3 and confirmed: clean at ed4735a2d^, red at e18c645e8; b122b5438 was a wrong attribution) | stream 16b (row 181) | fixed in 18d47e20a per 16b and the orchestrator (docs 2611 passed); confirm in pass 15, then remove. Latent: an explicit `$q.text` on a `<p>` holding a list reference still mismatches (16b) | 2026-12-23 22:45 |
| Docs `reference/collect.mdx#f97b8f1e44`, `#072c6f0eb2`, `#3bea1b015a`, `collect.mdx:173`, `group.mdx:21`, `repeat.mdx#fa4317cee1`, `#e3cc8ee8b1`, `repeatForSequence.mdx#2171f68d25`, `#786699b151`: a new `cells-unsupported` warning, "this `<p>`'s text is not known…", at a `<p>` holding a collect, a repeat or a list reference (and w0203 at `$quadraticFunctions`) | ed4735a2d / e18c645e8 (row 181; stream 3 bisected group.mdx:21) | stream 16b (row 181); if it outlives 18d47e20a, stream 3 (b122b5438) | recheck in pass 15 | 2026-12-23 22:45 |
| cargo `tests/writable.rs` `census`: the golden set as Context counts 614, expected 601 (613 at first) | 287deee84, df56e4f03 or 6d1fb412c | stream 7 | fixing (stream 7's next push) | 2026-12-23 21:10, b122b5438 |
| cargo `tests/live.rs` `census` (live.rs:309): golden [250, 533, 679, 976], expected golden[1] == 528 (sir.doenet) | to bisect in pass 15, with the writable census | unowned | reported by streams 1, 13, 17, 18, 21 | 2026-12-23 22:40, reported |
| cargo `tests/diagnostics.rs:145` `an_attribute_nothing_reads_is_an_error_and_the_tag_is_made_without_it`: 0 errors, expected 1 (a point now reads hideOffGraphIndicator, the attribute the test uses) | 86c2865bf | stream 12 | routed by stream 10 | 2026-12-23 22:45, reported |
| cargo lib `piecewise_function` cost snapshot: +1 constant cell in every case | after b299e4c11 | to bisect | reported by stream 21 | 2026-12-23 22:40, reported |
| cargo `tests/attribute_expressions.rs` `text_that_is_no_number_stays_an_error`: `<award credit="abc">` loads without an error | likely 62a52ab98 (#3759) | to confirm | reported by stream 7 | 2026-12-23 22:40, reported |
| perf_gate depth-1000: +1 alloc (52955 → 52956), +8 bytes, against fd29be909's counts | after fd29be909 | to bisect | reported by stream 16b | 2026-12-23 22:40, reported |
| `principles/visibility.test.ts` under exam flags, for `copies.md` "a copy of a name in a case…" and both "a copy made as its source's case changes…" cases: "2 branches of a `<conditionalContent>` at once (at most 1)" | fe6d97f42 | stream 21 | owned (after row 176) | 2026-12-23 21:10, b122b5438 |
| `principles/diagnostics.md` "a collect from a case not made is an info that follows the case" and `tags/collect.md` "a graph in a case is collected while the case is shown": `cells-unsupported`, a `<section>` (a `<graph>`) in a branch interface, at the conditional | fe6d97f42 | stream 21 | owned (after row 176) | 2026-12-23 21:10, b122b5438 |
| `principles/choices.md` "a name every branch declares as a list gives the shown list's items to a function…": `cells-unsupported`, "a `<group>` in a branch interface ('z')", at `$$f($cc2.z)` and `<evaluate function="$f" input="$cc2.z"/>` | likely fe6d97f42 or 24ee42182 | stream 21 | routed | 2026-12-23 21:50, a5d609688 |
| `principles/lists.md` LISTS-2.8 "a content tag's name is an error" (e0099 at `type="p"`, `type="section"`, not at `type="content"`) and "a circle in a list of booleans is an error…" (shows `false, truec`, w0203 where e0076 is expected): new cases from main with no cells marker | main merge (49641dca1) | stream 6 | routed | 2026-12-23 21:50, a5d609688 |
| `principles/names.md` "an index into one number, text, boolean or coordinate of a list's entry is an error…" (no error at `$nl[1].value[1]`) and "an entry after a sequence, a nested list or a repeat may read an entry before them…" (`cells-bad-index` at `$s[4]`, `$t[4]`, `$r[4]`: "an index is a number, or a reference to one") | likely 482edbac5 | stream 11 | routed | 2026-12-23 22:30, 9a5cf1fa8 |
| `principles/actions.md` "what is chained to an action runs though the action hid its own case": the refusal is lifted, but each step has `doenet-w0223` ("this `<updateValue>` changes nothing…") with no node | 64be4adfb | stream 4 (stream 9 retired; its note: the cloned `<updateValue>` has no node, and refuse.rs's by-action branch warns w0223 for it) | routed | 2026-12-23 21:10, b122b5438 |
| `principles/answers.md` "before the first submission, a boolean response is a blank, and a boolean made from it is false": the refusal is lifted, but the response shows `false` where ＿ is expected, and its fifth reading is `⟦⟧` | likely 54701d908 or c1494942e | unassigned | to bisect | 2026-12-23 21:10, b122b5438 |
| `principles/copies.md` "a copy of an extend of a list pastes the list…": the arity refusal is lifted, but after step 4 (typeMath) the values typed don't arrive (`b, w` where `b, q` is expected; `1, 2, ＿` where `1, 2 9, 2` is expected) | likely 287deee84 or 43c30ab88 | unassigned | to bisect | 2026-12-23 21:10, b122b5438 |
| `principles/choices.md` "a name after a tag made from a select is its property…": step 1 (load) is "the core planned an element it cannot build (a core bug): a `<math>` that was never parsed" | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 21:10, b122b5438 |
| `principles/choices.md` "with large parameters, a count is rounded up only within their floating point…": `<sequence to="1000+0.3" step="0.1">` is refused ("more than 1000 numbers"), and `$f[1]` is blank | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 21:10, b122b5438 |
| `principles/copies.md` "a copy of a math's value keeps how the math was simplified…": `<math copy="$m.value"/>` is now refused ("a prop that is not one value"), where only `$mc.simplify` was | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 21:10, b122b5438 |
| `principles/runCase.test.ts` (cells) "a whole regular polygon dragged": the self-test expects the drag to throw a `TypeError`, and the drag now runs (`$s.center is [[0,0]], expected "(1,1)"`) | unknown | prototype team | routed | 2026-12-23 21:10, b122b5438 |
| `doenetml-core` `test/bridgeAsView.test.ts` "labels a component by its name": `"the Second"` where `"the second"` is expected. `labelIsName` keeps each word's case (INHERITANCE-1.9, #3621), and the JavaScript core's lowercasing is the divergence #3636. The expectation is the prototype team's to update ([#4042 comment](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-8007326227)) | e5531971b | prototype team | decided (INHERITANCE-1.9) | 2026-12-23 20:30, 900235223 |

## Confirmed fixed in pass 14 (b122b5438, and a5d609688 after the merge)

`choices.md` "a case or option that copies one it is in is a cycle…" loads (d5235e324), and
`copies.md` "a copy of a name in a case is made again…" passes (24ee42182, stream 21).
`inheritance.md` "a function drawn as text…" passes (b06394353, stream 13). 49ea8d781's typed-list count refusal in `lists.md` ×2 and `values.md` is fixed in 24fba700b (stream 11); the cases ran clean in my 22:30 run. The `schema.rs` tick-scale-factor gaps were pruned in 03612f0e8 (stream 19).


These streams' reports pass on a fresh build of b122b5438: clippy (`-D warnings`); the sir.doenet
census; `view.rs` (withheld content, image license); `schema.rs` gaps; `selection_reads.rs` and
`tags/selectFromSequence.md` "fixed read from an input…"; `plan_ctx_grows_deliberately`; the
`focused` reds in `live.rs`, `replay.rs` and `safe_edits.rs` (77350479d); `lists_triage.rs`;
`principles/types.md` "a type in another case…" and the select w0145/e0099 (no drift); the
`references.md` arity mismatch (a2fe4c631, stream 11); the 4 PreTeXt graph-description rows (they
pass now). Not checked by the integrator: `doenetml-core`'s `bridgeAsView.test.ts` (stream 12's
report).

The integrator re-recorded these, as their authors meant: the `choices.md` cases whose
`cells-banned` select extends and copies are now made (ADR 0139, 7d5efee22, at stream 9's
request); `repeats.md` "a type written on a repeat…" and `values.md` "a boolean input compared with
a negated comparison…", where one refusal replaced another; and the new `tags/graph.md` case.

## Regressions a cells marker hides

The integrator re-recorded these markers before this list existed. Each is a regression routed to
its owner. When the fix lands, the marker shows an unexpected pass, or its lines drift, and the
integrator clears them.

| Case | Since | Owner | Status |
| --- | --- | --- | --- |
| `lists.md` "a property after an index into a list operator's results is the result's…" (`cells-path-too-deep` at `$c[2].value`) | fc9420adf | stream 11 | routed |
| `lists.md` "a list operator's results are read as its entries by each kind of parent…" (`cells-arity-mismatch` at `<list type="number">$which</list>`) | 5477df1d0 | stream 11 | routed |
| `lists.md` "in a shuffle, a hidden repeat around an item…" (`cells-arity-mismatch` at a shuffle of a hidden `repeatForSequence`) | likely 5477df1d0 | stream 11 | routed |
| `tags/polygon.md`, `tags/lineSegment.md` "an index from an input reaches…" and `tags/conditionalContent.md` "what is entered in an extend's case…" (shows `( ＿, ＿ )` where ＿ is expected) | likely 7b3196d15 or f63ea24c3 (#3447, #2989) | unassigned | to bisect |
| `lists.md` "what is typed in an entry of a reference to a group holding a collect of inputs…" (`cells-unsupported` at `$al1b`) | surfaced by 9d22872b3; cause is #3868 linking | stream 3 | owned (the marker has no duplicate lines) |

## Cleared in pass 13 (28cae2274)

- `tags/conditionalContent.md`, the two "a condition … beside cases" cases: fixed in db7d188af
  (stream 3).
- `copies.md` "a copy made as its source's case changes…" (both): the `<p>` in a branch interface
  is no longer refused (fe6d97f42); see the visibility row above.
- `values.md` "a reference past a repeat's end among a list's items…": the lands-nowhere lines no
  longer happen.
- `tags/choiceInput.md` "with selectMultiple…": the lands-nowhere lines are dropped (ba5585c85);
  #3695 remains.
- `answers.md` q30 (bedb08078, stream 2) and `tags/repeat.md` "in an award, isResponse…"
  (stream 2): fixed, with the markers re-recorded by stream 2.
- `lists.md` "a point in a list of points keeps its properties" (styleNumber): passes on the tip,
  likely fixed by 1d65cb7fb.
- The cargo `the_core_names_no_type` (c5bc2891b), the two screening records and the editMath
  self-test (6ac681605): pass on the tip.
- The lib fold spec "no operands…" (reported by stream 3): passes on the tip (lib 496/496).

- `properties.md` "a chain after a literal index past the end…": the three "no error at" lines
  are the DIAGNOSTICS-2.7 gap the marker already names (#3075, #4587). Stream 12 recorded them in
  1e34a6074.
- The 582f4b846 styleNumber echo that merge 1da2a25e1 dropped: not needed. Since ADR 0126,
  styleNumber is a prop of every type (streams 12 and 13).
- The 86f2e4378 `types.export.rs` matrix entry that merge 6efcfe7c7 dropped: not needed. `<matrix>`
  declares `splitSymbols` itself (stream 9).

## Decided, not regressions

- `tags/repeat.md` "a value from literal text takes a change": the `cells-request-lands-nowhere`
  warning is deliberate until #3819 lands (stream 4).
- `answers.md` "one value, a tuple, a set…": cells emits no run-time info for a list typed into a
  non-list answer, because its diagnostics are compile-stage (stream 2).
- `properties.md` "a property after an entry of a list or a collect…" and "a chain through an index
  from an input…": since 2d1a5978b, the `doenet-i0054` infos at an index a reader enters are the
  #3949 divergence (ADR 0013), recorded in their markers.
