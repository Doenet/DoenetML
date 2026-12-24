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
| cargo `tests/writable.rs` `census`: the golden set as Context counts 614, expected 601 (613 at first) | 287deee84, df56e4f03 or 6d1fb412c | stream 7 | fixing (stream 7's next push) | 2026-12-23 21:10, b122b5438 |
| `principles/inheritance.md` "fixLocation holds a point's coordinates…" and "fixLocation holds where a text or an m is drawn…", `principles/interaction.md` "a list holding a conditional passes a list input's entry…", "a list holding a select of two…", "a list with components written in it that show nothing…", "a list holding a select whose numToSelect is a reference…", "a select made with copy of a one-pick select…", "a list input bound to a list of a sequence or of a collect…", `principles/lists.md` "a plain math input bound to a math in error…" (shows `⟦⟧c⟦⟧＿`), "a comma entry in a plain math input…", "a value typed into an entry's matrix…" (bmatrix): a typeMath fails with "the cells bridge has no renderer action _error.updateRawValue", or the input shows differently | 4da548d12 (#3630) or 74b58787e (ADR 0141), JS-level bisect running | stream 17 or 74b58787e's author | to bisect | 2026-12-24 00:20, f643ab698 |
| `tags/mathInput.md` "an extend of an input bound to a formula shares its box…" (`mi` shows `[NaN]` where `[3x + 1]`), `tags/boolean.md` "a missing operand in a math an input writes to…" (shows `false[\\operatorname{2+}]`), `principles/values.md` "an image's aspectRatio not written is a blank…" (step 3 shows `NaN` where `＿`) | same range as the row above, likely the same commit | (with the row above) | to bisect | 2026-12-24 00:20, f643ab698 |
| `principles/lists.md` "a hidden entry reached through a reference, a sort, a group…" and "a hidden entry of a sort, a collect, and a copy or extend of a list…" (`cells-path-too-deep` at `$l9[1].hide`, `$l9[1].hidden`, `$l14[1].hide`…), "a property after an index into a list operator's results…" (`$c[2].hidden`, `$c[1].fixed`), and `principles/names.md` "an index after an entry of a list indexes the entry's value…" (`cells-unknown-prop` at `$vl[2].value[1]`) | 167269889 (bisected natively) | stream 11 | routed | 2026-12-24 00:20, f643ab698 |
| `principles/properties.md` "a property after an entry of a vector's components is that math's…": `cells-unsupported` warning at the `<p>` holding `$v.xs[1].text`, and `doenet-i0054` at `$v.xs[$n].latex` | 1adaf8230 (bisected natively) | orchestrator | routed | 2026-12-24 00:20, f643ab698 |
| `principles/visibility.test.ts` under exam flags, for `copies.md` "a copy of a name in a case…" and both "a copy made as its source's case changes…" cases: "2 branches of a `<conditionalContent>` at once (at most 1)" | fe6d97f42 | stream 21 | owned (after row 176) | 2026-12-23 21:10, b122b5438 |
| `principles/choices.md` "a name every branch declares as a list gives the shown list's items to a function…": `cells-unsupported`, "a `<group>` in a branch interface ('z')", at `$$f($cc2.z)` and `<evaluate function="$f" input="$cc2.z"/>` | likely fe6d97f42 or 24ee42182 | stream 21 | routed | 2026-12-23 21:50, a5d609688 |
| `principles/names.md` "an index into one number, text, boolean or coordinate of a list's entry is an error…" (no error at `$nl[1].value[1]`) and "an entry after a sequence, a nested list or a repeat may read an entry before them…" (`cells-bad-index` at `$s[4]`, `$t[4]`, `$r[4]`: "an index is a number, or a reference to one") | likely 482edbac5 | stream 11 | routed | 2026-12-23 22:30, 9a5cf1fa8 |
| `principles/actions.md` "what is chained to an action runs though the action hid its own case": the refusal is lifted, but each step has `doenet-w0223` ("this `<updateValue>` changes nothing…") with no node | 64be4adfb | stream 4 (stream 9 retired; its note: the cloned `<updateValue>` has no node, and refuse.rs's by-action branch warns w0223 for it) | routed | 2026-12-23 21:10, b122b5438 |
| `principles/answers.md` "before the first submission, a boolean response is a blank, and a boolean made from it is false": the refusal is lifted, but the response shows `false` where ＿ is expected, and its fifth reading is `⟦⟧` | likely 54701d908 or c1494942e | unassigned | to bisect | 2026-12-23 21:10, b122b5438 |
| `principles/copies.md` "a copy of an extend of a list pastes the list…": the arity refusal is lifted, but after step 4 (typeMath) the values typed don't arrive (`b, w` where `b, q` is expected; `1, 2, ＿` where `1, 2 9, 2` is expected) | likely 287deee84 or 43c30ab88 | unassigned | to bisect | 2026-12-23 21:10, b122b5438 |
| `principles/choices.md` "a name after a tag made from a select is its property…": step 1 (load) is "the core planned an element it cannot build (a core bug): a `<math>` that was never parsed" | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 21:10, b122b5438 |
| `principles/choices.md` "with large parameters, a count is rounded up only within their floating point…": `<sequence to="1000+0.3" step="0.1">` is refused ("more than 1000 numbers"), and `$f[1]` is blank | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 21:10, b122b5438 |
| `principles/copies.md` "a copy of a math's value keeps how the math was simplified…": `<math copy="$m.value"/>` is now refused ("a prop that is not one value"), where only `$mc.simplify` was | between d24e284c9 and 96b477036 | unassigned | to bisect | 2026-12-23 21:10, b122b5438 |
| `principles/runCase.test.ts` (cells) "a whole regular polygon dragged": the self-test expects the drag to throw a `TypeError`, and the drag now runs (`$s.center is [[0,0]], expected "(1,1)"`) | unknown | prototype team | routed | 2026-12-23 21:10, b122b5438 |
| `doenetml-core` `test/bridgeAsView.test.ts` "labels a component by its name": `"the Second"` where `"the second"` is expected. `labelIsName` keeps each word's case (INHERITANCE-1.9, #3621), and the JavaScript core's lowercasing is the divergence #3636. The expectation is the prototype team's to update ([#4042 comment](https://github.com/Doenet/DoenetML/pull/4042#issuecomment-8007326227)) | e5531971b | prototype team | decided (INHERITANCE-1.9) | 2026-12-23 20:30, 900235223 |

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
