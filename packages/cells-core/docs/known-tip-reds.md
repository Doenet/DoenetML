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
| `principles/choices.md` "an extend of an iteration holding a name the branches declare…": the core **panics** at load (`dast/mod.rs:416`, index 4294967295 out of bounds, a NONE node) | 35ac167b6 (#3840, a name every case declares as a collection is copied case by case), bisected natively | orchestrator (#3840 author) | routed | 2026-12-24 07:40, 69036b141 |
| #3840 branch-interface refusals: `choices.md` ×6 ("a select of several maths and a list of maths are alike", "a repeat of maths and a select of several…", "a list made from, or holding, a name a repeat declares…", "a list made from a name the branches declare…", "with no else, a list made from a name in the case…", "a name every branch declares as a list…"), `lists.md` "a repeat over an empty list of maths…", `references.md` "a tag of each kind of collection…": new `cells-unsupported` "a <select>/<repeat>/<group> in a branch interface" | 3b966e1c7 (bisected on the select case), with 35ac167b6, acc75ba98 (#3840, ADR 0143) | orchestrator (#3840 author) | routed | 2026-12-24 07:40, 69036b141 |
| `choices.md` "collections named in branches whose items differ in type…" step 10 shows "1, 11" where "1, 1 ⟦⟧"; "an index after a conditional whose else is written with copy…" now `cells-no-entry` "$<math> has no entries" | likely #3840 (3b966e1c7) or #4584 (8ec568e41), unbisected | orchestrator / stream 2 | routed | 2026-12-24 07:40, 69036b141 |
| `references.md` "an atom or an ion in a math…": `doenet-w0203` "$a is a <atom>, which has no value a <math> can read" where `cells-no-default-prop` was | aaa37dc57 (#4513, a component with no value in a number or math is a blank with a warning), bisected natively | stream 3 | routed (may be intended: re-record if so) | 2026-12-24 07:40, 69036b141 |
| `tags/number.md` "a blank in a math written in a number that an input writes to…" shows "＿|＿[]" where "＿|＿ [2 + ＿]"; `repeats.md` "an extend or a copy of an iteration…" step 3 shows NaN where ＿ | likely aaa37dc57 (#4513) or 4ee4de902 (#4584), unbisected | stream 3 / stream 2 | routed | 2026-12-24 07:40, 69036b141 |
| `lists.md` "a property after an index into a list operator's results…": new `cells-path-too-deep` at node 123 and `cells-unknown-prop` "$ev.number" | 5ca68664a (ADR 0117 amended, a module's list attribute is a capped list), bisected natively | stream 1 | routed | 2026-12-24 07:40, 69036b141 |
| `references.md` "a group made from a collection, by extend, copy or copyWithState…": `cells-uncopyable-type` at `<group extend="$s[1].r"/>` where `cells-unsupported` was; "a math made from an iteration, a group…": e0065 "cannot extend a <group>… as a <math>" (wasm path only) | likely 01b955a33 (#3015, a bare reference to a group across a repeat copies it) | stream 2 | routed | 2026-12-24 07:40, 69036b141 |
| `diagnostics.md` "an index past the iterations or picks…": `cells-ambiguous-iteration` at `$g[3]` and no error at `$gs[4]` (repeats.md); `lists.md` index family (stream 18's 13) | #4584 (4ee4de902, 8ec568e41) | stream 2, stream 18 | routed | 2026-12-24 07:40, 69036b141 |
| `actions.md` "a write to a list with an entry from a fixed component…" (typing 1 gives "11 2 5 5 3", w0223 info on click); `diagnostics.md` "a list write refused by a fixed…" step 5 shows "5 2" | likely 6c4cb4917 / e7b7d4c9c (#4106, list input writes) | stream 4 | routed | 2026-12-24 07:40, 69036b141 |
| `principles/values.md` "an image's aspectRatio not written is a blank…" | — | bridge (#4555) | owned | 2026-12-24 07:40, 69036b141 |
| `principles/lists.md` "a collect of values is read as its entries…" and `names.md` "names in a copy of a list…": `cells-unsupported` "this `<p>`'s text is not known" at a `<p>` wrapping a collect or a copy. Same diagnostics natively at 50b7faa44 and bab6e2d25, so the change is in the wasm/API path | unbisected (JS level) | integrator | to bisect | 2026-12-24 05:10, 80b296f89 |
| `principles/actions.md` "what is chained to an action runs though the action hid its own case": the refusal is lifted, but each step has `doenet-w0223` ("this `<updateValue>` changes nothing…") with no node | 64be4adfb | stream 4 (stream 9 retired; its note: the cloned `<updateValue>` has no node, and refuse.rs's by-action branch warns w0223 for it) | routed | 2026-12-23 21:10, b122b5438 |

## Pass 18 (69036b141)

Fixed since pass 17 and confirmed: types.md missing response (19594c74c), text_in_tick (2f4b47652), matrixInput PreTeXt ×5 (52a374154), endpoint (81b86276d), copies ×2 (2d2992ce9), lineSegment drag (36dfc5e8b), live census (0e8d4d399), text_pieces (fa0902779), view chart (53c25f74c), both bridgeAsView rows (doenetml-core 270/270), the PreFigure PreTeXt rows, and stream 7's item (d) cases. Cleared 15 stale markers, 9 PreTeXt records now the same (attractTo ×3 from 2988f48e9, derivative ×6 from 59ceb8c2b), and pruned schema-gaps.txt (attractTo attributes). Cargo 1968/1 before the prune, 0 after. Docs 5034/5034. Parity lock: 0 new, 0 gone. Perf within every limit.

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
