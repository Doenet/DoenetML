# Exit status: where `claude/cells-exit` stands against the exit criteria

Measured on 2026-12-30 at 21:50 UTC against [exit-criteria.md](exit-criteria.md).
- The runs are Pass 48, on `3e5dab666`; markers and rechecks are on `6ece5d169`. They ran locally on a
  fresh release wasm built with binaryen 117, as CI builds it.
- The parity lock ran on `054b65176` (not re-run since 12-29 08:40).
- CI evidence comes from the checkpoint `07c918b1b` on `claude/cells-exit-ci2` (#5888), because each next
  push cancels CI on the branch tip itself.

Stream T (tip health) replaces this file at each six-hourly re-check. Reds on the tip are in
[known-tip-reds.md](known-tip-reds.md).

| Criterion | Status | In one line |
| --- | --- | --- |
| 1. The specification holds | fail | 9,169 cases; 1,128 carry a `cells` marker (1,113 to do, 15 accepted divergences) |
| 2. Nothing silently missing | gap | 98 schema gaps; 11 docs examples known to fail; one silent wrong value routed (fractionInput) |
| 3. Every consumer on the core API | gap | #2930 and #2934 open; 7 of 260 parity rows open |
| 4. Students' work is safe | fail | 25 marked cases fail at a reload, none of them only there |
| 5. No known crash from author input | fail | The nightly fuzzer on `main` failed its last 11 runs (12-20 to 12-30); its panics are with stream C4 |
| 6. Not worse for students | pass | CI's Viewer Perf on `07c918b1b`: first render 0.32×, drag 0.02×, key 0.04×, Enter 0.85× |
| The wasm's size | pass, at the edge | CI on `07c918b1b`: 9,752.3 kB raw (98.9% of the ceiling), 2,657.3 kB brotli (99.1%) |
| Long-session memory | pass | CI's Checks job, which runs the session check, is green on `07c918b1b` |
| Load time against the merge base | pass | CI's perf gate on `07c918b1b`: 1.00 to 1.08 times (limit 1.2) |
| Exact counts of the core's work | pass | Re-recorded in `b9a0f45b7` after b5c0a7a60 took back about 2,020 allocations per 1,000 |

## 1. The specification holds: fail

- **Cases** (Pass 48, on `3e5dab666`): 31,502 tests in the principles directory pass and 1 fails,
  `inputBoxes.test.ts` (cells): it expects no error and a 0px box for `minComponentWidth="-5"`, where
  `docs/tags/matrixInput.md` and `fractionInput.md` want an error at the attribute. It came with main's
  #5883; it is with the maintainer.
  - On cells: 16 drifts in lists.md and names.md re-recorded on `014f9ac8b` (`3f464b464`), most of them
    e5d693855's `w0203` going from a warning to an error (#3311).
  - fractionInput.md: since 49d18c33a (#4905) an extend of a fraction input inside a `<conditionalContent>`
    doesn't follow its source, where it used to be refused loudly. Routed; the marker is held.
- **Markers:** 1,128 of 9,169 on `6ece5d169`; Pass 46 had 1,464 of 8,908 (the baseline after #5194 is
  740). Accepted divergences: 15. The JavaScript core has 3,070. `node scripts/cells-markers.mjs` gives
  the table.
- **Tag coverage:** 70 of the 272 schema tags have neither a page in `docs/tags` nor an entry in
  [removed-in-0.8.md](removed-in-0.8.md), as at Pass 46.
- **Divergence list:** the maintainer hasn't reviewed a single list yet.

## 2. Nothing an author can write is silently missing: gap

- **Audit:** P1's audit (not re-run) found no silent gap and 11 loud core gaps, all assigned.
- **Silent values:** the fractionInput.md extend above is one, routed to its author.
- **Properties and attributes:** `schema-gaps.txt` has 98 entries, down from 109.
- **Docs examples** (on `3e5dab666`): 4,936 of 4,936. The cells known failures are now 11 expectation
  records; no example fails to load.

## 3. Every consumer on the core API: gap

- **Parity rows:** [CORE-REQUESTS.md](../../test-cypress/parity/CORE-REQUESTS.md) has 260 rows. By what
  each row says, 7 are open:
  - 119 and 120 (`<animateFromSequence>`'s triggerWith), now marked for the core.
  - 140 (`\prod`/`\sum` in the math-expressions crate).
  - 187 (partly fixed).
  - 234, waiting on spec #4807.
  - 259 (a `<ref>`'s `activityId` is refused) and 260 (an unnamed `<matching>`'s event names it by an id
    that changes each load), both new from P1's #4019 rechecks.
  - Row 151 passes under alpha.2 (stream I); 257 is done; 258 was closed by 93d4442b.
- **#4019 rechecks** (P1, on `eccc729ab`, Chromium and Cypress): #3879 fixed (a forAnswer input's border
  after a submission), #4227 fixed (a styleNumber text colour in a graph), and #3346's renderer parts fixed
  (showCoordsWhenDragging, one recorded move per drag, clicks). Points aren't keyboard-reachable in either
  viewer, which is parity. The earlier rechecks ran on shas before these fixes.
- **Parity lock** (on `054b65176`): 62 documents, 47 identical, no new difference.
- **Issues:** #2930 (UI strings through `@doenet/i18n`), #2934 (porting the behavioural specs) and #2868
  (the prototype viewer becomes the viewer) are open.
- **What a host receives** (`doenetml-worker`, on `3e5dab666`): `test/events.test.ts` 146 of 146 and
  `test/worker.test.ts` 87 of 87. A `Diagnostic` is made only in the compile.
- **Checkpoint CI:** on `07c918b1b`, 29 jobs succeeded, 1 was skipped, and 2 failed: Principle cases
  (`inputBoxes.test.ts`, above) and Test Worker JS group4 (`pretextParity.test.ts`, `reference/option.mdx`:
  random selections that differ from JS after a docs rewrite; C10 is porting alea).
- **Native tests:** cargo had 5 failures on `3e5dab666`, from dace10490 and db25812d3 (#5180 infos),
  fixed by C12's fb978315. `tests/grown_list.rs:204` fails since e5d693855: after a grow `<and>$r</and>`
  shows "" where a fresh load shows "false". Routed.

## 4. Students' work is safe: fail

- **Reloads:** 25 marked cases name a failure at a reload, down from 35 at Pass 46. None fails only there:
  each also fails before its first reload (checked at Pass 47 on all 28 then).
- **Saving** (stream 7, 12-26, not re-run): the unmarked cases with steps keep every value through a save
  and reload after each step.
- **Clean slate:** decided on 2026-12-16. Nothing to check.

## 5. No known crash from author input: fail

- **Fuzzer:** it has failed on `main` every night from 12-20 to 12-30; the last clean run was 12-19. The
  12-31 run is due at about 06:45 UTC. On 12-30 (`887ce3355`):
  - `load_and_tick` and `load_json` panic at `compile/stages/plan/copies.rs:1317`.
  - `load_binary` panics at `compile/read/reader.rs:353`.
  - `math_text` passes.

  All are stream C4's. Two clean weeks are needed.
- **Reproducing:** the crash inputs exist only in the run's artifacts, which a cloud session can't
  download.

## 6. Not worse for students: pass

CI's Viewer Perf on `07c918b1b`, as the median of cells over JS across 8 documents:

| Measure | Cells / JS | Slower |
| --- | --- | --- |
| First render | 0.32× | — |
| Drag | 0.02× | — |
| Key | 0.04× | — |
| Action | 1.00× | — |
| Enter | 0.85× | — |

Enter is back under JS (it was 1.01× on `6e0d7bb9e`, slower on 2 of 3). W's fuller evidence is in
[criterion-6.md](../../doenetml-prototype/docs/criterion-6.md), on `b05973408`.

## Speed of a load

- **Against the merge base** (CI on `07c918b1b`): 1.00 to 1.08 times. #5888's earlier run (`3fcc2ff63`) had
  depth-1000 at 1.24×, a 10 ms case. Locally the rise from `1933a2ab4` was +4.9% in instructions (callgrind),
  of which 0d7cb03bd and b53b3acae's name maps were about a third; b5c0a7a60 takes that back.
- **Exact counts:** re-recorded on `f959f8b75` in `b9a0f45b7`; depth-1000 `load_allocs` 52,434 → 50,411.

## Size, for trimming after exit

On `07c918b1b` the wasm is 9,752.3 kB raw and 2,657.3 kB brotli: +333.9 kB raw and +93.7 kB
brotli over `6e0d7bb9e`, at 98.9% and 99.1% of the ceilings (9,856.8 / 2,682.7 kB). The maintainer has
authorized raising them, with a reason, when a push crosses one. Eager JavaScript is 4,820.4 kB raw
(95.1%) and 1,116.2 kB brotli (95.1%).
