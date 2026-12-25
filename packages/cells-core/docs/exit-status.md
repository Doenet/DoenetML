# Exit status: where `claude/cells-exit` stands against the exit criteria

Measured 2026-12-25 against [exit-criteria.md](exit-criteria.md), at 10:30 to 11:00 UTC on
`05ad4781c` unless a line names another commit. All runs are local, on cloud containers: CI has
finished no run of the branch since 12-22. The integrator (stream 14) replaces this file at each
six-hourly re-check. Streams S and W measured what is marked with their letter. Reds on the tip are
in [known-tip-reds.md](known-tip-reds.md).

| Criterion                           | Status | In one line                                                                                              |
| ----------------------------------- | ------ | -------------------------------------------------------------------------------------------------------- |
| 1. The specification holds          | fail   | 5,475 cases; 709 carry a `cells` marker: 576 to do, 133 accepted divergences                             |
| 2. Nothing silently missing         | gap    | 159 schema gaps; 59 docs examples known to fail                                                          |
| 3. Every consumer on the core API   | fail   | #2934 and #2930 open; 10 of 245 parity rows open (S); no API test for printing, the docs site, the editor |
| 4. Students' work is safe           | fail   | The `submitted` event loses responses; 43 marked cases fail at or after a reload                         |
| 5. No known crash from author input | fail   | The nightly fuzzer on `main` failed its last 4 runs                                                      |
| 6. Not worse for students           | pass   | Faster or equal wherever comparable (W)                                                                  |
| The wasm's size                     | fail   | 9,195.9 kB raw and 2,567.8 kB brotli, both about 0.2% over their ceilings; stream 6 has a cut in testing |
| Long-session memory                 | pass   | 131 of 138 pages; no core leaves a byte behind                                                           |
| Exact counts of the core's work     | fail   | `load_peak_bytes` on refs and `load_bytes` on coords grow for each element; see known-tip-reds.md        |

## 1. The specification holds: fail

- **Cases:** no unmarked failure among the 5,475. The JavaScript core has 1,237 markers.
- **Markers:** 709, from 788 at 05:45 on the same day and 1,404 on 12-23.
- **Tag coverage:** 142 of the 272 schema tags have neither a page in `docs/tags` nor an entry in
  [removed-in-0.8.md](removed-in-0.8.md). [tags-without-a-page.md](tags-without-a-page.md) lists
  them with what each needs.
- **Divergence list:** there is no single list reviewed by the maintainer yet.

## 2. Nothing an author can write is silently missing: gap

- **Properties and attributes:** `schema-gaps.txt` has 159 entries.
- **Docs examples:** 59 known failures. Three more fail and are with their owners.

## 3. Every consumer on the core API: fail

- **Component specs** (S, on `267d00acb`): of 153 cases, 130 are covered, 1 is blocked by #2930, and
  the rest are kept or JS-only.
- **End-to-end specs:** the port (#2934) is open.
- **Parity rows** (S): of 245, 216 are fixed on the core side and 121 of those checked gone; 19 are
  closed otherwise; 10 are open, each with an owner.
- **Parity lock** (on `39389c647`): 62 documents, no difference without a record.
- **PreTeXt export:** 1,838 examples; 3 are worse than recorded, 14 records were removed.
- **Pruned loads:** the viewer loads pruned, the spec runner doesn't. On `39389c647` 9 documents
  differ, 2 of them really, and `a53fa3e1b` fixed those.
- **Other consumers** (S): headless grading, the language server and PreTeXt export have an API test.
  Printing, the docs site and the editor don't.

## 4. Students' work is safe: fail

- **What a host receives** (on `39389c647`, 29 documents, compared with the JavaScript core's): a
  matching, a `selectMultiple` choice and an answer whose only input is a list store a wrong or empty
  response. The code for the matching is the same on `main`. The scores agree. Stream 2b has it.
- **Reloads:** 43 marked cases fail at or after a reload, 2 of them by decision. All but 1 also fail
  before it. Five of the six cases named here on 12-23 pass now (S).
- **Clean slate:** decided (2026-12-16). Nothing to check.

## 5. No known crash from author input: fail

- **Fuzzer:** it failed on 12-22, 12-23, 12-24 and 12-25, the last time in `load_json`. Two clean weeks
  are needed.
- **Open issues:** the documents of the 7 "stops the core" issues load: #3746, #3913, #4230, #4348,
  #4579, #4591 and #4595. The fuzzer's #3775, #3776 and #4213 are open.
- **On `39389c647`:** no panic in a debug load of 7,560 cases and docs examples, none in the cases with
  overflow checks, and none in 206,207 random everyday documents. Of those, 88 are refused whole and
  1,084 have a `cells-internal`.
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
