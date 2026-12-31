# Coverage: 2026-12-22-claude-cloud-ff6ba684f

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v4990 x64, Node v22.23.5); commit `ff6ba684f`; 2026-12-22.

Builds: JS: source, bundled by src/bundle-driver.mjs; cells: wasm-pack --release (npm run build -w packages/cells-core).

Notes: cloud container, 4 cores, nothing else running; stream 1's exit-criterion-6 check

What each core can run: every fixture of the run, synthetic and real. ✓ means it loaded, ticked and left the values the fixture expects; a real document has no value check. ✗ gives the values that were wrong. A timeout is 120 s for the load, 15 s for a tick.

| Fixture | JS | cells |
|---|---|---|
| depth-1000 | ✓ | ✓ |
| depth-10000 | ✓ | ✓ |
| depth-100000 | skipped: its load at 10,000 took 92 s | ✓ |
| breadth-1000 | ✓ | ✓ |
| breadth-10000 | ✓ | ✓ |
| breadth-100000 | skipped: its load at 10,000 took 103 s | ✓ |
| inversion-1000 | ✓ | ✓ |
| inversion-10000 | error at tick: killed by SIGSEGV | ✓ |
| inversion-100000 | skipped: error at tick at 10,000 | ✓ |
| symbolic-1000 | ✓ | ✓ |
| symbolic-10000 | error at load: killed by SIGSEGV | ✓ |
| symbolic-100000 | skipped: error at load at 10,000 | ✓ |
| rebuild-1000 | ✓ | ✓ |
| rebuild-10000 | skipped: its load at 1,000 took 23 s | ✓ |
| rebuild-100000 | skipped: its load at 1,000 took 23 s | ✗ r[99999].h did not resolve |
| crowd-1000 | ✓ | ✓ |
| crowd-10000 | timeout at load | ✓ |
| crowd-100000 | skipped: timeout at load at 10,000 | ✓ |
| follow-1000 | ✓ | ✓ |
| follow-10000 | timeout at load | ✓ |
| follow-100000 | skipped: timeout at load at 10,000 | ✓ |
| discrete-sir | ✓ (no value check) | ✓ (no value check) |
| dot-plot-4 | ✓ unchecked (the check ran out of time) | ✓ unchecked (the check ran out of time) |
| dot-plot-drag-50 | unsupported at tick: target Ps[1].P did not resolve | ✓ unchecked (the check ran out of time) |
| hardware-assignment-2 | ✓ unchecked (the check ran out of time) | ✓ unchecked (the check ran out of time) |
| homework | ✓ (no value check) | ✓ (no value check) |
| lesson | ✓ (no value check) | ✓ (no value check) |
| measures-of-spread | ✓ (no value check) | ✓ (no value check) |
| sir | ✓ (no value check) | ✓ (no value check) |
| textbook | ✓ (no value check) | ✓ (no value check) |
| unit-circle-labeling | ✓ (no value check) | ✓ (no value check) |
| venn | ✓ (no value check) | ✓ (no value check) |
