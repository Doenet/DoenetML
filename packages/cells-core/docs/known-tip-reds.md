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
| `doenetml-core` `test/bridgeAsView.test.ts` "labels a component by its name": `"the Second"` where `"the second"` is expected. `labelIsName` keeps each word's case (INHERITANCE-1.9, #3621), and the JavaScript core's lowercasing is the divergence #3636. The expectation is the prototype team's to update ([#4042 comment](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-8007326227)) | e5531971b | prototype team | decided (INHERITANCE-1.9) | 2026-12-23 20:30, 900235223 |
| `principles/copies.md` "a copy of a name in a case is made again from that case after a reload": the refusal is lifted, but after step 1 (typeMath) it shows `m: [7] m: [7]`, expected `m: [1] m: [7]` | fe6d97f42 | stream 21 | routed | 2026-12-23 18:50, 28cae2274 |
| `principles/visibility.test.ts` under exam flags, for `copies.md` "a copy of a name in a case…" and both "a copy made as its source's case changes…" cases: "2 branches of a `<conditionalContent>` at once (at most 1)" | fe6d97f42 | stream 21 | routed | 2026-12-23 18:50, 28cae2274 |
| `principles/diagnostics.md` "a collect from a case not made is an info that follows the case" and `tags/collect.md` "a graph in a case is collected while the case is shown": `cells-unsupported`, a `<section>` (a `<graph>`) in a branch interface, at the conditional | fe6d97f42 | stream 21 | routed | 2026-12-23 18:50, 28cae2274 |
| `principles/lists.md` "a collect of values is read as its entries by each kind of parent", "hidden content between an entry and its list…" and `principles/values.md` "a list of two repeats keeps each iteration's display settings": `cells-unsupported`, "a `<repeat>`, `<collect>` or `<sequence>` whose count a value gives beside other items of a typed `<list>`…" | 49ea8d781 (#4176) | stream 11 | routed | 2026-12-23 18:50, 28cae2274 |
| `principles/references.md` "names in a list are reached through an extend of a group holding it…": `cells-arity-mismatch` at `<list name="ne" extend="$nl"/>` ("expects 1 cell(s) but the reference supplies 33") | 49ea8d781 (#4176) | stream 11 | routed | 2026-12-23 18:50, 28cae2274 |
| `principles/actions.md` "what is chained to an action runs though the action hid its own case": the refusal is lifted, but each step has `doenet-w0223` ("this `<updateValue>` changes nothing…") with no node | 64be4adfb | stream 4 (stream 9 retired; its note: the cloned `<updateValue>` has no node, and refuse.rs's by-action branch warns w0223 for it) | routed | 2026-12-23 18:50, 28cae2274 |
| `principles/choices.md` "a case or option that copies one it is in is a cycle, an error, and the rest loads": does not load (wasm "memory access out of bounds"; natively a stack overflow) | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 18:50, 28cae2274 |
| `principles/choices.md` "a name after a tag made from a select is its property…": step 1 (load) is "the core planned an element it cannot build (a core bug): a `<math>` that was never parsed" | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 18:50, 28cae2274 |
| `principles/choices.md` "with large parameters, a count is rounded up only within their floating point…": `<sequence to="1000+0.3" step="0.1">` is refused ("more than 1000 numbers"), and `$f[1]` is blank | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 18:50, 28cae2274 |
| `principles/copies.md` "a copy of a math's value keeps how the math was simplified…": `<math copy="$m.value"/>` is now refused ("a prop that is not one value"), where only `$mc.simplify` was | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 18:50, 28cae2274 |
| `principles/inheritance.md` "a function drawn as text is in its paragraph's text color…": `e` renders in `#D4042D`, expected black | between d24e284c9 and 96b477036 (candidates 1d65cb7fb, 7a3e384d8) | stream 13 (styles) | routed | 2026-12-23 18:50, 28cae2274 |
| `principles/runCase.test.ts` (cells) "a whole regular polygon dragged": the self-test expects the drag to throw a `TypeError`, and the drag now runs (`$s.center is [[0,0]], expected "(1,1)"`) | unknown | prototype team | routed | 2026-12-23 18:50, 28cae2274 |
| `pretext/pretextParity.test.ts`: `guides/check-accessibility.mdx#c7c4ee333c`, `reference/abs.mdx#538eac7456`, `reference/choiceInput.mdx#bec8664973`, `reference/conditionalContent.mdx#7f6f16dcb7`: the graph placeholder's description renders its math as `x^2`, or a blank, or nothing, where the current core gives `x²` and `＿` | 1ac0ff163 (#2952) | session …4mB6Ty5r1jsQFLFz7 | routed | 2026-12-23 18:50, 28cae2274 |

## Reported by streams, to confirm in pass 14

Several streams report these on fresh builds of the tip. The integrator lists them now, and pass 14
confirms, bisects and routes them.

| Test or case | Likely since | Reported by | Status |
| --- | --- | --- | --- |
| clippy `redundant_guards` at `program/vector.rs:2533` (`Some(f) if f == 0.0`) | eea3f088f | streams 3, 9 | likely fixed in 67a229cc0 |
| `tests/writable.rs` `census`: sir.doenet Context 2797 vs 2787 (and writable 893 vs ≤ 890) | eea3f088f (a math input follows its prefill) | streams 1, 2, 4, 9, 13, 19, 21 | re-recorded in ddb342f9f, per stream 7 |
| `tests/writable.rs` `census`: the golden set counts 613 to 615 vs 601 | 287deee84, df56e4f03 or 6d1fb412c | streams 2, 7 | stream 7's next push, per stream 4 |
| `tests/view.rs` `a_reference_into_withheld_content_is_withheld` (`$h.title` of a withheld hint drawn as a text) and `an_image_sends_its_author_and_license` (licenses `[]`) | e06cf8a12 | streams 2, 7, 11, 13, 19, 20, 21 | to route |
| `tests/schema.rs` `every_gap_from_the_current_core_is_listed`: `line.variables` and `point.value` are no gaps any more | others' work on the tip | streams 2, 13, 21 | to prune (`SCHEMA_GAPS_PRUNE=1`) |
| `tests/selection_reads.rs` `a_value_drawn_with_fixed_written_takes_a_write_while_it_is_false` (`["5","6","1, 7"]` vs `["5","8","1, 7"]`) | unknown | streams 2, 13, 19, 20 | to bisect |
| lib `components::tests::plan_ctx_grows_deliberately` (`PlanCtx` has 161 methods, 160 recorded) | 6e5618050 or 84b7216b7 | streams 13, 18 | to route |
| `tests/live.rs` `pruning_saves_the_same_state`, `tests/replay.rs` `a_session_saved_and_restored_ends_where_it_left_off`, `tests/safe_edits.rs` `every_edit_called_safe_restores_every_students_work` (`booleanInput.focused`) | ab2a51fee (the `focused` prop) | streams 4, 13, 19 | to route (stream 17) |
| `tests/lists_triage.rs` `a_plain_math_input_bound_to_a_list_is_bound_to_a_blank` (shows `1, 2`, expected `＿`) | unknown (input work) | stream 19 | to bisect |
| `doenetml-core` `test/bridgeAsView.test.ts` "labels a component by its name" (`the Second` vs `the second`) | unknown | stream 12 | to bisect |
| `tags/selectFromSequence.md` "fixed read from an input refuses a write while true and takes one while false": w0203, shows `[]` where `[6]` is expected | the case came with main (125f329fc) or #4641 | stream 3 | to classify |
| `principles/types.md` "a type in another case is applied, with a warning"; lib `select::spec` and `tags/select.md` "a type that names no type…" (w0145 vs e0099) on fresh builds | unknown | orchestrator, stream 11 | to confirm (it passed here at 00af945df) |
| docs `collect.mdx#f6d58b6179` drift | addChildren (stream 1's #3013 work) | orchestrator | to confirm |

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
