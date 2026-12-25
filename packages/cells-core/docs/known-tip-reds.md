# Known reds on the tip of `claude/cells-exit`

The integrator (stream 14) keeps this list. It has one line for each test or case that is red on
the current tip, and one for each regression that a cells marker hides. The integrator updates it
every hourly pass, and when a stream reports a fix. Before you push, check your red against this
list. A red listed here is not yours to chase.

**Status** is one of: _routed_ (sent to the owner, no reply yet), _owned_ (the owner has taken it),
_fixing_ (a fix is in progress), _fixed in `sha`_ (fixed, to be confirmed on the next pass) or
_decided_ (an accepted divergence, with its reference).

**Owner** is a stream's number. Since 15:45 UTC on 2026-12-24 a number means the fresh stream of that
number, not the retired session that had it.

**Confirmed** is the time (UTC) and tip of the last integrator pass that saw the red.

A red you see that isn't here may come from stale builds. For example, the select spec showing
`doenet-w0145` where `doenet-e0099` is expected means a stale parser `dist`. Rebuild the wasm (pkg
and pkg-test) and run `npm run test:before -w @doenet/doenetml-worker-javascript` first.

## Red on the tip

The integrator no longer re-records a regression to keep the tip clean. These cases fail until
their owner fixes them, or re-records the marker if the change is intended.

| Test or case | Since | Owner | Status | Confirmed |
| --- | --- | --- | --- | --- |
| `cells-bench` `long_session`, `symbolic_drags`: engine_after_load 4 for the recorded 3 | 4759de6ee | stream 1 | owned | 2026-12-25 09:26, 39389c647 |
| `tests/state.rs`, `a_coordinate_that_is_no_number_comes_back_as_its_math`: writing `b+1` to a point's `x` is refused | f78d084f8, bisected | the actions stream | routed | 2026-12-25 09:35, 39389c647 |
| math.md, "a setting that isn't a number, with no other, rounds by default with a warning": it isn't rounded | f78d084f8, bisected | the actions stream | routed | 2026-12-25 09:26, 39389c647 |
| `tests/choice.rs`, `a_list_of_numbers_written_whole_holds_numbers` | 7483f879c changes the test to the new behavior | | fixed in `7483f879c` | 2026-12-25 09:35, 39389c647 |
| answers.md, two marker drifts: "a tuple of tuples, and a set or a tuple written in LaTeX…" and "a math with a comma in an award is an error…", an expected info missing at the later typeMath steps | between efe0dc05e and c57a952cb (#4484) | stream 2b | owned | 2026-12-25 09:26, 39389c647 |
| actions.md, two marker drifts (#4105): an unexpected doenet-w0223 | probably settled by 7483f879c | | to be confirmed | 2026-12-25 09:26, 39389c647 |
| Docs record `updateValue.mdx#09a5dd05d3` | | stream 4 | owned | 2026-12-25 09:35, 39389c647 |
| `packages/doenetml-worker` `worker.test.ts`, "records a matching's check work": the event a host gets holds a wrong response, for every matching and on main too. The test passed before by chance | the bridge sends a math's id | stream 2b | owned | 2026-12-25 09:50, 39389c647 |
| Perf gate, `load_allocs`: 1 more for each element on breadth, depth and poly, 2 on coords and refs. 208d7d587's counts don't include it | a6c3a909c, bisected | stream 12 | routed | 2026-12-25 09:10, efe0dc05e |
| `wasm-memory.mjs --session --check`: 154 pages, ceiling 138. Fragmentation, not a leak: 1,000 loads level off at 150 on efe0dc05e | 013cf0988, bisected | stream 12 | 6ac180465, to be confirmed | 2026-12-25 09:58, 39389c647 |
| A debug build stops on `<odeSystem hideInitialCondition="$text">` (listed in `tests/pruned_view.rs`) | the assert that a value has its prop's type | stream 1 | owned | 2026-12-25 08:20, c57a952cb |

**The viewer loads pruned, the spec runner unpruned.** Stream 19's comparison of the two on 39389c647, at the load and after each step and reload: 9 cases and docs examples differ. 6 are html id hashes, 1 is the comparison's own (it reads a value the pruned document leaves out), and 2 are a hand-graded answer whose button stayed submitted after an edit in the viewer, a real fault fixed in a53fa3e1b.

**Checks added since pass 26,** each in every pass: a load of every case and docs example in a debug build; the cases on a wasm with debug asserts and overflow checks; `wasm-memory.mjs --session --check`; the everyday sweep (`tests/everyday.rs`); the events a host receives, compared with the JavaScript core's.

## Pass 28 (39389c647)

The reds are above. Cargo has 3 failures, all listed; fmt and clippy clean; cells cases 5473 with no unmarked failure and 5 drifts; docs examples 4983/4983 with 1 drift; PreTeXt 1838/1838; i18n 2471/2471; doenetml-core 274/274; the rest of `src/test/principles` passes; parity lock 62 documents, 0 new differences (2 "CI only" records don't show here, and stay). Debug loads: 7,560 documents, no panic. With debug asserts and overflow checks: 5473 passed, nothing stopped.

Everyday sweep, seed 1225, 120 s: 206,207 documents, no panic, 88 refused whole (3 kinds) and 1,084 with a `cells-internal` (5 kinds). The three kinds of a copied container holding an answer's extend are with stream 17, the rest with stream 1.

Events a host receives, 29 documents: 22 differ from the JavaScript core's. The scores agree. A matching, a `selectMultiple` choice and a lone list input lose the response; a slider, a matching, a card sort and a pretzel send nothing while the reader works. With stream 2b.

## Pass 27 (efe0dc05e)

Cargo 2580/0, fmt and clippy clean; cells cases 5473 and JS cases 5473, no drift; docs examples 4987/4987, 3 records cleared; PreTeXt 1838/1838; i18n 2470; doenetml-core 271; the rest of `src/test/principles` 8859 passed; parity lock 2 differences, both records removed in pass 26 by mistake and restored. Debug loads: 1 of 7,560 panicked, references.md:4428, fixed in d312115da. `tests/pruned_view.rs` now fails on a load that panics, where it was skipped.

## Pass 26 (a24856576, the next checkpoint's cut)

Cargo 2519/0 in the `wasm-release` profile, `tests/pruned_view.rs` included, fmt and clippy clean; cells cases 5473 with no unmarked failure and 2 drifts; docs examples 4990/4990 with 3 drifts; PreTeXt 1838/1838; i18n 2470/2470; doenetml-core 271/271; the rest of `src/test/principles` 8858 passed, 1 failed (above); parity lock 2 new differences (above) and 9 records gone: 2 "CI only" ones, kept, and a chart's 7, whose last 2 lines are removed. JS cases 5473/5473 on 51b0534ed, an ancestor by 8 commits. No known failure hides a stop of the core. The wasm is 8799 kB, 2457 kB at brotli 11.

Drifts, all settled on the tip: a `<math>` made from an atom or an ion was an empty error box with no reason given, and since 120026f75 has its `doenet-e0065` (#4654, checked against its parent); a sort of a shuffle has the shuffle's error at its own tag; the docs examples of constrainTo, sign and p pass.

Fixed since pass 25: the valueless test (updated); a chart's border (89d92a3fe); an edit replaced from elsewhere (#4434, 9780613e2 and 6b9ac88d4), checked on both cores with math and text inputs through reloads.

## Pass 25 (a334e65c8)

Cargo 2441/1 (above) in the `wasm-release` profile, fmt and clippy clean; cells cases 5473 with no unmarked failure and 5 drifts; JS cases 5473/5473; docs examples 5002/5002 with 7 drifts, cleared since; PreTeXt 1838/1838 once 2 records were removed; i18n 2470/2470; doenetml-core 270/271 (a triangle's new `vertexIndicesDraggable`, in the test since); parity lock 5 new differences (above) and the same 2 "CI only" records gone, kept. Perf gate: counts red (above), every time and budget within its limit. No known failure hides a stop of the core.

This is the first pass to run every file in `src/test/principles`, not only `cases.test.ts`: 8856 passed, 2 failed, both in visibility.test.ts (#3307), whose rule f35b72692 changed since.

Two drifts were regressions or a new form of a gap, fixed before the pass ended: `<isBlank>` of a boolean, true from 4feee043d (54499ef45), and an index into an iteration that holds a list from the branches, which passes on 76194e3a5. The other three were markers with failures that no longer happen, cleared.

Fixed since pass 24: "a line in text" ×2 in doenetml-core (the test was updated); the symbolic and symrepeat growth of 4be12d429 (858b580ed); the panic at load of a boolean answer whose award reads another input, from 54701d908 (25d74fe9b); a drag of a copyWithState in an added iteration is kept at a reload (#3800, 4e0148fb9).

## Pass 24 (01c91c9d2)

The first pass on Rust 1.97.1 (aaf85a2ec), and the first whose native suite runs in the shipped wasm's profile (`wasm-release`, link-time optimization off). rustc 1.97.0 compiled a comparison of nested Options wrongly: see `rustc-1.97.0-miscompile.md`. Rebuild any wasm made with it.

Cargo 2364/1 (the template graph's record, updated in ded08ecef; it passes on 9da0a79ba), fmt and clippy clean; cells cases 5473 with no unmarked failure and 5 drifts, all cleared or fixed; JS cases 5473/5473; docs examples 5008/5008 with 5 drifts, already cleared in 6dd377866; PreTeXt 1838/1838 once 8 records were removed; doenetml-core 269/271 (above); i18n 2470/2470; parity lock no new difference, and the same 2 "CI only" records gone, kept. Perf gate: counts red (above), every time and budget within its limit, over 4 of the 5 rounds. No known failure of a case or a docs example hides a stop of the core.

Fixed since pass 23: the stop of the core for a `<list>` of a `<repeat>` over a collect of math inputs (cef78768); a number list of a `<repeat>`, NaN before (row 3), and a `<math>` holding one, now the blank with `doenet-w0203`; one allocation for each element from 6d7792856, three from f6a37a536, and 96 peak bytes from 91501c453; the period in the error box of `<copy>` (paginator); `<sort extend="$r"/>` with no error (fb3eca690, after this pass). Cleared: 3 markers of #3808 and 8 PreTeXt records; one marker of actions.md updated, where an extend of a list of maths takes a change now.

## Pass 23 (0252ec6d9, then db2caa680)

On db2caa680: cargo 2270/0, fmt and clippy clean; cells cases 5473 with no unmarked failure and 4 drifts, all explained below; docs examples 5012/5012; PreTeXt 1838/1838; doenetml-core 270/271; i18n 2465/2465 (one test passed its 5 s limit while the machine was loaded, and passes alone); parity lock 1 new difference (above) and 2 recorded ones gone, both "CI only" records, kept. JS cases 5473/5473 on 0252ec6d9.

The save and reload at the end of every case and docs example gives the same document, with no marked exception. Reloads in the middle of a case still lose or change work in two marked cases (exit criterion 4): copies.md "a copyWithState in an iteration starts from the value when the iteration is made" (#3800, a drag is lost) and mathInput.md "an edit whose value changes from elsewhere is gone…" (#4434).

Fixed since pass 22: the per-element allocation of 0ca15e0c7 (81b3fc330); false `doenet-i0064` on `<sampleRandomNumbers>` in brackets, from 9a9da7d1e (bbab62b73); the hidden rows of vector, polygon, lineSegment (55a0d5f01) and lists "a property after an index into a list operator's results…"; the matrix input read in a math, from be5a4d152 (d9263caea, after db2caa680: the doenetml-core failure above); `convertBoolean` of a relation or logic as an error, from 6d7792856 (1ec0aa058, after db2caa680: two of the drifts). The other two drifts, in lists.md: the select in a list's marker, updated in e1c8df1f7; and an info where a list may pass a point's coordinates, new in 6d7792856, to be marked or fixed by its author. Cleared: 1 docs known failure (subsetOfReals) and 4 stale lines of select.mdx#62d04124cb.

## Pass 22 (f0130d572, then f990f6e0f)

Cargo 2120/0, fmt and clippy clean, docs examples 5014/5014, cells cases with no unmarked failure and 2 drifts, all on f990f6e0f; doenetml-core 271/271, JS cases 5473/5473 and the parity lock on f0130d572 (1 new difference, the `doenet-e0101` row, recorded since in ee5def8f1). PreTeXt 1837/1838: `concepts/references.mdx#30d80f2a14` is the same now, its records removed in a28c0135d. Perf: the counts row above; no time limit was passed in both of two runs.

Confirmed fixed since pass 21: interaction "an entry equal to the value…"; subsetOfRealsInput PreTeXt ×2 (68c3097db); feedback ×2 (4991520c6); the `doenet-e0095` cases and "$s makes 2 picks" (0ca15e0c7); the #3893 cases in references, inheritance and repeats; `( NaN, 9 )`, now a loud refusal (148d1f24b); docs `polygon.mdx#819587e7bd` (its record is gone); names `$vl[2].value[1]` (no `doenet-w0104`; the case still fails as its marker says). actions "a target that is a group of several…": the marker now names the coded box, no drift. Hidden rows cleared: conditionalContent "what is entered in an extend's case…" and lists "what is typed in an entry of a reference to a group…" pass; the two `cells-arity-mismatch` rows of 5477df1d0 no longer show that error (both cases still fail as marked).

A debug wasm (pkg-test) stops on `seal/types.rs:320`, a `debug_assert`, in about 11 cases that load on the release wasm. Run the cases on `pkg`.

## Pass 21 (55c972576)

Confirmed fixed since pass 20: DIAGNOSTICS-2.7 and positions.rs (f803d82c3); the Unchecked repeat (83fb15cb0); the branch-interface refusals and e0071 (83fb15cb0, f56df583c); choices ×4 (intended, f56df583c); diagnostics `$l5` and repeats e0093 (7f3b1d71c); answer.rs ×2 (ee21d904f); the text isLatex spec (473803415); styleDefinition ×2 and graph grid (intended or fixed, stream 12); actions "what is chained" (589d9ea97); lists collect; names "input bound to an index that names nothing". Cleared 6 stale markers. Docs 5017/5017. Bisects were native, between 88b0c9f8b and 55c972576.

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

None at db2caa680.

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
