# Comparison: 2026-12-11-claude-cloud-8b37910

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v1523 x64, Node v22.23.5); commit `8b37910`; 2026-12-11.

Builds: JS: source, bundled by src/bundle-driver.mjs; Rust: wasm-pack --release, without logging features; cells: wasm-pack --release (npm run build -w packages/cells-core).

Notes: Run in a Claude Code cloud container (4 vCPUs of a shared Intel Xeon host, 16 GB), not a dedicated machine: other tenants' load can move a number by several percent. The Node layer was pinned to two of the four vCPUs (taskset) while native load measurements for packages/cells-core/docs/load-cost.md ran on the other two; each measurement is one process on one thread. The container's network policy blocks cdn.jsdelivr.net, so the JS core has no browser column (its standalone bundle fetches prefigure's pyodide wheels from there at build time), and the browser layer served MathJax 4 and its font from unpacked npm tarballs (BENCH_NPM_MIRROR), without the network's latency. Chromium is Playwright's headless shell 1243 (BENCH_CHROMIUM).

Every core side by side, one row per shape and size. The JS column gives its time; every other column gives how many times faster or slower that core is than JS, with its own time under it. The shapes and what they exercise are in [METHOD.md](../../../METHOD.md).

- **Tick** is the median time of the shape's primary action, less the core's adapter floor (below). ‡: a tick within twice its floor, so its own time is below what the adapter lets us see; the ratio is then a bound ("> N×") taken from that floor.
- **> 15 s**: the core did not finish one tick in 15 s, or **> 120 s** its load in 120 s; a ratio against it is a bound ("≥ N×"). †: a value that was not checked, because its core did not finish or its check ran out of time. A core whose load did not finish has no tick.
- **not comparable**: the core finished, but its values after the check step are wrong. **—**: the core cannot run the shape, or was not tried at that size after failing a smaller one (see [coverage](coverage.md)).

Adapter floor (the drag on a document of one free point): JS 3.93 ms, Rust 90 µs, cells 26 µs.

## Tick

| Shape | Size | JS | Rust | cells |
|---|---|---|---|---|
| depth | 1,000 | **998 ms** | **13× faster**<br><sub>79 ms</sub> | **19,368× faster**<br><sub>52 µs</sub> |
| depth | 10,000 | **9.5 s (unchecked)** † | —<br><sub>error: unreachable</sub> | **26,848× faster** †<br><sub>0.36 ms</sub> |
| depth | 100,000 | —<br><sub>skipped: its load at 10,000 took 99 s</sub> | —<br><sub>skipped: error at load at 10,000</sub> | **3.11 ms** |
| breadth | 1,000 | **631 ms** | **16× faster**<br><sub>40 ms</sub> | **17,624× faster**<br><sub>36 µs</sub> |
| breadth | 10,000 | **8.4 s** | —<br><sub>error: unreachable</sub> | **27,896× faster**<br><sub>0.30 ms</sub> |
| breadth | 100,000 | —<br><sub>skipped: its load at 10,000 took 101 s</sub> | —<br><sub>skipped: error at load at 10,000</sub> | **2.93 ms** |
| inversion | 1,000 | **1.2 s** | not comparable<br><sub>c0 = -998, expected -994; c999 = 1, expected 5</sub> | **16,838× faster**<br><sub>69 µs</sub> |
| inversion | 10,000 | —<br><sub>error: killed by SIGSEGV</sub> | —<br><sub>error: unreachable</sub> | **0.54 ms** |
| inversion | 100,000 | —<br><sub>skipped: error at tick at 10,000</sub> | —<br><sub>skipped: error at load at 10,000</sub> | **3.67 ms** |
| symbolic | 1,000 | **560 ms** | **≥ 27× slower** †<br><sub>> 15 s</sub> | **16× faster**<br><sub>36 ms</sub> |
| symbolic | 10,000 | —<br><sub>error: killed by SIGSEGV</sub> | —<br><sub>skipped: timeout at tick at 1,000</sub> | **336 ms** |
| symbolic | 100,000 | —<br><sub>skipped: error at load at 10,000</sub> | —<br><sub>skipped: timeout at tick at 1,000</sub> | **3.6 s** |
| rebuild | 1,000 | **5.3 s** | not comparable<br><sub>r[999].h did not resolve</sub> | **501× faster**<br><sub>11 ms</sub> |
| rebuild | 10,000 | —<br><sub>skipped: its load at 1,000 took 22 s</sub> | not comparable<br><sub>r[9999].h did not resolve</sub> | **126 ms** |
| rebuild | 100,000 | —<br><sub>skipped: its load at 1,000 took 22 s</sub> | not comparable<br><sub>r[99999].h did not resolve</sub> | not comparable<br><sub>r[99999].h did not resolve</sub> |
| crowd | 1,000 | **25 ms** | **> 281× faster** ‡<br><sub>< 90 µs (floor)</sub> | **> 960× faster** ‡<br><sub>< 26 µs (floor)</sub> |
| crowd | 10,000 | —<br><sub>load > 120 s</sub> | —<br><sub>error: unreachable</sub> | **0.17 ms** |
| crowd | 100,000 | —<br><sub>skipped: timeout at load at 10,000</sub> | —<br><sub>skipped: error at load at 10,000</sub> | **1.25 ms** |
| follow | 1,000 | **1.2 s** | **18× faster**<br><sub>65 ms</sub> | **> 45,359× faster** ‡<br><sub>< 26 µs (floor)</sub> |
| follow | 10,000 | —<br><sub>load > 120 s</sub> | —<br><sub>error: unreachable</sub> | **0.13 ms** |
| follow | 100,000 | —<br><sub>skipped: timeout at load at 10,000</sub> | —<br><sub>skipped: error at load at 10,000</sub> | **1.26 ms** |

## Load

| Shape | Size | JS | Rust | cells |
|---|---|---|---|---|
| depth | 1,000 | **10 s** | **4.4× faster**<br><sub>2.3 s</sub> | **21× faster**<br><sub>494 ms</sub> |
| depth | 10,000 | **99 s** | —<br><sub>error: unreachable</sub> | **59× faster**<br><sub>1.7 s</sub> |
| depth | 100,000 | —<br><sub>skipped: its load at 10,000 took 99 s</sub> | —<br><sub>skipped: error at load at 10,000</sub> | **13 s** |
| breadth | 1,000 | **8.1 s** | **4.3× faster**<br><sub>1.9 s</sub> | **25× faster**<br><sub>318 ms</sub> |
| breadth | 10,000 | **101 s** | —<br><sub>error: unreachable</sub> | **65× faster**<br><sub>1.6 s</sub> |
| breadth | 100,000 | —<br><sub>skipped: its load at 10,000 took 101 s</sub> | —<br><sub>skipped: error at load at 10,000</sub> | **18 s** |
| inversion | 1,000 | **7.7 s** | not comparable<br><sub>c0 = -998, expected -994; c999 = 1, expected 5</sub> | **22× faster**<br><sub>348 ms</sub> |
| inversion | 10,000 | **90 s** | —<br><sub>error: unreachable</sub> | **55× faster**<br><sub>1.6 s</sub> |
| inversion | 100,000 | —<br><sub>skipped: error at tick at 10,000</sub> | —<br><sub>skipped: error at load at 10,000</sub> | **16 s** |
| symbolic | 1,000 | **5.4 s** | **5.8× slower**<br><sub>31 s</sub> | **7.1× faster**<br><sub>759 ms</sub> |
| symbolic | 10,000 | —<br><sub>error: killed by SIGSEGV</sub> | —<br><sub>skipped: timeout at tick at 1,000</sub> | **2.5 s** |
| symbolic | 100,000 | —<br><sub>skipped: error at load at 10,000</sub> | —<br><sub>skipped: timeout at tick at 1,000</sub> | **24 s** |
| rebuild | 1,000 | **22 s** | not comparable<br><sub>r[999].h did not resolve</sub> | **147× faster**<br><sub>147 ms</sub> |
| rebuild | 10,000 | —<br><sub>skipped: its load at 1,000 took 22 s</sub> | not comparable<br><sub>r[9999].h did not resolve</sub> | **461 ms** |
| rebuild | 100,000 | —<br><sub>skipped: its load at 1,000 took 22 s</sub> | not comparable<br><sub>r[99999].h did not resolve</sub> | not comparable<br><sub>r[99999].h did not resolve</sub> |
| crowd | 1,000 | **8.7 s** | **6.4× faster**<br><sub>1.4 s</sub> | **20× faster**<br><sub>436 ms</sub> |
| crowd | 10,000 | **> 120 s** | —<br><sub>error: unreachable</sub> | **≥ 95× faster** †<br><sub>1.3 s</sub> |
| crowd | 100,000 | —<br><sub>skipped: timeout at load at 10,000</sub> | —<br><sub>skipped: error at load at 10,000</sub> | **15 s** |
| follow | 1,000 | **11 s** | **1.6× faster**<br><sub>6.7 s</sub> | **32× faster**<br><sub>328 ms</sub> |
| follow | 10,000 | **> 120 s** | —<br><sub>error: unreachable</sub> | **≥ 70× faster** †<br><sub>1.7 s</sub> |
| follow | 100,000 | —<br><sub>skipped: timeout at load at 10,000</sub> | —<br><sub>skipped: error at load at 10,000</sub> | **27 s** |

## Memory

After the load: the growth of the JS heap and, under it, the size of the core's wasm linear memory (which never shrinks). Two kinds of memory, so no ratio.

| Shape | Size | JS | Rust | cells |
|---|---|---|---|---|
| depth | 1,000 | heap +173 MB<br><sub>wasm 7.5 MB</sub> | heap +0.0 MB<br><sub>wasm 295 MB</sub> | heap +4.1 MB<br><sub>wasm 6.0 MB</sub> |
| depth | 10,000 | heap +1593 MB<br><sub>wasm 67 MB</sub> |  | heap +21 MB<br><sub>wasm 48 MB</sub> |
| depth | 100,000 |  |  | heap +187 MB<br><sub>wasm 399 MB</sub> |
| breadth | 1,000 | heap +172 MB<br><sub>wasm 8.3 MB</sub> | heap +0.0 MB<br><sub>wasm 373 MB</sub> | heap +4.5 MB<br><sub>wasm 7.8 MB</sub> |
| breadth | 10,000 | heap +1594 MB<br><sub>wasm 74 MB</sub> |  | heap +25 MB<br><sub>wasm 51 MB</sub> |
| breadth | 100,000 |  |  | heap +223 MB<br><sub>wasm 573 MB</sub> |
| inversion | 1,000 | heap +173 MB<br><sub>wasm 7.5 MB</sub> | heap +0.0 MB<br><sub>wasm 219 MB</sub> | heap +4.2 MB<br><sub>wasm 5.9 MB</sub> |
| inversion | 10,000 | heap +1598 MB<br><sub>wasm 67 MB</sub> |  | heap +21 MB<br><sub>wasm 49 MB</sub> |
| inversion | 100,000 |  |  | heap +187 MB<br><sub>wasm 404 MB</sub> |
| symbolic | 1,000 | heap +115 MB<br><sub>wasm 8.3 MB</sub> | heap +0.0 MB<br><sub>wasm 1264 MB</sub> | heap +4.4 MB<br><sub>wasm 7.4 MB</sub> |
| symbolic | 10,000 |  |  | heap +24 MB<br><sub>wasm 57 MB</sub> |
| symbolic | 100,000 |  |  | heap +215 MB<br><sub>wasm 542 MB</sub> |
| rebuild | 1,000 | heap +442 MB<br><sub>wasm 6.5 MB</sub> | heap +1.8 MB<br><sub>wasm 1.3 MB</sub> | heap +2.2 MB<br><sub>wasm 10 MB</sub> |
| rebuild | 10,000 |  | heap +1.8 MB<br><sub>wasm 1.3 MB</sub> | heap +2.2 MB<br><sub>wasm 65 MB</sub> |
| rebuild | 100,000 |  | heap +1.8 MB<br><sub>wasm 1.3 MB</sub> | heap +2.2 MB<br><sub>wasm 65 MB</sub> |
| crowd | 1,000 | heap +216 MB<br><sub>wasm 12 MB</sub> | heap +0.0 MB<br><sub>wasm 355 MB</sub> | heap +4.1 MB<br><sub>wasm 4.9 MB</sub> |
| crowd | 10,000 |  |  | heap +21 MB<br><sub>wasm 33 MB</sub> |
| crowd | 100,000 |  |  | heap +186 MB<br><sub>wasm 294 MB</sub> |
| follow | 1,000 | heap +248 MB<br><sub>wasm 19 MB</sub> | heap +0.0 MB<br><sub>wasm 2388 MB</sub> | heap +6.0 MB<br><sub>wasm 5.9 MB</sub> |
| follow | 10,000 |  |  | heap +40 MB<br><sub>wasm 45 MB</sub> |
| follow | 100,000 |  |  | heap +375 MB<br><sub>wasm 386 MB</sub> |

<details><summary>Every measurement</summary>

| Fixture | Core | Status | Load | Tick (median, p90, n) | Floored | Heap | Wasm | Check |
|---|---|---|---|---|---|---|---|---|
| floor | JS | ok | 226 ms | 3.93 ms, 7.12 ms, 20 | yes | 7.7 MB | 1.2 MB | ok |
| floor | Rust | ok | 53 ms | 90 µs, 0.17 ms, 20 | yes | 1.7 MB | 1.2 MB | ok |
| floor | cells | ok | 151 ms | 26 µs, 0.18 ms, 20 | yes | 2.2 MB | 2.1 MB | ok |
| depth-1000 | JS | ok | 10 s | 1.0 s, 1.0 s, 3 |  | 173 MB | 7.5 MB | ok |
| depth-1000 | Rust | ok | 2.3 s | 79 ms, 99 ms, 20 |  | 0.0 MB | 295 MB | ok |
| depth-1000 | cells | ok | 494 ms | 78 µs, 0.23 ms, 20 |  | 4.1 MB | 6.0 MB | ok |
| depth-10000 | JS | ok | 99 s | 9.6 s, 13 s, 3 |  | 1593 MB | 67 MB |  |
| depth-10000 | Rust | error at load |  |  |  |  |  |  |
| depth-10000 | cells | ok | 1.7 s | 0.38 ms, 1.79 ms, 20 |  | 21 MB | 48 MB | ok |
| depth-100000 | JS | skipped: its load at 10,000 took 99 s |  |  |  |  |  |  |
| depth-100000 | Rust | skipped: error at load at 10,000 |  |  |  |  |  |  |
| depth-100000 | cells | ok | 13 s | 3.13 ms, 3.61 ms, 20 |  | 187 MB | 399 MB | ok |
| breadth-1000 | JS | ok | 8.1 s | 635 ms, 731 ms, 20 |  | 172 MB | 8.3 MB | ok |
| breadth-1000 | Rust | ok | 1.9 s | 40 ms, 49 ms, 20 |  | 0.0 MB | 373 MB | ok |
| breadth-1000 | cells | ok | 318 ms | 62 µs, 0.15 ms, 20 |  | 4.5 MB | 7.8 MB | ok |
| breadth-10000 | JS | ok | 101 s | 8.5 s, 11 s, 3 |  | 1594 MB | 74 MB | ok |
| breadth-10000 | Rust | error at load |  |  |  |  |  |  |
| breadth-10000 | cells | ok | 1.6 s | 0.33 ms, 8.43 ms, 20 |  | 25 MB | 51 MB | ok |
| breadth-100000 | JS | skipped: its load at 10,000 took 101 s |  |  |  |  |  |  |
| breadth-100000 | Rust | skipped: error at load at 10,000 |  |  |  |  |  |  |
| breadth-100000 | cells | ok | 18 s | 2.96 ms, 3.23 ms, 20 |  | 223 MB | 573 MB | ok |
| inversion-1000 | JS | ok | 7.7 s | 1.2 s, 1.6 s, 3 |  | 173 MB | 7.5 MB | ok |
| inversion-1000 | Rust | ok | 1.6 s | 0.30 ms, 0.37 ms, 20 |  | 0.0 MB | 219 MB | c0 = -998, expected -994; c999 = 1, expected 5 |
| inversion-1000 | cells | ok | 348 ms | 96 µs, 0.20 ms, 20 |  | 4.2 MB | 5.9 MB | ok |
| inversion-10000 | JS | error at tick | 90 s |  |  | 1598 MB | 67 MB |  |
| inversion-10000 | Rust | error at load |  |  |  |  |  |  |
| inversion-10000 | cells | ok | 1.6 s | 0.56 ms, 8.69 ms, 20 |  | 21 MB | 49 MB | ok |
| inversion-100000 | JS | skipped: error at tick at 10,000 |  |  |  |  |  |  |
| inversion-100000 | Rust | skipped: error at load at 10,000 |  |  |  |  |  |  |
| inversion-100000 | cells | ok | 16 s | 3.69 ms, 4.20 ms, 20 |  | 187 MB | 404 MB | ok |
| symbolic-1000 | JS | ok | 5.4 s | 564 ms, 698 ms, 20 |  | 115 MB | 8.3 MB | ok |
| symbolic-1000 | Rust | timeout at tick | 31 s |  |  | 0.0 MB | 1264 MB |  |
| symbolic-1000 | cells | ok | 759 ms | 36 ms, 41 ms, 20 |  | 4.4 MB | 7.4 MB | ok |
| symbolic-10000 | JS | error at load |  |  |  |  |  |  |
| symbolic-10000 | Rust | skipped: timeout at tick at 1,000 |  |  |  |  |  |  |
| symbolic-10000 | cells | ok | 2.5 s | 336 ms, 354 ms, 20 |  | 24 MB | 57 MB | ok |
| symbolic-100000 | JS | skipped: error at load at 10,000 |  |  |  |  |  |  |
| symbolic-100000 | Rust | skipped: timeout at tick at 1,000 |  |  |  |  |  |  |
| symbolic-100000 | cells | ok | 24 s | 3.6 s, 3.7 s, 3 |  | 215 MB | 542 MB | ok |
| rebuild-1000 | JS | ok | 22 s | 5.3 s, 5.7 s, 3 |  | 442 MB | 6.5 MB | ok |
| rebuild-1000 | Rust | ok | 68 ms | 0.28 ms, 0.70 ms, 20 |  | 1.8 MB | 1.3 MB | r[999].h did not resolve |
| rebuild-1000 | cells | ok | 147 ms | 11 ms, 12 ms, 20 |  | 2.2 MB | 10 MB | ok |
| rebuild-10000 | JS | skipped: its load at 1,000 took 22 s |  |  |  |  |  |  |
| rebuild-10000 | Rust | ok | 78 ms | 0.21 ms, 0.30 ms, 20 |  | 1.8 MB | 1.3 MB | r[9999].h did not resolve |
| rebuild-10000 | cells | ok | 461 ms | 126 ms, 139 ms, 20 |  | 2.2 MB | 65 MB | ok |
| rebuild-100000 | JS | skipped: its load at 1,000 took 22 s |  |  |  |  |  |  |
| rebuild-100000 | Rust | ok | 63 ms | 0.19 ms, 0.30 ms, 20 |  | 1.8 MB | 1.3 MB | r[99999].h did not resolve |
| rebuild-100000 | cells | ok | 422 ms | 0.39 ms, 0.57 ms, 20 |  | 2.2 MB | 65 MB | r[99999].h did not resolve |
| crowd-1000 | JS | ok | 8.7 s | 29 ms, 32 ms, 20 |  | 216 MB | 12 MB | ok |
| crowd-1000 | Rust | ok | 1.4 s | 0.10 ms, 0.21 ms, 20 | yes | 0.0 MB | 355 MB | ok |
| crowd-1000 | cells | ok | 436 ms | 46 µs, 0.14 ms, 20 | yes | 4.1 MB | 4.9 MB | ok |
| crowd-10000 | JS | timeout at load |  |  |  |  |  |  |
| crowd-10000 | Rust | error at load |  |  |  |  |  |  |
| crowd-10000 | cells | ok | 1.3 s | 0.20 ms, 0.40 ms, 20 |  | 21 MB | 33 MB | ok |
| crowd-100000 | JS | skipped: timeout at load at 10,000 |  |  |  |  |  |  |
| crowd-100000 | Rust | skipped: error at load at 10,000 |  |  |  |  |  |  |
| crowd-100000 | cells | ok | 15 s | 1.28 ms, 2.59 ms, 20 |  | 186 MB | 294 MB | ok |
| follow-1000 | JS | ok | 11 s | 1.2 s, 1.3 s, 3 |  | 248 MB | 19 MB | ok |
| follow-1000 | Rust | ok | 6.7 s | 65 ms, 72 ms, 20 |  | 0.0 MB | 2388 MB | ok |
| follow-1000 | cells | ok | 328 ms | 51 µs, 0.14 ms, 20 | yes | 6.0 MB | 5.9 MB | ok |
| follow-10000 | JS | timeout at load |  |  |  |  |  |  |
| follow-10000 | Rust | error at load |  |  |  |  |  |  |
| follow-10000 | cells | ok | 1.7 s | 0.16 ms, 0.24 ms, 20 |  | 40 MB | 45 MB | ok |
| follow-100000 | JS | skipped: timeout at load at 10,000 |  |  |  |  |  |  |
| follow-100000 | Rust | skipped: error at load at 10,000 |  |  |  |  |  |  |
| follow-100000 | cells | ok | 27 s | 1.29 ms, 5.48 ms, 20 |  | 375 MB | 386 MB | ok |
| homework | JS | ok | 1.2 s | 8.12 ms, 11 ms, 20 |  | 28 MB | 1.9 MB |  |
| homework | Rust | unsupported at tick | 93 ms |  |  | 1.8 MB | 2.1 MB |  |
| homework | cells | ok | 333 ms | 0.15 ms, 0.36 ms, 20 |  | 2.4 MB | 2.8 MB |  |
| lesson | JS | ok | 1.0 s | 12 ms, 18 ms, 20 |  | 25 MB | 1.8 MB |  |
| lesson | Rust | ok | 193 ms | 0.61 ms, 0.97 ms, 20 |  | 6.9 MB | 2.4 MB |  |
| lesson | cells | ok | 158 ms | 59 µs, 0.18 ms, 20 |  | 2.4 MB | 2.4 MB |  |
| sir | JS | ok | 13 s | 3.4 s, 3.5 s, 3 |  | 253 MB | 4.4 MB |  |
| sir | Rust | ok | 114 ms | 73 µs, 0.11 ms, 20 | yes | 1.9 MB | 2.4 MB |  |
| sir | cells | ok | 338 ms | 0.17 ms, 0.37 ms, 20 |  | 2.5 MB | 12 MB |  |
| venn | JS | ok | 1.9 s | 87 ms, 106 ms, 20 |  | 42 MB | 4.7 MB |  |
| venn | Rust | unsupported at tick | 193 ms |  |  | 1.8 MB | 4.7 MB |  |
| venn | cells | ok | 308 ms | 35 µs, 0.16 ms, 20 | yes | 2.8 MB | 3.1 MB |  |

</details>
