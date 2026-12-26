# Exit status: where `claude/cells-exit` stands against the exit criteria

Measured 2026-12-25 against [exit-criteria.md](exit-criteria.md), at 20:40 to 22:20 UTC on `9cebb1b9a`
unless a line names another commit. The runs are local, on cloud containers. CI's "Cells core" workflow
has begun to finish on the branch, with failures; its "CI" workflow is still cancelled by each new push.
The integrator (stream 14) replaces this file at each six-hourly re-check. Streams S and W measured
what is marked with their letter. Reds on the tip are
in [known-tip-reds.md](known-tip-reds.md).

| Criterion                           | Status | In one line                                                                                              |
| ----------------------------------- | ------ | -------------------------------------------------------------------------------------------------------- |
| 1. The specification holds          | fail   | 5,478 cases; 499 carry a `cells` marker: 353 to do, 146 accepted divergences |
| 2. Nothing silently missing         | gap    | 158 schema gaps; 42 docs examples known to fail |
| 3. Every consumer on the core API | gap | #2930 open; 10 of 245 parity rows open (S) |
| 4. Students' work is safe           | fail   | 29 marked cases fail at a reload, none of them only there |
| 5. No known crash from author input | fail   | The nightly fuzzer on `main` failed its last 4 runs                                                      |
| 6. Not worse for students           | pass   | Faster or equal wherever comparable (W)                                                                  |
| The wasm's size | pass | On `9c2382dd4`: 9,057.9 kB raw (98.7% of the ceiling), 2,557.0 kB brotli (99.7%) |
| Long-session memory | pass | 113 of 138 pages; no core leaves a byte behind |
| Load time against `main` | pass | Local gate on `9c2382dd4`: 1.14 times at most (limit 1.2); CI hasn't confirmed it |
| Exact counts of the core's work | gap | Allocations grew for each element since checkpoint C; see below |

## 1. The specification holds: fail

- **Cases:** one unmarked failure among the 5,478, a blank in a point's label, fixed in
  `c96f81de2`. The JavaScript core has 1,232 markers.
- **Markers:** 499, from 605 at 16:30, 709 at 10:30 and 788 at 05:45 on the same day, and 1,404 on 12-23.
- **Tag coverage:** 142 of the 272 schema tags have neither a page in `docs/tags` nor an entry in
  [removed-in-0.8.md](removed-in-0.8.md). [tags-without-a-page.md](tags-without-a-page.md) lists
  them with what each needs.
- **Divergence list:** there is no single list reviewed by the maintainer yet.

## 2. Nothing an author can write is silently missing: gap

- **Properties and attributes:** `schema-gaps.txt` has 158 entries.
- **Docs examples:** 42 known failures, and no other fails (4,966 checks).
- **Compared with JavaScript** (stream 19, on `e8e7183bd`, 5,538 documents, pruned): 4,097 the same, 130
  refused loudly, and 133 different in silence (114 in what shows, 11 in a component's kind, 8 in
  credit). None of the 8 is a fault of the cells core; the 114 aren't all judged. The other 1,178 are set
  aside, mostly by a script: random draws, the harness, diagnostics.

## 3. Every consumer on the core API: gap

- **Component specs** (S, on `267d00acb`): of 153 cases, 130 are covered, 1 is blocked by #2930, and
  the rest are kept or JS-only.
- **End-to-end specs** (W, #2934): every source case is ported or settled, by the title-level map in
  [cypress-specs.md](../../doenetml-prototype/docs/cypress-specs.md) §5.3.
- **Parity rows** (S): of 245, 216 are fixed on the core side and 121 of those checked gone; 19 are
  closed otherwise; 10 are open, each with an owner.
- **Parity lock**: 62 documents, no difference without a record.
- **PreTeXt export:** 1,838 examples, none worse than recorded.
- **Pruned loads:** the viewer loads pruned, the spec runner doesn't. The two differ in nothing a reader
  sees: what is left is generated ids, and one case whose steps the pruned document refuses to run.
- **Other consumers:** headless grading, the language server and PreTeXt export have an API test (S). W
  added one each for printing (`a35a77f3c`), the docs site (`c7fa1d7db`) and the editor (`584868a0b`);
  stream 14 hasn't run the last two, which need Cypress.

## 4. Students' work is safe: fail

- **What a host receives** (29 documents, compared with the JavaScript core's): every `submitted` event
  is the same. On `9cebb1b9a` no event of any kind differs.
- **Reloads:** 29 marked cases name a failure at a reload. None fails only there: each fails before the
  reload too. Five of the six cases named here on 12-23 pass now (S).
- **Saving** (stream 7, on `858d81688` with the fixes of #4420 and #4515): the unmarked cells cases with
  steps, about 2,090, run again with a save and reload after the load and after each step. No value is
  lost or changed; 6 lose the info a click gave, which belongs to the click, and 1 has an unentered edit
  that the reload enters (SAVING-2.4). Not covered: about 55 cases with unentered edits, waits or style
  overrides, and the cases with a cells marker.
- **Clean slate:** decided (2026-12-16). Nothing to check.

## 5. No known crash from author input: fail

- **Fuzzer:** it failed on 12-22, 12-23, 12-24 and 12-25, the last time in `load_json`. Two clean weeks
  are needed.
- **Open issues,** each checked on `f1b4322fe`: #3746, #3913, #4213, #4230, #4348, #4579, #4591 and #4595
  no longer stop the core. #3775 and #3776 are not confirmed: three of the fuzzer's inputs are only in
  run artifacts, which stream 14 can't download.
- **Panics:** none in a debug load of 7,563 cases and docs examples, and none in the cases on a wasm with
  debug asserts and overflow checks. 107,272 random everyday documents found one: a `<collect>` from an
  answer beside it, in a section that another extends, in a `<select>`. It isn't in
  checkpoint C, and that document loads on `75c29d1c4`. One more is known on `0cda39d77`, in the schema export (`4be94c0e2`); whether an author
  can reach it isn't known.
- **Renderer** (W, on `de670421`): every case, docs example and tag alone, and about 36,000 fuzzed
  documents, with only environment findings left.

## 6. Not worse for students: pass

W's evidence is in
[packages/doenetml-prototype/docs/criterion-6.md](../../doenetml-prototype/docs/criterion-6.md), on
`b05973408`.

- **First render:** first paint 0.20 to 0.36 times the JavaScript viewer's, interactive 0.47 to 0.76.
  The first math on a warm homework load reads 1.10, within overlapping ranges.
- **Drags:** 0.05 to 0.14 times, up to 100 points. At 1,000 points the JavaScript viewer times out and
  the cells viewer misses the 16 ms frame.
- **Memory:** 75 MB for each extra viewer against 194 MB. The 20 MB budget is not part of the criterion.

## Speed of a load

- **Against `main`** (`7f1a486ff`, local, `9c2382dd4`): 1.14 times for breadth-1000, 1.13 for refs-1000 and
  less elsewhere; the gate allows 1.2. CI's own runs gave 1.22 for breadth on `a3e1c630b`, before the fix.
- **Against checkpoint B** (`511379c74`, local, `9cebb1b9a`): up to 1.11 times, within every limit.
- **The largest cause is fixed:** `10ee12bf5` resolved each reference four times; `f58e07eda` ends it. On
  `0cf531a9f` breadth-1000 takes 1.12 times `main`'s instructions, where `75c29d1c4` took 1.22. CI's gate
  hasn't confirmed it yet.
- **Allocations:** since checkpoint C, breadth makes 1 more for each element (`9905df262`, #4819), not
  accepted. The 6 more of `10ee12bf5` are gone.
