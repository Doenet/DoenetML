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
| principles `visibility.test.ts` "doesn't flag a Parsons problem whose name happens to draw the written order" and "doesn't flag a draw that happens to be the written order": the draws the tests assume (variants 5 and 6) changed with alea | 78b53ad2a (#5888) | its session (019Xq7C4mm4h) and the orchestrator (a shared runner test) | routed | 2026-12-31 00:45, bb7a4c8ff |
| doenetml-core `bridgeAsView.test.ts` "draws chemistry as math and orbital diagrams…": an orbital diagram's "UUU" box is now "", as #5531 says (no box) | 8f288f876 (#5531, #5532) | the orchestrator (its commit; a doenetml-core TS test) | reported | 2026-12-31 00:45, bb7a4c8ff |
| principles `inputBoxes.test.ts` (cells): expects a 0px box and no error for `minComponentWidth="-5"`; matrixInput.md and fractionInput.md want an error there | main's #5883 (0b386ea91) | the maintainer (via the orchestrator) | spec conflict | 2026-12-30 21:45, 3e5dab666 |
| principles fractionInput.md "what a reader types in an extend's box…": an extend inside a `<conditionalContent>` shows "＿" for "2/3" (silent; was refused loudly) | 49d18c33a (#4905) | its session (019Xq7C4vMj) | routed, marker held | 2026-12-30 21:45, e5acef753 |
| nightly fuzz on main (887ce3355, 12-30, the 11th red night): `load_and_tick` and `load_json` panic at `compile/stages/plan/copies.rs:1317`; `load_binary` panics at `compile/read/reader.rs:353`; `math_text` passes. On 12-29 (d31de6158) `load_and_tick` panicked at `reader.rs:343` and the other two timed out. The inputs are only in the run's artifacts, which a cloud session can't download | 12-20 onward | C4 | owned | 2026-12-30 15:15, 887ce3355 (main) |

**The viewer loads pruned, the spec runner unpruned.** Stream 19's comparison of the two on 39389c647, at the load and after each step and reload: 9 cases and docs examples differ. 6 are html id hashes, 1 is the comparison's own (it reads a value the pruned document leaves out), and 2 are a hand-graded answer whose button stayed submitted after an edit in the viewer, a real fault fixed in a53fa3e1b.

**Checks added since pass 26,** each in every pass: a load of every case and docs example in a debug build; the cases on a wasm with debug asserts and overflow checks; `wasm-memory.mjs --session --check`; the everyday sweep (`tests/everyday.rs`); the events a host receives, compared with the JavaScript core's. Since pass 30 also `npm run doc` and `doc:public`, `check:test-inventory`, `check:size`, typecheck, every package suite and the wasm32 determinism test, as CI runs them.

## Pass 38 (60ac294a4), late checks still running

One red, above. 3,367 other native tests, clippy, fmt, determinism, inventory, doc and doc:public clean; all 5,483 cells cases as marked, with no drift; PreTeXt, docs examples and `src/test/principles` clean; the wasm 9,080.4 kB raw (99.0%) and 2,405.6 brotli (93.8%); no event differs.

## Pass 37 (9c2382dd4)

Six reds: lists.md's info for `splitSymbols="false"` (fixed in 589ee2c58), types.md's error at `$a` (1983e04d8), the prototype's vocabulary (4be94c0e2), `listDepth` in `bridgeAsView.test.ts` (b209c379c), `cargo fmt` in `cobweb_polyline.rs`, and the overflow in `case_lists.rs` (d96e75414, by its message). 3,277 native tests and the JavaScript worker's four groups (14,796 tests) pass; the everyday sweep loads 101,919 documents with no failure; debug loads of 7,567 documents, no panic; parity lock, 0 new differences; the docs site builds; the wasm 9,057.9 kB raw and 2,557.0 brotli; every timing within its limit against 511379c74 and against `main`.

## Pass 36 (0cda39d77)

Six reds: `tests/schema.rs` and the prototype's vocabulary (4be94c0e2), types.md's error at `$a`, a screening record for `cells/currentActions.test.ts` (4900b4ab9), an angle's 1.57 in `bridgeAsView.test.ts`, and the overflow in `case_lists.rs`. Loads were 1.22 times `main`'s for breadth (10ee12bf5), fixed in f58e07eda. Everything else was clean; the everyday sweep and the JavaScript worker's suites were not run.

## Pass 35 (9cebb1b9a)

Two reds: values.md's blank in a point's label (85ec9a32b, fixed in c96f81de2), and an index out of bounds in the everyday sweep, for a `<collect>` from an answer in an extended section of a `<select>` (gone on 75c29d1c4). Clippy, fmt, determinism, inventory, doc and doc:public clean; 3,145 native tests; cells cases 5478, one unmarked failure; docs examples 4966/4966; PreTeXt 1838/1838; `src/test/principles` 8863; every other package suite but the JavaScript worker's, not run; the wasm 8,824.3 kB raw and 2,557.7 brotli; memory 113 of 138 pages; debug loads of 7,563 documents, no panic; parity lock 62 documents, 0 new differences; the docs site builds; no event differs from the JavaScript core's; every timing against 511379c74 within its limit.

## Pass 34 (62e34c946)

The three reds were lists.md's sort of maths by number and `tests/choice.rs`'s lists of points (both f76c68bb1), and doenetml-core's emptied number input (b4bc6404f). All pass on 9cebb1b9a.


Clippy, fmt, determinism, inventory, doc and doc:public clean; cells cases 5476, one unmarked failure; docs examples 4966/4966; PreTeXt 1838/1838; `src/test/principles` 8863; every other package suite; the wasm 8,742.8 kB raw and 2,535.3 brotli; memory 113 of 138 pages; debug loads of 7,563 documents, no panic; parity lock 62 documents, 0 new differences. For the first time no event differs from the JavaScript core's.

## Pass 33 (f1b4322fe, checkpoint C)

One red, the graph's width in `tests/graphical_echoes.rs`, fixed in bf15e3061. The late checks and the JavaScript worker's four groups (14,794 tests) were clean too, the docs site builds, and every timing against 511379c74 was within its limit. Clippy and fmt clean, 2,960 native tests pass; cells cases 5474 with no unmarked failure and 3 drifts, cleared in 2ebe97452; docs examples 4966/4966; PreTeXt 1838/1838; the whole of `src/test/principles` 8861; wasm determinism; every package suite; typecheck, inventory, doc and doc:public; the wasm 8,835.9 kB raw and 2,544.6 brotli; memory 113 of 138 pages. Every red of pass 32 is gone.

Events a host receives: 4 of 29 documents differed, matching and card sort without `interacted`, fixed in 648583959.

## Pass 32 (7ddce8b18)

24 PreTeXt examples with a slider's label, three prototype tests, two of doenetml-core, the writable census, two doc links, the test inventory and the brotli size were red; all are fixed since. On the finished release wasm: cells cases 5473 with no unmarked failure and no drift, for the first time; docs examples 4971/4971; PreTeXt 1813/1838; the rest of `src/test/principles` 8859 passed; cargo 1 failure; fmt clean; the wasm32 determinism test passes; memory 113 of 138 pages, no leak. Typecheck, the i18n instances and catalogs, and the other size checks pass. Every package suite but doenetml-core, the prototype and doenetml-to-pretext passes.

Events a host receives: no `submitted` event differs from the JavaScript core's in 29 documents. 20 differ in `answered`, `selected` and what is sent while the reader works. On main (7f1a486ff) a matching and a `selectMultiple` choice lose the response too; a lone list input keeps it.

Perf counts, against 208d7d587's: besides refs, nothing grows for each element by more than a byte, except coords' `load_bytes` (21 bytes at 10,000 points). Settled today: `check_copies` and `plan_style_overrides` (aed723cad), the brackets of a math text (stream 12), and an `Error` 8 bytes longer, which cost refs 76 bytes of peak for each element (fee279fc4).

## Pass 31 (8e0e24e29)

Cargo and clippy clean; cells cases 5473 with no unmarked failure and 5 drifts, cleared since; docs examples 4984/4984; PreTeXt 1810/1838. 17 docs records and 2 PreTeXt ones cleared.

## Pass 30 (4b5bc11eb)

Cells cases 5473 on a wasm with debug asserts and overflow checks, with no drift and no stop; cargo and clippy clean; docs 4982/4984; debug loads of 7,560 documents, no panic; parity lock 62 documents, 0 new differences; pruned against unpruned, 22 of 24 parts: no difference a reader sees.

## Pass 29 (05ad4781c)

Cells cases 5473, 4 drifts, cleared since; docs 4980/4983; 14 PreTeXt records cleared; cargo 3 failures, all fixed since; doenetml-core 274; i18n 2471; debug loads and parity clean.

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

## Pass 49 (d460e7856; markers on bb7a4c8ff)

- Cargo 4079/0 (batched): C12's fb978315 fixed the 5 #5180 reds, and `grown_list.rs:204` passes again.
  fmt and clippy clean. Events 146/146; worker.test 87/87; docs examples 4936/4936.
- doenetml-core 294/295: `bridgeAsView.test.ts` chemistry, from 8f288f876 (row above).
- Principles 31500/31503: `inputBoxes.test.ts` (with the maintainer) and the 2 `visibility.test.ts` draws
  from 78b53ad2a (row above; checked on the wasm at it and at its parent).
- Drifts: 46 on d460e7856, 45 on bb7a4c8ff. 44 re-recorded (`cf42f7b2d`): 22 stale, 22 new marks, mostly
  e5d693855's errors (#3311), some shown in the text as ⟦w0203⟧, ⟦w0139⟧ and ⟦w0221⟧. No wrong values
  besides fractionInput.md, still held.
- Perf counts drifted +2 allocs per document and +16 bytes per element. Bisected on the gate's build to
  61657e6a0 (#5558 and others: lists of problems, asides, lorem), a deliberate feature; re-recorded in
  `c56433996`.
- Markers on cf42f7b2d: 1,024 of 9,169 (1,009 to do, 15 accepted), from 1,128 at Pass 48 (the baseline
  after #5194 is 740). The JavaScript core: 3,070.
- No checkpoint newer than 07c918b1b.

## Pass 48 (3e5dab666; markers on 014f9ac8b)

- Before it: the depth-1000 perf bisect for the orchestrator. `load_allocs` rose in two steps, 0d7cb03bd
  and b53b3acae (019Xq7C19ZP), each building a map of every named element on every load. The fix went to
  the author, landed as b5c0a7a60, and I re-recorded the counts after it (`b9a0f45b7`).
- fmt red on 3e5dab666 (tests/settings.rs, words_setting_of_another_type.rs); clean on the tip.
- Cargo 4015/5: collect_points.rs ×3 (dace10490), list.rs and list_of_repeats.rs (db25812d3). Routed;
  C12's fb978315 fixed them. grown_list.rs:204 is red since e5d693855 (row above).
- Principles 31502/31503: `inputBoxes.test.ts` (row above). 3 drifts on 3e5dab666, 16 on the tip after
  e5d693855; lists.md and names.md re-recorded (`3f464b464`), fractionInput.md held (row above).
- Docs examples 4936/4936; doenetml-core 292/292; events 146/146; worker.test 87/87.
- Markers on 6ece5d169: 1,128 of 9,169 (1,113 to do, 15 accepted), from 1,324 of 8,908 at Pass 47 (the
  baseline after #5194 is 740). The JavaScript core: 3,070.
- Checkpoint 07c918b1b (ci2): Principle cases (inputBoxes) and Test Worker JS group4 (pretextParity
  option.mdx, being ported by C10) failed. The wasm is at 98.9% raw and 99.1% brotli of its ceilings.

## Pass 47 (dde9ec76e; markers on ee4be9ef7)

- Cargo 3969/0 (batched); fmt and clippy clean; `capabilities-check.mjs` passes since P2's 14385a82c.
  doenetml-core 292/292; events 146/146; worker.test 87/87; docs examples 4937/4937.
- Principles 30618/30618. On cells, after rebuilding the release wasm at ee4be9ef7:
  - label.md "a label for an answer names the choice input the answer makes" passes; its marker,
    indented two spaces, defeated unmark.py and was lifted by hand.
  - chart.md "a pie's slices take consecutive styles…": cells now gives w0150 at the chart, as JS does,
    where the spec wants it at the negative value. Same gap (#5581); re-recorded.
  - interaction.md (cobwebPolyline attractThreshold) and circle.md stale entries were gone on the tip.
- Reloads: 28 marked cases fail at a reload, down from 35 (7 fixed). Each also fails before its first
  reload.
- Markers on ee4be9ef7: 1,324 of 8,908 (1,313 to do, 11 accepted), from 1,464 at Pass 46 (the baseline
  after #5194 is 740). The JavaScript core: 2,989.
- No newer checkpoint than 6e0d7bb9e on `claude/cells-exit-ci`.

## Pass 46 (a3e6824f2; markers on 83cee54c2)

- Paused by the maintainer from 00:30 to 13:20; restarted on a3e6824f2.
- Cargo 3916/0 (batched); fmt and clippy clean. doenetml-core 292/292. events 146/146, worker.test 87/87.
- Docs examples 4948/4948: C9's a6fbb4b7 fixed the 2 choiceInput reds (both pages now expect the info,
  and JS has a known-failure record for each, #3949). Row dropped.
- Principles 27687/27687. On cells, after rebuilding the release wasm at 5853a5ba5:
  - 2 unexpected passes in interaction.md, both attractToGrid cases; lifted.
  - 4 stale entries (2 in interaction.md, 2 in references.md); cleared in 83cee54c2.
  - interaction.md "a rigid polygon one of whose vertices reads how many vertices it has doesn't move":
    the `rigid` error and the warning it already names at the load now also show after each drag. Bisected
    to 019Xq7C2ben's 48ad0eaaa (#4852): the polygon now loads its vertices around the repeat. The values are
    right, so this is the same gap; re-recorded by hand, because the quoted name defeats rerecord.py.
  - curve.md and references.md drifts on a3e6824f2 were gone on 5853a5ba5 (e16bd3846 and 060dc7b6b).
- Markers on 83cee54c2: 1,464 of 8,908 (1,454 to do, 10 accepted), from 888 of 7,998 at Pass 45. Main's
  spec merge added 910 cases (the baseline after #5194 is 740). The JavaScript core: 2,989.
- Checkpoint 6e0d7bb9e: 30 succeeded, 1 skipped; Principle cases (both cores) failed on the 2 odeSystem.md
  cases, which pass on the tip since d33ccf6b6. Size: 9,418.4 / 2,563.6 kB (95.6%); eager JS 4,822.3 /
  1,124.1 kB.

## Pass 45 (6a7cd5c4c; markers on d33ccf6b6)

- Cargo, run in batches by pass.sh now: 3879/0. fmt and clippy are clean. The sort guard (e3ca9ae7,
  19b12615) and P2's fmt, clippy and `runCase.test.ts` (2b20199b06) are confirmed fixed.
- doenetml-core 292/292. events.test.ts and worker.test.ts 233/233: P2's b22a2c0b4d fixed the score
  report.
  - A first run failed on a missing `pkg`, because the release wasm was rebuilt mid-run. These counts are
    from the rerun.
- Docs examples 4950/4952: the 2 choiceInput failures from 14fd38cc5 are routed (row above).
- Principles 26325/26325. On cells: 1 unexpected pass and 3 drifts.
  - The unexpected pass: interaction.md "a math that adds a repeat's value…", whose YAML-quoted name the
    marker script missed in Pass 44. Lifted.
  - diagnostics.md: stale, cleared.
  - angle.md and curve.md: the refusal is now a located `cells-unsupported` (7c4b440cf, #4852), not an
    arity error. Re-recorded. Its hint, "write it alone, as `vertices="$r"`", is shown even where the
    repeat is alone (`through="$r"`); I told its author.
- Markers on d33ccf6b6: 888 of 7,998 (866 to do, 22 accepted), from 683 of 7,576 at Pass 44, after main
  through #5610 added 422 cases (the baseline after #5194 is 740). The JavaScript core: 2,544.
- Checkpoints: 1933a2ab4 finished all green (31 succeeded, 1 skipped). On 94268bae1, Principle cases
  (both cores) failed and e2e-group3 was still running. Its size: 9,418.4 / 2,563.6 kB (95.6%).

## Pass 44 (9a9d83371; markers and rechecks on 636596a45)

- doenetml-core 292/292; docs examples 4950/4950; events.test.ts 146/146 (rerun after the disk filled).
- Cargo overflowed the disk twice, so it now runs in batches of 40 test binaries
  (`scratchpad/cargo-batched.sh`). On 636596a45: integration tests 3310/0; the lib 526 passed and 1
  failed (the sort guard, row above).
- fmt, clippy and `runCase.test.ts` fail from d6c68ce1e (P2, row above).
- Principles on 9a9d83371: 26322 passed and 3 failed: selectFromSequence.md and selectPrimeNumbers.md
  numToSelect, and `runCase.test.ts`.
  - The 2 numToSelect failures were a conflict between C10's 2d1c00396 and main's #5479. They pass on
    636596a45 (C10's 271820c4).
  - On cells: 20 unexpected passes and 8 drifts, all after main's #5479 merge (ecbb776b3).
- Markers, in 636596a45:
  - 19 unexpected passes are lifted; the 20th no longer has a cells marker.
  - 6 stale drifts are cleared.
  - choices.md "with large parameters": `$f[9995]` has no error (#4348, the same 2e-13 gap), re-recorded.
  - types.md "math choices a repeat makes…" now expects an info that cells never gave, re-recorded as
    #5180.
- `worker.test.ts`: 1 failure, bisected to d72f6442e (row above).
- Markers on 636596a45: 683 of 7,576 (664 to do, 19 accepted), from 701 of 7,450 at Pass 43 (the
  baseline after #5194 is 740). The JavaScript core: 2,361.
- No new checkpoint since d62a4af3f.

## Pass 43 (103fae127)

- cargo 3785/0, fmt and clippy clean; doenetml-core 291/291; docs examples 4951/4951.
- events.test.ts: 3 failures on 103fae127 ("the answer a submission names", whole document). C3's
  3a3f1ac5c fixed them right after; 146/146 on the tip.
- Principles 25893 passed and 2 failed: the screening records in the row above.
- On cells: no unexpected pass and 2 drifts. The values.md drifts from c8cf9ad5f are gone.
  - answers.md "an extend of an answer in another section…" is now a loud refusal, `cells-unsupported`,
    from 9e97efa34 (#3221).
  - The other drift was a stale interaction.md entry.
  - Both are re-recorded in this pass.
- Markers: 701 of 7,450 (678 to do, 23 accepted). The JavaScript core: 2,177 → 2,299. They rose from 572
  of 7,194 at Pass 42 because main's #5352, #5368 and #5405 to #5418 brought 256 new cases.
- No new checkpoint since d62a4af3f.

## Pass 42 (64aeb052e), with the exit re-check

- cargo 3764/0, fmt and clippy clean; doenetml-core 291/291; events.test.ts 146/146.
- Docs examples 4951/4951: the 9 orbitalDiagram examples (b9871ee8) and `circle.mdx:200` (6764c8a1)
  are fixed.
- Principles 25118/25118. On cells: no unexpected pass and 7 drifts. 4 were stale only and are cleared
  in 5b19a27e7; 3 in values.md come from c8cf9ad5f and are routed (the row above).
- Markers on 5b19a27e7: 572 of 7,194 (548 to do, 24 accepted), down from 627 at Pass 41 (the baseline
  after #5194 is 740). The JavaScript core: 2,177.
- The debug target reached 34 GB again, but the disk held (3.4 GB free at its peak).
- No new checkpoint since d62a4af3f.

## Pass 41 (0f87344d0; principles on 5491e82ae)

- cargo 3737/0, fmt and clippy clean; doenetml-core 291/291; events.test.ts 146/146. The disk filled
  mid-pass (the debug target reached 38 GB), so cargo and the principles were run again.
- Principles 25118/25118. On cells: 1 unexpected pass and 8 drifts.
  - The unexpected pass, sampleRandomNumbers.md's poisson and binomial case, was cleared in ba5687f03,
    along with a stale `aspectRatio="$a"` entry in graph.md.
  - 6 drifts were stale only and had already been re-recorded upstream (302130483).
  - curve.md "a control whose first coordinate…" comes from a3b3ec390: the cycle is now marked at its
    references. types.md "a piece that doesn't parse…" comes from 2b430c588: an error at the tag
    rather than the attribute. Both are re-recorded in c5d714c3f.
- Docs examples 4942/4951. The 9 orbitalDiagram failures are routed (the row above);
  `circle.mdx:200` is still open. `updateValue.mdx:140` was fixed by P2 in 55853980c0.
- The orchestrator asked for an authoritative check: on a clean build of 5491e82ae,
  `made_from_a_value` passes 7/7, and copies.md and references.md pass with no drift.
- Markers on c8cf9ad5f: 627 of 7,194 (602 to do, 25 accepted), down from 670 at Pass 40 (the baseline
  after #5194 is 740). The JavaScript core: 2,177.
- No new checkpoint since d62a4af3f (9,241.9 / 2,515.6 kB).

## Pass 40 (2c864cb79), with the exit re-check

On a fresh release wasm; cargo was rebuilt from clean.
- cargo 3712/0: pruned_view (C12) and C10's 21 tests are fixed, and so is list.rs `an_extend_of_an_entry_of_any_dimension_is_that_entry`.
- fmt and clippy are clean (choice.rs fixed in 983a0717, text_input_point.rs in fb3fec7f1b, view.rs by C10).
- Principles: 24665 passed and 0 failed. values.md "JavaScript literals" and isBetween.md "with a letter" (both from 41fdb7adb) pass again.
- Cells: 1 unexpected pass and 5 drifts. The unexpected pass (selectPrimeNumbers.md) and the stale entries in lists.md and names.md were already cleared on 0474190a1. Left to their owners: interaction.md ×2 and matrixInput.md (#5179, P2).
- Docs examples: 4949 passed and 2 failed, both new load-time infos (the rows above).
- doenetml-core 291/291; events.test.ts 146/146.

Markers on 2c864cb79: 670 of 7,045 (646 to do, 24 accepted), down from 825 at Pass 39 (baseline 740 after #5194); the JavaScript core 2,065.

Parity lock on 054b65176: 47 identical, 0 new differences. The legend's 0.126% (119035201) went back to 0.092% with d85f311e. The answers.md:465 records (dom:text, dom:number) are gone locally.

Checkpoint d62a4af3f is all green (31 succeeded, 1 skipped).
- Size: 9,241.9 kB raw (96.4%) and 2,515.6 brotli (96.3%), +107.1 and +28.6 kB on cf202c790.
- Eager JavaScript: 4,820.2 kB raw (98.1%) and 1,116.4 brotli (98.0%).

## Pass 39 (2840005a2)

After main's #5267 and #5275 (merged as 2840005a2) and step D (6e048606f).
- Markers on d57fd6852, with the 13 unexpected passes cleared: 825 of 7,045 (805 to do, 20 accepted); the JavaScript core 2,065. Against the post-#5194 baseline of 740, the rise is the cases the main merge added.
- Principles: 24662 passed and 3 failed (cells, the row above), with 13 unexpected passes (cleared here) and 44 drifts.
- Docs 4950/4950; doenetml-core and events.test.ts pass.
- Cargo: 3639 passed and 22 failed: C10's 21, and pruned_view on parabola.md.
- fmt and clippy are red, each on one test file.

Step D's guard holds: `made_only_in_the_compile` (compile/diagnostics.rs) passes, Diagnostic's constructors are `pub(in crate::compile)`, and TickOutcome holds none. Two crate-visible helpers in compile/ still return a Diagnostic: `diagnostics::credit_not_a_number` (:232) and `stages::lint::answer_input` (:2956). Today both are called only inside compile/, but the guard doesn't check free functions. Docs still say `CallResult`: doenetml-core/README.md:9, renderer-protocol.md:507, list-plan.md:159 (`last_warnings`).

The newest checkpoint is still cf202c790, so size is unchanged.

## Pass 38 (8e1e481ed)

On a fresh release wasm. After main's #5194 (47131fb85) moved most `#3949 (decided)` divergences to to-do, the marker baseline went from 552 (347 to do, 205 accepted) to 740 (714 to do, 26 accepted). The JavaScript core went from 1,529 to 1,869. Compare later counts with 740, not 552. On 10c0d38af: 742 of 6,864 (719 to do, 23 accepted); the JavaScript core 1,889.

Principles: 24104 passed and 1 failed. The failure is the JavaScript core's drift on curve.md "a written range past the function's domain", a merge leftover of #5213 that 53ced3946 fixed. Cells: 6114 pass and 748 marked, with no drift and no unexpected pass. Docs 4950/4950; doenetml-core 289/289; events.test.ts 146/146; fmt; clippy clean (f6b54f02f fixed iterates_in_text, so that row is gone).

Cargo: 3632 passed and 1 failed, `pruned_view` on the new piecewiseFunction case, the row above (still red on 10c0d38af).

Checkpoint cf202c790 (`claude/cells-exit-ci`) is all green: 31 jobs succeeded and 1 was skipped. Its size is unchanged from e90dd1cc2, at 9,134.8 kB raw and 2,487.0 kB brotli. Under the raised ceilings that is 95.2% of each. Eager JavaScript is at 98.0% (4,819.2 kB raw, 1,116.8 brotli). marker-clusters.md has cluster 16 (#3798) assigned to C9, and new clusters 20 (#5180) and 21 (#5179).

## Pass 37 (f8b4d26da)

After the ADR 0120 rename (b007dabf3 is in f8b4d26da), on a fresh release wasm. Principles: 23693 passed and 0 failed, with no unexpected pass and no drift. Cells has 6169 pass and 563 marked. Docs 4950/4950; doenetml-core 288/288 (bridgeAsView's curve tests pass with 6a2d19ba8); events.test.ts 146/146; cargo 3590/0; fmt clean. Clippy is red on two new lints, both routed fix-first:
- `iterates_in_text.rs:40` (b007dabf3), the row above.
- `items_after_test_module` in `outline/copies.rs`, where `same_points` came after `mod tests` (c136d7f7c). Fixed in f2608ed70.

Confirmed fixed on checkpoint e90dd1cc2's CI: the odesystem Cypress case (e2e-group3 is green with 030f5b10) and the parity lock (green with the CI-only record of `matrixinput.cy.js:10`), so both rows are gone. On that checkpoint, e2e-group1 failed only because answerTag.cy.js's knownFailure "integrated submit buttons" (#2991, row 41) now passes. 9cb362ec1 turned it into an `it` on the tip, so no row. Test Main's bridgeAsView failure there is fixed by 6a2d19ba8.

## Pass 36 (a64db5b639)

Before the ADR 0120 rename (a64db5b639 is the A16 proposal; the rename is not pushed yet), on a fresh release wasm: principles 23693/0 FAIL, no drift, and 3 unexpected passes, already cleared upstream. Cells has 6138 pass and 591 marked. docs 4950/4950; events.test.ts 146/146; cargo 3565/0; clippy; fmt. doenetml-core 282 passed and 6 failed: bridgeAsView's curve samples start a tenth past the graph. Bisected, with the test wasm rebuilt at each step, to b946e296fe ("a function's curve is sampled a tenth past each side of its graph", row 29), an intended change. 6a2d19ba8 updates the tests, so no row. Confirmed fixed: changed_documents (dd407587), the Parsons visibility test and events pretzel (92a54c5d), nan_and_blank fmt/clippy, and the cargo principles tally test. Checkpoint 6ca87755f (#5173) failed CI. Its perf gate failed on exact counts, every case about 96 to 128 bytes more, not re-recorded. Checkpoint 1d51bf69e passes Cells core (loads 0.96 to 1.02 times its merge base); its CI was cancelled.

## Pass 35 (3d8663acd4)

On a fresh release wasm: principles 23300 passed and 1 failed (the Parsons row above), with no unexpected pass and no drift. Cells has 5942 pass and 663 marked of 6605 cases, from 823 marked at pass 33. docs 4946/4946; doenetml-core 288; events.test.ts 145 passed and 1 failed (pretzel). fmt and clippy red on one test file, fixed since. cargo 3467 passed and 2 failed: `changed_documents` (a row above) and `principles` "a_tally_s_item_outside_its_categories_is_an_info", which passes on b47535ee, so no row. Confirmed fixed: bezier_controls; showReference (28285794fd); build and repeat; events choiceMath; C1's fixed="false" family (no drift left); the #4848 flake (8083db4544 gives each load a fixed seed, so runs are deterministic again). events.test.ts needs `@doenet/doenetml-worker-rust` built (`npm run build -w @doenet/doenetml-worker-rust`), which test:before doesn't build.

## Pass 34 (a2ebd126c1)

On a fresh release wasm: principles 23300 passed and 1 failed (showReference, a row above); cells 1 unexpected pass and 5 drifts. docs 4946/4946 with no stale record (6301b6b2's orbitalDiagramInput records are gone); doenetml-core 286; clippy; fmt; cargo 3428 passed and 4 failed (bezier_controls ×2, build, repeat). CI's runs on the tip were all cancelled by the next push, so there's no CI result for this tip. Bisected natively in a worktree with the parser linked: bezier_controls to e504f5018e; build's "a_copys_own_hide_wins_over_the_inherited_one" and repeat's "a_repeat_over_a_collect_of_circles_or_polygons_has_one_item_each" (binary DAST "a child is out of order") to d15b528c1e. Both pass again on 28285794, so no row. Confirmed fixed: the chart-series row (65cfd56cd9; chart_drawing passes), #5047 (ab6989ae8b; its case passes), plan_ctx (ff7aece9), and C1's two families of 12-26, "another dimension" ×5 and the e0064 (55ba5e39 and after). C1's fixed="false" family is still drifting. The unexpected pass (choices.md "without variantDeterminesSeed a fresh load…", since 7268f4aff0) and the vector.md e0064 drift were already cleared in 66f81dbf. The #4848 drift is chance (the row above), and its marker is kept. A bisect in a git worktree must reach `node_modules` (link the main tree's in): the cargo tests shell out to `scripts/parse-dast.mjs`, and without it every step reads as bad.

## Pass 33 (d65aece56c)

Green on a fresh release wasm (binaryen 117): principles 23301/0 FAIL (cells 5782 pass and 823 marked of 6605 cases; JavaScript 5157 and 1448), no unexpected pass, and only the 9 pass-22 drifts; docs 4952/4952 with no stale record; cargo 3395/0; clippy; fmt; doenetml-core 284. CI on this tip: the perf gate (loads 0.99 to 1.08 times the merge base, the exact counts equal), the parity lock, Viewer Perf and Checks green; Cypress e2e-group3 red only on the odesystem row. Confirmed fixed: the pruned_view GATE row (f5eb9ddcb6), its row removed. New: the nightly fuzzer's two panics, a row above. No marker or record changed. Since this tip, 65cfd56cd9 and ab6989ae8b fix the chart-series and #5047 rows, to confirm next pass. A cloud container's debug `target` fills the disk allowance (50 GB) in `cargo test --workspace`: run it with `CARGO_PROFILE_DEV_DEBUG=0`. wasm-pack's own download of binaryen fails behind the proxy; curl the same release and put its `bin` on PATH.

## Pass 32 (5abdbd0664)

Green: principles 23301/0 FAIL, docs 4952, PreTeXt 1835, perf, cargo 3395/0, clippy, fmt, doenetml-core 284, parity lock 0 new (cargo onward re-run after the first run hit a time limit); the verify re-run leaves only the 9 pass-22 drifts. This tip has main's #5123 (the maintainer's December 28 decisions), with stream 6's cells marker on the rewritten tally NaN case (#4342; this core still counts NaNs as one category). No harness change. 2 stale markers cleared in attributes.md (#5096: an expression and a comparison with no reference in a boolean attribute are computed here). Five cases #5123 added or rewrote are re-recorded for cells-exit: lists.md the NaN case (pt shows 2, not 0: a NaN still equals a NaN; #4342), lists.md "a sequence in a list of points…" (cells-unsupported at the three lists), names.md "$$ before what isn't a function…" (e0106 at `$$t`), placement.md "a declared number written with no value…" (the e0072 is a warning at `n`) and matrixInput.md "an updateValue … resizes it" (w0223 an info, after the click only).

## Pass 31 (210b45a177)

Green: principles 23218/0 FAIL, docs 4954, PreTeXt 1836, perf, cargo 3395/0, clippy, fmt, doenetml-core 284, parity lock 0 new. This tip has main's #5097 (variants: what the maintainer decided) and #5107, with stream 6's fix for DIAGNOSTICS-2.1 (a repeat of series in a chart was cells-list-of-lists, from ddfbbe1b5d, #4284); its series count is a new row above. No harness change. 5 stale markers cleared in diagnostics.md (an extend of a sequence that writes `to`, #4985; a point's coords and the removed `<constraints>`, #5077; the `$$f(2)` points). One case #5097 added is re-recorded for cells-exit (marker ref #5068): choices.md "the orders of a shuffle, of a pretzel's problems…", where step 2 (`<shuffle type="math">a b c</shuffle>`) has 100 variants, not 6 (main's record said 1).

## Pass 30 (ad927d346f)

Green: principles 22841/0 FAIL, docs 4954, PreTeXt 1836, perf, cargo 3395/0, clippy, fmt, doenetml-core 284, parity lock 0 new. This tip has main's #5063 (variants), with stream 6's fix for its include-exclude case. No harness change. 12 stale markers cleared. One case #5063 added is re-recorded for cells-exit (marker ref #5054): choices.md "a module attribute named in the variantControl of a problem in the module…", where after a load of variant 2 the document has 3 variants, not 1, with e0079 at `variantsToInclude="y"`. The wireit caches (22G) were cleared on 12-27 to free disk.

## Pass 29 (2e2f5f656d)

The tip was idle at f83be7f942 from 12:50 to about 18:30. Green: principles 22658/0 FAIL, docs 4950, PreTeXt 1835, perf, cargo 3395/0, clippy, fmt, doenetml-core 284, parity lock 0 new. This tip has main's #5052 (variants tests, part 1), which also changed the harness (runCase.ts, specCases.ts and their tests, visibility.test.ts; the prototype team's PR). 2 stale markers cleared. Two cases #5052 added are re-recorded for cells-exit: choices.md "a repeat over a conditional…" (cells-internal; row above) and choices.md "a selection with a numToSelect below 0 adds no variants" (an unexpected i0027 at `<selectFromSequence from="$n" to="5"/>`).

## Pass 28 (a1b491539d)

Green: principles 22398/0 FAIL, docs 4950, PreTeXt 1835, perf, cargo 3395/0 (pruned_view passes after stream 6's f5eb9ddcb6), clippy, fmt, doenetml-core 284, parity lock 0 new. This tip has main's #5042, which also brought the harness changes (screening.ts, shows.ts; the prototype team's own PR). 17 stale markers cleared, among them names.md "a math in a select's option extending the select…" (#5013), which now passes; the group sibling passes, and the repeat sibling still fails as marked. One case #5042 added is re-recorded for cells-exit. Its gap, unowned: copies.md, where `<group copy="$g"/>` of a group holding `<repeat for="$ti">` over a text input is cells-unsupported ("<repeat for> takes a list, a sequence…").

## Pass 27 (f5b0167c00)

Green apart from one cargo gate: principles 22114/0 FAIL, docs 4950, PreTeXt 1835, perf, clippy, fmt, doenetml-core 284, parity lock 0 new; cargo 3394 passed, 1 failed (the pruned_view panic in the table). This tip has main's #5022 and stream 6's fix 2b1467dce1 (for 8297f34603). 36 stale markers cleared. Two cases new to this branch are re-recorded for cells-exit. Their cells gaps, unowned: copies.md, where `<math copy="$ci"/>` of a choice input whose choices a repeat makes is cells-unsupported; references.md, where a math from a group holding an entry of a collect of groups gives a blank with w0073, not an error. No harness change.

## Pass 26 (8875b9c6c1)

Green: principles 21713/0 FAIL, docs 4950, PreTeXt 1835, perf, cargo 3395/0 (batched), clippy, fmt, doenetml-core 284, parity lock 0 new. This tip has main's #5007, with stream 6's fixes for the two regressions its cases exposed (9edeb977d1 for 9905df262c, fa5a51f470 for 19ae23c479). 35 stale markers cleared. Six cases #5007 added (copies ×2, inheritance, lists, references ×2) are re-recorded for cells-exit. What they record are cells gaps, unowned: w0073 at `componentType="annotation"`; e0065 at `<sequence extend="$rs[$n]"/>`; a copy's fixed after a setBoolean; cells-arity-mismatch and cells-no-entry for a point from a sort's entry; e0104 at a bare reference to an extended option. No net harness change.

## Pass 25 (1f39d5bd44)

Green: principles 21283/0 FAIL, docs 4950, PreTeXt 1835, perf, cargo 3395/0 (batched), clippy, fmt, doenetml-core 284, parity lock 0 new. This tip has main's #4963 (copies) and #4962 (chart specs), merged by stream 6. 25 stale markers cleared (most of #4963's copies drifts). Seven cases new to this branch (copies.md ×5 from #4963, chart.md ×2 from #4962) had markers written against main's core and are re-recorded for cells-exit. What they record are cells gaps on the new cases, unowned: a collect made by extending another (`<collect extend="$A.c"/>`) is cells-bad-collect; a module attribute on a copyWithState (`<module copyWithState="$c1" k="2"/>`) is e0070 and its names don't resolve; e0105 at `$n`; chart showLegend and axis labels. The harness change since pass 24 is stream 6's visibility fix (37061c2b7a).

## Pass 24 (d55b0a1bbc)

Green: principles 20889/0 FAIL, docs 4950, PreTeXt 1835, perf, cargo 3395/0 (batched), clippy, fmt, doenetml-core 284, parity lock 0 new. The 7 drifts of #4924's tag specs (matrixInput ×4, pluralize, setSmallToZero, split) were stale markers and are cleared, with 14 others (21 in all). Eight cases that main's #4921 added (diagnostics.md ×1, names.md ×6, references.md ×1) had markers written against main's core; as new spec cases their markers are re-recorded for cells-exit (doenet-i0054 on an index a reader enters, e0105 at `$a.h`, w0163 at a tag between index brackets, cells-unsupported for content in an extend of a conditional's graph). The pass 22 rows are unchanged. The copies.md visibility red on 402ed4d412 was the harness, which stream 6 fixed.

## Pass 23 (547409dcab)

No change from pass 22 apart from `diagnostics.md` "an array isn't coordinates…", which stream 6 closed as by design (ec08e952f5, ADR 0013). Green: principles 20226/0 FAIL, docs 4950, PreTeXt 1835, perf, parity lock 0 new, doenetml-core 284. Cargo ran in batches: the full build needs about 25G of disk.

## Pass 22 (98494928bb)

The passes lapsed from 12-24 15:20 to 12-26 20:20; this tip is 2,856 commits past pass 21, including a main merge. Green: build, principles 20226/0 FAIL, docs 4950/4950 (no drift), PreTeXt 1835/1835, perf within every limit, cargo 3395/0, clippy, fmt, doenetml-core 284/284, parity lock 0 new locally. Every pass 21 row is gone. Cleared 28 stale markers. Bisects were native, between de0519a1c and 98494928bb.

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
