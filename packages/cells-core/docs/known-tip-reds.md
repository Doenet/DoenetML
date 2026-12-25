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
| `principles/interaction.md` INTERACTION-1.1/1.8 "an entry equal to the value a math input already has ends the following of its prefill": **fails**. After typing 1 into b it shows "[5][5][5] 5", and b keeps following a's prefill | 6daa03187 (a math that is one number reads as that number to the core API). Reverting only `document.ts` and `bridge/properties.ts` makes it pass | stream 6 | routed fix-first | 2026-12-24 13:20, 88b0c9f8b |
| `principles/diagnostics.md` DIAGNOSTICS-2.7 "an index written as a letter names nothing…": **fails**, the error at `$l[x]` is marked at `<p>$l[x]</p>`. Cargo `cells-wasm` `positions::tests::marks_each_diagnostic_at_its_node` fails the same way | 635df9771 (#2982), bisected natively (node 13 → 14) and with cargo | stream 20 | routed fix-first | 2026-12-24 13:20, 88b0c9f8b |
| `references.md` "a repeat made from a reference that can name different written repeats…": native `load()` returns **Unchecked** ("a live cell reads an elided port: the template graph's live walk missed it"), a core invariant; through the bridge it shows `a1, a2` and no error at `<repeat extend="$s1.r1s"/>` | 7d0395158 (#3901), bisected | 16b | routed fix-first | 2026-12-24 13:20, 88b0c9f8b |
| `inheritance.md` "a reference to a named reference is hidden as that reference is…": **does not load** (ExtendTypeMismatch select → group). `repeats.md` "an extend or a copy of an iteration holding one repeat…": e0065 at `<list type="math">`, cells-uncopyable-type at `$gs[2]`. Probably also `references.md` "a group made from a collection…" step 1 shows `1\|1` (needs a step, not bisected) | 50f7f70a7 (#3893), bisected | 50f7f70a7's session | routed fix-first | 2026-12-24 13:20, 88b0c9f8b |
| `choices.md` "a name after a name in the branches…", "a name after a select in each case…" (e0093); "a reference through a selection inside a selection… loads" (cells-banned, e0093); "on a tag, with no else…" (i0055) | 88c98ab3a (#3894), bisected | 16b | routed | 2026-12-24 13:20, 88b0c9f8b |
| `tags/styleDefinition.md` ×2: cells-setting-default info at `markerSize="$s"` | 0a42a5dbf (#3010), bisected | stream 12 | routed | 2026-12-24 13:20, 88b0c9f8b |
| `tags/graph.md` "a grid from references follows them": cells-setting-default info at load | 8089dffa9, bisected | stream 12 | routed | 2026-12-24 10:40, 311301d35 |
| #3840 branch-interface refusals: `choices.md` ×7, `lists.md` "a repeat over an empty list of maths…", `references.md` ×2 | 3b966e1c7 | 16b (fixing) | routed | 2026-12-24 10:40, 311301d35 |
| `choices.md` "on a repeat, an index past what a select of several picks…": doenet-e0071 at `<repeat extend="$s[3].r"/>` | fe9cfaa29, bisected | 16b | routed | 2026-12-24 10:40, 311301d35 |
| `choices.md` "an index after a one-pick select or a conditional reaches into…", `lists.md` "an index after a pick, a case or an iteration holding one component…": doenet-e0095 at `$s[1]`, `$s[2]`, `$t[2]`, `$g[2]` | not bisected (needs steps) | — | open | 2026-12-24 13:20, 88b0c9f8b |
| `diagnostics.md` "a list holding an item in error is a list of its entries…": does not load (`$l5`) | dec8f0434 (#3825), bisected natively | stream 3 | routed fix-first | 2026-12-24 10:40, 311301d35 |
| `diagnostics.md` "an index past the picks…": cells-no-entry "$s makes 2 picks" at `$s[3]` | 447bf29b4 (stream 10; e74aa92f4 fixed the one-pick case) | stream 10 | routed | 2026-12-24 13:20, 88b0c9f8b |
| `repeats.md` "an empty group in for is no item…": doenet-e0093 "the `<else>` of `d` has several components named `P`" | 218490493 (#3825), bisected | stream 3 | routed fix-first | 2026-12-24 10:40, 311301d35 |
| `names.md` "an input bound to an index that names nothing in a value…": cells-no-entry at `$tt[1][3]`, `$ml[1][3]`; step 1 "no renderer action _error.updateRawValue" | 3a312d41d or e74aa92f4 (not bisected) | stream 10 | open | 2026-12-24 13:20, 88b0c9f8b |
| `lists.md` "an entry of a list whose value is a list is one coordinate of a point…": after a drag shows `( NaN, 9 )` | not bisected (needs a drag); #2989 commits 115ede24a and 67e5cd32e in range | — | open | 2026-12-24 13:20, 88b0c9f8b |
| `principles/actions.md` "what is chained to an action runs though the action hid its own case": w0223 with no node | 64be4adfb (stream 9, retired) | stream 10 (reassigned) | routed | 2026-12-24 10:40, 311301d35 |
| `lists.md` "a collect of values…" (no warning at $cm) | — | stream 11 (#3847) | owned | 2026-12-24 10:40, 311301d35 |
| docs `reference/polygon.mdx#819587e7bd` expectation: cells-unsupported "a collect read as points" | e944f2afe | stream 11 | routed | 2026-12-24 10:40, 311301d35 |

## Pass 20 (88b0c9f8b)

Confirmed fixed since pass 19: saving.md ×2 (d676c7607), template_graph (863aed328), lists_triage select of one (39537c1bc), the sampleMultivariate core bug (dfb89e93f), number.md (30c1f8d41), the one-pick cases of "$s makes 1 pick" (e74aa92f4), w0203 in brackets (intended, #4768), lists.md property after an index (intended, re-recorded by stream 1). Cleared 13 stale markers, 13 PreTeXt records, 1 docs known failure and 10 docs expectation records. Cargo 2040/1 (positions.rs, 635df9771). Bisects were native, between 311301d35 and 88b0c9f8b.

## Pass 19 (311301d35)

Confirmed fixed: the 35ac167b6 panic (036871419), LISTS-2.11 (dec8f0434), the sampler panic (65d88e1d7), atom/ion (f39d6f300), core_names_no_type (cf111689b), the list writes (d6f300c6a), values aspectRatio, attractTo in a case (e6699f987), the writable census. Cleared 24 stale markers and 1 PreTeXt record (list.mdx#97592105dc). Re-recorded the perf counts: refs load_allocs and load_bytes went down. Cargo 2006/1 (template_graph). Docs 5030/5030. Bisects were native (zz_multi probe) between 69036b141 and 311301d35.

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
