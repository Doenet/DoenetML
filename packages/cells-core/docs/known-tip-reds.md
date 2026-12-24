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
| `doenetml-core` `test/bridgeAsView.test.ts` "draws a slope field and a vector field from their function's formula (ADR 0092)": the test expects `domain: null`; the core now sends a 2-input field's domain per input, as JS does (the core is right) | 68a63082a (row 194) | prototype team / stream 6 (diff sent to the orchestrator by stream 20) | test update pending | 2026-12-24 05:10, reported |
| PreTeXt parity (`pretext/pretextParity.test.ts`): about 140 rows (curve ×16, slopeField ×10, vectorField ×9, label, angle, stickyGroup, regionBetweenCurves, piecewiseFunction…). The API export now draws the graph as PreFigure, and the JS core's export has an empty diagram; in 12 rows the JS export throws "Cannot read properties of undefined (reading 'componentType')" | 0eb196d54 (#2925, #2952, a cells-core graph exports as PreFigure through the shared converter); its session has ended | orchestrator to reassign (record in knownDifferences, or change the oracle) | routed | 2026-12-24 05:10, 80b296f89 |
| `principles/types.md:502` "a missing response has the type of its entry: a missing text can't make a boolean" (shows `false` where `⟦e0065⟧`) | — | stream 7 | owned | 2026-12-24 05:10, 80b296f89 |
| PreTeXt `reference/matrixInput.mdx` ×5 (#07766e8306, #07c712bb6b, #0be613f7cd, #8b37f16103, #9d1b060727): "The document is not loaded". Natively the load ends in an `Unchecked` core error: "A.expr needs (anonymous slot 9), which has no cell: the live slots are not closed under what they need" (a matrix input with `<label>Matrix <m>A</m></label>`) | 359464370 (#4267, an `<m>` read as its math), bisected natively | stream 13 | routed | 2026-12-24 05:10, 80b296f89 |
| PreTeXt `reference/endpoint.mdx#160f71a404`: `<c>coords</c> = <m>＿</m>` where `\left( -2, 4 \right)` is expected | likely 0d3a4205c (an endpoint's numDimensions) | stream 12 | routed | 2026-12-24 05:10, 80b296f89 |
| `principles/interaction.md` "a list input bound to a list of references, a mix…" (step 4 typing `1, 2` into `$P.xs` writes `$a`, `$b`), "a list holding a conditional…", "a list holding a select of two…", "a list with components written in it that show nothing…", "a list holding a select whose numToSelect is a reference…", "a select made with copy of a one-pick select…", "a list input bound to a list of a sequence or of a collect…" (`_error.updateRawValue`, `cells-bad-math`, arity 32) | likely 42bc8c086 (#3610, a list input bound by its content writes its list whole; retired these cases' markers) | stream 4 | routed | 2026-12-24 05:10, 80b296f89 |
| `principles/choices.md` "on a tag, with no else, a name is missing while no case is shown…" and "a name that is an integer in one case and a number in another…": a new `doenet-i0055` info at `<number extend="$x"/>` | 11f2d21a0 (VALUES-1.2, #3075) | stream 10 | routed (spec or marker for the new info) | 2026-12-24 05:10, 80b296f89 |
| `principles/copies.md` both "a copy made as its source's case changes…": refused, "a copy of a name every case of a `<conditionalContent>` writes, written in a case of another" (shows `⟦⟧`) | 7ee91f3e2 (#3840) | stream 21 | routed | 2026-12-24 05:10, 80b296f89 |
| `principles/lists.md` "a collect of values is read as its entries…" and `names.md` "names in a copy of a list…": `cells-unsupported` "this `<p>`'s text is not known" at a `<p>` wrapping a collect or a copy. Same diagnostics natively at 50b7faa44 and bab6e2d25, so the change is in the wasm/API path | unbisected (JS level) | integrator | to bisect | 2026-12-24 05:10, 80b296f89 |
| `tags/lineSegment.md` "a drag writes back a vertical slope as Infinity…": after step 6 (drag) `$L` is `[-4]`, expected 4 | likely 5e8bafec9 (#4062, a whole drag) | stream 18 | routed | 2026-12-24 05:10, 80b296f89 |
| cargo `tests/text_in_tick.rs` `bare_text_is_numbers_when_every_piece_is_one` | — | stream 18 (stream 6 bisecting) | owned | 2026-12-24 05:10, 80b296f89 |
| `principles/choices.md` "a name every branch declares as a list gives the shown list's items to a function…": `cells-unsupported`, "a `<group>` in a branch interface ('z')", at `$$f($cc2.z)` and `<evaluate function="$f" input="$cc2.z"/>` | likely fe6d97f42 or 24ee42182 | stream 21 | routed | 2026-12-23 21:50, a5d609688 |
| `principles/actions.md` "what is chained to an action runs though the action hid its own case": the refusal is lifted, but each step has `doenet-w0223` ("this `<updateValue>` changes nothing…") with no node | 64be4adfb | stream 4 (stream 9 retired; its note: the cloned `<updateValue>` has no node, and refuse.rs's by-action branch warns w0223 for it) | routed | 2026-12-23 21:10, b122b5438 |
| `principles/answers.md` "before the first submission, a boolean response is a blank, and a boolean made from it is false": the refusal is lifted, but the response shows `false` where ＿ is expected, and its fifth reading is `⟦⟧` | likely 54701d908 or c1494942e | unassigned | to bisect | 2026-12-23 21:10, b122b5438 |
| `principles/copies.md` "a copy of an extend of a list pastes the list…": the arity refusal is lifted, but after step 4 (typeMath) the values typed don't arrive (`b, w` where `b, q` is expected; `1, 2, ＿` where `1, 2 9, 2` is expected) | likely 287deee84 or 43c30ab88 | unassigned | to bisect | 2026-12-23 21:10, b122b5438 |
| `principles/choices.md` "a name after a tag made from a select is its property…": step 1 (load) is "the core planned an element it cannot build (a core bug): a `<math>` that was never parsed" | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 21:10, b122b5438 |
| `principles/choices.md` "with large parameters, a count is rounded up only within their floating point…": `<sequence to="1000+0.3" step="0.1">` is refused ("more than 1000 numbers"), and `$f[1]` is blank | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 21:10, b122b5438 |
| `principles/copies.md` "a copy of a math's value keeps how the math was simplified…": `<math copy="$m.value"/>` is now refused ("a prop that is not one value"), where only `$mc.simplify` was | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 21:10, b122b5438 |
| `doenetml-core` `test/bridgeAsView.test.ts` "labels a component by its name": `"the Second"` where `"the second"` is expected. `labelIsName` keeps each word's case (INHERITANCE-1.9, #3621), and the JavaScript core's lowercasing is the divergence #3636. The expectation is the prototype team's to update ([#4042 comment](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-8007326227)) | e5531971b | prototype team | decided (INHERITANCE-1.9) | 2026-12-23 20:30, 900235223 |

## Pass 17 (80b296f89)

The main merge 6deb14b4e resolved `docs/principles/lists.md`, `tags/function.md` and `tags/wrapNumberPeriodic.md` by taking main's cells markers, which dropped this branch's marker updates (110 cases in lists.md). Restored them from 6deb14b4e^1 where the merge left main's marker, kept main's specs, and re-recorded only the 19 cases whose specs main changed. runCase polygon passes (ec0470c5e). Cargo 1926/1 (text_in_tick). Docs 5059/5059. Parity lock: answers.md:465's #3960 difference moved from dom:p to dom:document and dom:number (the core's diagnostics are unchanged natively), recorded; tally.mdx:160 gone.

## Confirmed fixed in pass 16 (bab6e2d25)

Cargo 1914 passed: the writable and live census pass (a98a330a1). Docs on cells 5060/5060, perf within every limit, doenetml-core vitest 270/270. Fixed: the input family on fixLocation (points), mathInput extend NaN (70a1f87fe), stream 11's 167269889 family (0ac4a1a8e), properties.md vector (bb7f50bcf), names.md `$nl`/`$s[4]`, visibility ×3 (7ee91f3e2, 8f986e93a). 8 stale markers and 3 PreTeXt differences removed.

## Confirmed fixed in pass 15 (f643ab698)

Docs examples on cells: 5062 passed, none failed, so the row-181 arity family and the "this `<p>`'s text is not known" warnings are gone (18d47e20a). Cargo `live.rs` `census`, `diagnostics.rs:145`, the `piecewise_function` snapshot and `attribute_expressions.rs` pass; perf is within every limit. `lists.md` LISTS-2.8 ×2 pass (cd8e497aa); `diagnostics.md` and `tags/collect.md`, branch-interface sections, pass (stream 21). 15 PreTeXt known differences now match and are removed.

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
