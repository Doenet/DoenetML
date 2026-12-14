# Coverage: 2026-12-11-claude-cloud-8b37910

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v1523 x64, Node v22.23.5); commit `8b37910`; 2026-12-11.

Builds: JS: source, bundled by src/bundle-driver.mjs; Rust: wasm-pack --release, without logging features; cells: wasm-pack --release (npm run build -w packages/cells-core).

Notes: Run in a Claude Code cloud container (4 vCPUs of a shared Intel Xeon host, 16 GB), not a dedicated machine: other tenants' load can move a number by several percent. The Node layer was pinned to two of the four vCPUs (taskset) while native load measurements for packages/cells-core/docs/load-cost.md ran on the other two; each measurement is one process on one thread. The container's network policy blocks cdn.jsdelivr.net, so the JS core has no browser column (its standalone bundle fetches prefigure's pyodide wheels from there at build time), and the browser layer served MathJax 4 and its font from unpacked npm tarballs (BENCH_NPM_MIRROR), without the network's latency. Chromium is Playwright's headless shell 1243 (BENCH_CHROMIUM).

What each core can run: every fixture of the run, synthetic and real. ✓ means it loaded, ticked and left the values the fixture expects; a real document has no value check. ✗ gives the values that were wrong. A timeout is 120 s for the load, 15 s for a tick.

| Fixture | JS | Rust | cells |
|---|---|---|---|
| depth-1000 | ✓ | ✓ | ✓ |
| depth-10000 | ✓ unchecked (the check ran out of time) | error at load: unreachable | ✓ |
| depth-100000 | skipped: its load at 10,000 took 99 s | skipped: error at load at 10,000 | ✓ |
| breadth-1000 | ✓ | ✓ | ✓ |
| breadth-10000 | ✓ | error at load: unreachable | ✓ |
| breadth-100000 | skipped: its load at 10,000 took 101 s | skipped: error at load at 10,000 | ✓ |
| inversion-1000 | ✓ | ✗ c0 = -998, expected -994; c999 = 1, expected 5 | ✓ |
| inversion-10000 | error at tick: killed by SIGSEGV | error at load: unreachable | ✓ |
| inversion-100000 | skipped: error at tick at 10,000 | skipped: error at load at 10,000 | ✓ |
| symbolic-1000 | ✓ | timeout at tick | ✓ |
| symbolic-10000 | error at load: killed by SIGSEGV | skipped: timeout at tick at 1,000 | ✓ |
| symbolic-100000 | skipped: error at load at 10,000 | skipped: timeout at tick at 1,000 | ✓ |
| rebuild-1000 | ✓ | ✗ r[999].h did not resolve | ✓ |
| rebuild-10000 | skipped: its load at 1,000 took 22 s | ✗ r[9999].h did not resolve | ✓ |
| rebuild-100000 | skipped: its load at 1,000 took 22 s | ✗ r[99999].h did not resolve | ✗ r[99999].h did not resolve |
| crowd-1000 | ✓ | ✓ | ✓ |
| crowd-10000 | timeout at load | error at load: unreachable | ✓ |
| crowd-100000 | skipped: timeout at load at 10,000 | skipped: error at load at 10,000 | ✓ |
| follow-1000 | ✓ | ✓ | ✓ |
| follow-10000 | timeout at load | error at load: unreachable | ✓ |
| follow-100000 | skipped: timeout at load at 10,000 | skipped: error at load at 10,000 | ✓ |
| homework | ✓ (no value check) | unsupported at tick: typing into a mathInput (the Rust core has no mathInput) | ✓ (no value check) |
| lesson | ✓ (no value check) | ✓ (no value check) | ✓ (no value check) |
| sir | ✓ (no value check) | ✓ (no value check) | ✓ (no value check) |
| venn | ✓ (no value check) | unsupported at tick: action triggerActions in the Rust core | ✓ (no value check) |
