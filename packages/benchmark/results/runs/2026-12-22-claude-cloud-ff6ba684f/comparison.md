# Comparison: 2026-12-22-claude-cloud-ff6ba684f

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v4990 x64, Node v22.23.5); commit `ff6ba684f`; 2026-12-22.

Builds: JS: source, bundled by src/bundle-driver.mjs; cells: wasm-pack --release (npm run build -w packages/cells-core).

Notes: cloud container, 4 cores, nothing else running; stream 1's exit-criterion-6 check

Every core side by side, one row per shape and size. The JS column gives its time; every other column gives how many times faster or slower that core is than JS, with its own time under it. The shapes and what they exercise are in [METHOD.md](../../../METHOD.md).

- **Tick** is the median time of the shape's primary action, less the core's adapter floor (below). ‡: a tick within twice its floor, so its own time is below what the adapter lets us see; the ratio is then a bound ("> N×") taken from that floor.
- **> 15 s**: the core did not finish one tick in 15 s, or **> 120 s** its load in 120 s; a ratio against it is a bound ("≥ N×"). †: a value that was not checked, because its core did not finish or its check ran out of time. A core whose load did not finish has no tick.
- **not comparable**: the core finished, but its values after the check step are wrong. **—**: the core cannot run the shape, or was not tried at that size after failing a smaller one (see [coverage](coverage.md)).

Adapter floor (the drag on a document of one free point): JS 3.62 ms, cells 0.18 ms.

## Tick

| Shape | Size | JS | cells |
|---|---|---|---|
| depth | 1,000 | **776 ms** | **53× faster**<br><sub>15 ms</sub> |
| depth | 10,000 | **9.4 s** | **140× faster**<br><sub>67 ms</sub> |
| depth | 100,000 | —<br><sub>skipped: its load at 10,000 took 92 s</sub> | **876 ms** |
| breadth | 1,000 | **686 ms** | **46× faster**<br><sub>15 ms</sub> |
| breadth | 10,000 | **7.6 s** | **112× faster**<br><sub>68 ms</sub> |
| breadth | 100,000 | —<br><sub>skipped: its load at 10,000 took 103 s</sub> | **854 ms** |
| inversion | 1,000 | **1.2 s** | **128× faster**<br><sub>9.52 ms</sub> |
| inversion | 10,000 | —<br><sub>error: killed by SIGSEGV</sub> | **70 ms** |
| inversion | 100,000 | —<br><sub>skipped: error at tick at 10,000</sub> | **872 ms** |
| symbolic | 1,000 | **539 ms** | **12× faster**<br><sub>44 ms</sub> |
| symbolic | 10,000 | —<br><sub>error: killed by SIGSEGV</sub> | **420 ms** |
| symbolic | 100,000 | —<br><sub>skipped: error at load at 10,000</sub> | **5.2 s** |
| rebuild | 1,000 | **6.2 s** | **96× faster**<br><sub>65 ms</sub> |
| rebuild | 10,000 | —<br><sub>skipped: its load at 1,000 took 23 s</sub> | **2.1 s** |
| rebuild | 100,000 | —<br><sub>skipped: its load at 1,000 took 23 s</sub> | not comparable<br><sub>r[99999].h did not resolve</sub> |
| crowd | 1,000 | **26 ms** | **64× faster**<br><sub>0.41 ms</sub> |
| crowd | 10,000 | —<br><sub>load > 120 s</sub> | **2.55 ms** |
| crowd | 100,000 | —<br><sub>skipped: timeout at load at 10,000</sub> | **42 ms** |
| follow | 1,000 | **1.3 s** | **21× faster**<br><sub>61 ms</sub> |
| follow | 10,000 | —<br><sub>load > 120 s</sub> | **701 ms** |
| follow | 100,000 | —<br><sub>skipped: timeout at load at 10,000</sub> | **7.4 s** |

## Load

| Shape | Size | JS | cells |
|---|---|---|---|
| depth | 1,000 | **8.7 s** | **17× faster**<br><sub>509 ms</sub> |
| depth | 10,000 | **92 s** | **51× faster**<br><sub>1.8 s</sub> |
| depth | 100,000 | —<br><sub>skipped: its load at 10,000 took 92 s</sub> | **11 s** |
| breadth | 1,000 | **8.2 s** | **16× faster**<br><sub>497 ms</sub> |
| breadth | 10,000 | **103 s** | **58× faster**<br><sub>1.8 s</sub> |
| breadth | 100,000 | —<br><sub>skipped: its load at 10,000 took 103 s</sub> | **11 s** |
| inversion | 1,000 | **8.0 s** | **16× faster**<br><sub>511 ms</sub> |
| inversion | 10,000 | **90 s** | **49× faster**<br><sub>1.8 s</sub> |
| inversion | 100,000 | —<br><sub>skipped: error at tick at 10,000</sub> | **12 s** |
| symbolic | 1,000 | **6.5 s** | **6.7× faster**<br><sub>976 ms</sub> |
| symbolic | 10,000 | —<br><sub>error: killed by SIGSEGV</sub> | **2.8 s** |
| symbolic | 100,000 | —<br><sub>skipped: error at load at 10,000</sub> | **23 s** |
| rebuild | 1,000 | **23 s** | **69× faster**<br><sub>338 ms</sub> |
| rebuild | 10,000 | —<br><sub>skipped: its load at 1,000 took 23 s</sub> | **2.9 s** |
| rebuild | 100,000 | —<br><sub>skipped: its load at 1,000 took 23 s</sub> | not comparable<br><sub>r[99999].h did not resolve</sub> |
| crowd | 1,000 | **8.8 s** | **15× faster**<br><sub>595 ms</sub> |
| crowd | 10,000 | **> 120 s** | **≥ 41× faster** †<br><sub>2.9 s</sub> |
| crowd | 100,000 | —<br><sub>skipped: timeout at load at 10,000</sub> | **44 s** |
| follow | 1,000 | **12 s** | **15× faster**<br><sub>798 ms</sub> |
| follow | 10,000 | **> 120 s** | **≥ 33× faster** †<br><sub>3.6 s</sub> |
| follow | 100,000 | —<br><sub>skipped: timeout at load at 10,000</sub> | **50 s** |

## Memory

After the load: the growth of the JS heap and, under it, the size of the core's wasm linear memory (which never shrinks). Two kinds of memory, so no ratio.

| Shape | Size | JS | cells |
|---|---|---|---|
| depth | 1,000 | heap +175 MB<br><sub>wasm 7.6 MB</sub> | heap +5.3 MB<br><sub>wasm 5.9 MB</sub> |
| depth | 10,000 | heap +1606 MB<br><sub>wasm 67 MB</sub> | heap +31 MB<br><sub>wasm 29 MB</sub> |
| depth | 100,000 |  | heap +274 MB<br><sub>wasm 296 MB</sub> |
| breadth | 1,000 | heap +173 MB<br><sub>wasm 8.4 MB</sub> | heap +5.7 MB<br><sub>wasm 6.0 MB</sub> |
| breadth | 10,000 | heap +1591 MB<br><sub>wasm 74 MB</sub> | heap +34 MB<br><sub>wasm 30 MB</sub> |
| breadth | 100,000 |  | heap +310 MB<br><sub>wasm 304 MB</sub> |
| inversion | 1,000 | heap +174 MB<br><sub>wasm 7.6 MB</sub> | heap +5.3 MB<br><sub>wasm 6.0 MB</sub> |
| inversion | 10,000 | heap +1607 MB<br><sub>wasm 67 MB</sub> | heap +31 MB<br><sub>wasm 31 MB</sub> |
| inversion | 100,000 |  | heap +274 MB<br><sub>wasm 299 MB</sub> |
| symbolic | 1,000 | heap +115 MB<br><sub>wasm 8.4 MB</sub> | heap +5.7 MB<br><sub>wasm 8.8 MB</sub> |
| symbolic | 10,000 |  | heap +34 MB<br><sub>wasm 56 MB</sub> |
| symbolic | 100,000 |  | heap +305 MB<br><sub>wasm 474 MB</sub> |
| rebuild | 1,000 | heap +452 MB<br><sub>wasm 6.6 MB</sub> | heap +5.2 MB<br><sub>wasm 7.4 MB</sub> |
| rebuild | 10,000 |  | heap +30 MB<br><sub>wasm 43 MB</sub> |
| rebuild | 100,000 |  | heap +30 MB<br><sub>wasm 43 MB</sub> |
| crowd | 1,000 | heap +220 MB<br><sub>wasm 12 MB</sub> | heap +7.1 MB<br><sub>wasm 17 MB</sub> |
| crowd | 10,000 |  | heap +44 MB<br><sub>wasm 131 MB</sub> |
| crowd | 100,000 |  | heap +440 MB<br><sub>wasm 1211 MB</sub> |
| follow | 1,000 | heap +252 MB<br><sub>wasm 19 MB</sub> | heap +8.9 MB<br><sub>wasm 17 MB</sub> |
| follow | 10,000 |  | heap +63 MB<br><sub>wasm 129 MB</sub> |
| follow | 100,000 |  | heap +631 MB<br><sub>wasm 1190 MB</sub> |

<details><summary>Every measurement</summary>

| Fixture | Core | Status | Load | Tick (median, p90, n) | Floored | Heap | Wasm | Check |
|---|---|---|---|---|---|---|---|---|
| floor | JS | ok | 267 ms | 3.62 ms, 8.07 ms, 20 | yes | 8.0 MB | 1.3 MB | ok |
| floor | cells | ok | 169 ms | 0.18 ms, 0.39 ms, 20 | yes | 2.5 MB | 3.2 MB | ok |
| depth-1000 | JS | ok | 8.7 s | 779 ms, 952 ms, 20 |  | 175 MB | 7.6 MB | ok |
| depth-1000 | cells | ok | 509 ms | 15 ms, 33 ms, 20 |  | 5.3 MB | 5.9 MB | ok |
| depth-10000 | JS | ok | 92 s | 9.4 s, 11 s, 3 |  | 1606 MB | 67 MB | ok |
| depth-10000 | cells | ok | 1.8 s | 68 ms, 79 ms, 20 |  | 31 MB | 29 MB | ok |
| depth-100000 | JS | skipped: its load at 10,000 took 92 s |  |  |  |  |  |  |
| depth-100000 | cells | ok | 11 s | 876 ms, 944 ms, 20 |  | 274 MB | 296 MB | ok |
| breadth-1000 | JS | ok | 8.2 s | 690 ms, 748 ms, 20 |  | 173 MB | 8.4 MB | ok |
| breadth-1000 | cells | ok | 497 ms | 15 ms, 18 ms, 20 |  | 5.7 MB | 6.0 MB | ok |
| breadth-10000 | JS | ok | 103 s | 7.6 s, 7.9 s, 3 |  | 1591 MB | 74 MB | ok |
| breadth-10000 | cells | ok | 1.8 s | 68 ms, 81 ms, 20 |  | 34 MB | 30 MB | ok |
| breadth-100000 | JS | skipped: its load at 10,000 took 103 s |  |  |  |  |  |  |
| breadth-100000 | cells | ok | 11 s | 855 ms, 951 ms, 20 |  | 310 MB | 304 MB | ok |
| inversion-1000 | JS | ok | 8.0 s | 1.2 s, 1.4 s, 3 |  | 174 MB | 7.6 MB | ok |
| inversion-1000 | cells | ok | 511 ms | 9.70 ms, 33 ms, 20 |  | 5.3 MB | 6.0 MB | ok |
| inversion-10000 | JS | error at tick | 90 s |  |  | 1607 MB | 67 MB |  |
| inversion-10000 | cells | ok | 1.8 s | 71 ms, 75 ms, 20 |  | 31 MB | 31 MB | ok |
| inversion-100000 | JS | skipped: error at tick at 10,000 |  |  |  |  |  |  |
| inversion-100000 | cells | ok | 12 s | 872 ms, 910 ms, 20 |  | 274 MB | 299 MB | ok |
| symbolic-1000 | JS | ok | 6.5 s | 543 ms, 601 ms, 20 |  | 115 MB | 8.4 MB | ok |
| symbolic-1000 | cells | ok | 976 ms | 44 ms, 53 ms, 20 |  | 5.7 MB | 8.8 MB | ok |
| symbolic-10000 | JS | error at load |  |  |  |  |  |  |
| symbolic-10000 | cells | ok | 2.8 s | 420 ms, 448 ms, 20 |  | 34 MB | 56 MB | ok |
| symbolic-100000 | JS | skipped: error at load at 10,000 |  |  |  |  |  |  |
| symbolic-100000 | cells | ok | 23 s | 5.2 s, 5.4 s, 3 |  | 305 MB | 474 MB | ok |
| rebuild-1000 | JS | ok | 23 s | 6.2 s, 6.4 s, 3 |  | 452 MB | 6.6 MB | ok |
| rebuild-1000 | cells | ok | 338 ms | 65 ms, 71 ms, 20 |  | 5.2 MB | 7.4 MB | ok |
| rebuild-10000 | JS | skipped: its load at 1,000 took 23 s |  |  |  |  |  |  |
| rebuild-10000 | cells | ok | 2.9 s | 2.1 s, 2.1 s, 3 |  | 30 MB | 43 MB | ok |
| rebuild-100000 | JS | skipped: its load at 1,000 took 23 s |  |  |  |  |  |  |
| rebuild-100000 | cells | ok | 2.9 s | 70 ms, 81 ms, 20 |  | 30 MB | 43 MB | r[99999].h did not resolve |
| crowd-1000 | JS | ok | 8.8 s | 30 ms, 32 ms, 20 |  | 220 MB | 12 MB | ok |
| crowd-1000 | cells | ok | 595 ms | 0.60 ms, 0.85 ms, 20 |  | 7.1 MB | 17 MB | ok |
| crowd-10000 | JS | timeout at load |  |  |  |  |  |  |
| crowd-10000 | cells | ok | 2.9 s | 2.74 ms, 4.30 ms, 20 |  | 44 MB | 131 MB | ok |
| crowd-100000 | JS | skipped: timeout at load at 10,000 |  |  |  |  |  |  |
| crowd-100000 | cells | ok | 44 s | 42 ms, 45 ms, 20 |  | 440 MB | 1211 MB | ok |
| follow-1000 | JS | ok | 12 s | 1.3 s, 1.4 s, 3 |  | 252 MB | 19 MB | ok |
| follow-1000 | cells | ok | 798 ms | 61 ms, 64 ms, 20 |  | 8.9 MB | 17 MB | ok |
| follow-10000 | JS | timeout at load |  |  |  |  |  |  |
| follow-10000 | cells | ok | 3.6 s | 701 ms, 720 ms, 20 |  | 63 MB | 129 MB | ok |
| follow-100000 | JS | skipped: timeout at load at 10,000 |  |  |  |  |  |  |
| follow-100000 | cells | ok | 50 s | 7.4 s, 7.6 s, 3 |  | 631 MB | 1190 MB | ok |
| discrete-sir | JS | ok | 13 s | 5.1 s, 5.4 s, 3 |  | 256 MB | 4.5 MB |  |
| discrete-sir | cells | ok | 627 ms | 20 ms, 25 ms, 20 |  | 5.6 MB | 8.2 MB |  |
| dot-plot-4 | JS | ok | 1.9 s |  |  | 40 MB | 1.8 MB |  |
| dot-plot-4 | cells | ok | 169 ms |  |  | 2.7 MB | 3.5 MB |  |
| dot-plot-drag-50 | JS | unsupported at tick | 640 ms |  |  | 17 MB | 1.5 MB |  |
| dot-plot-drag-50 | cells | ok | 177 ms | 0.22 ms, 0.46 ms, 20 | yes | 2.8 MB | 3.7 MB |  |
| hardware-assignment-2 | JS | ok | 13 s |  |  | 231 MB | 15 MB |  |
| hardware-assignment-2 | cells | ok | 1.3 s |  |  | 7.7 MB | 16 MB |  |
| homework | JS | ok | 1.1 s | 7.96 ms, 13 ms, 20 |  | 28 MB | 2.0 MB |  |
| homework | cells | ok | 370 ms | 0.79 ms, 1.22 ms, 20 |  | 3.0 MB | 3.7 MB |  |
| lesson | JS | ok | 971 ms | 11 ms, 15 ms, 20 |  | 25 MB | 1.9 MB |  |
| lesson | cells | ok | 238 ms | 1.40 ms, 1.66 ms, 20 |  | 3.0 MB | 3.4 MB |  |
| measures-of-spread | JS | ok | 7.7 s |  |  | 147 MB | 6.3 MB |  |
| measures-of-spread | cells | ok | 499 ms |  |  | 4.3 MB | 5.4 MB |  |
| sir | JS | ok | 14 s | 3.5 s, 3.6 s, 3 |  | 256 MB | 4.5 MB |  |
| sir | cells | ok | 567 ms | 18 ms, 21 ms, 20 |  | 5.6 MB | 8.2 MB |  |
| textbook | JS | ok | 34 s | 16 ms, 21 ms, 20 |  | 624 MB | 34 MB |  |
| textbook | cells | ok | 1.8 s | 3.32 ms, 5.84 ms, 20 |  | 18 MB | 38 MB |  |
| unit-circle-labeling | JS | ok | 2.7 s | 27 ms, 31 ms, 20 |  | 48 MB | 2.8 MB |  |
| unit-circle-labeling | cells | ok | 356 ms | 0.14 ms, 0.32 ms, 20 | yes | 3.4 MB | 4.6 MB |  |
| venn | JS | ok | 2.0 s | 104 ms, 116 ms, 20 |  | 43 MB | 4.9 MB |  |
| venn | cells | ok | 424 ms | 2.80 ms, 9.05 ms, 20 |  | 3.5 MB | 4.1 MB |  |

</details>
