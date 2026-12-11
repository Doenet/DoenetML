# Comparison: 2026-12-11-claude-cloud-1e8b656

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.30GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v1523 x64, Node v22.23.5); commit `1e8b656`; 2026-12-11.

Builds: JS: source, bundled by src/bundle-driver.mjs; Rust: wasm-pack --release, without logging features; cells: wasm-pack --release (npm run build -w packages/cells-core).

Notes: Run in a Claude Code cloud container (4 vCPUs of a shared Intel Xeon host, 16 GB), not a dedicated machine. The Node layer only, on the real documents: the four of #3019's run and the seven of Doenet/DoenetML#3031 (the JS core's slow documents and textbook). Each measurement is one process on one thread.

Every core side by side, one row per shape and size. The JS column gives its time; every other column gives how many times faster or slower that core is than JS, with its own time under it. The shapes and what they exercise are in [METHOD.md](../../../METHOD.md).

- **Tick** is the median time of the shape's primary action, less the core's adapter floor (below). ‡: a tick within twice its floor, so its own time is below what the adapter lets us see; the ratio is then a bound ("> N×") taken from that floor.
- **> 15 s**: the core did not finish one tick in 15 s, or **> 120 s** its load in 120 s; a ratio against it is a bound ("≥ N×"). †: a value that was not checked, because its core did not finish or its check ran out of time. A core whose load did not finish has no tick.
- **not comparable**: the core finished, but its values after the check step are wrong. **—**: the core cannot run the shape, or was not tried at that size after failing a smaller one (see [coverage](coverage.md)).

Adapter floor (the drag on a document of one free point): JS 2.36 ms, Rust 71 µs, cells 14 µs.

## Tick

| Shape | Size | JS | Rust | cells |
|---|---|---|---|---|

## Load

| Shape | Size | JS | Rust | cells |
|---|---|---|---|---|

## Memory

After the load: the growth of the JS heap and, under it, the size of the core's wasm linear memory (which never shrinks). Two kinds of memory, so no ratio.

| Shape | Size | JS | Rust | cells |
|---|---|---|---|---|

<details><summary>Every measurement</summary>

| Fixture | Core | Status | Load | Tick (median, p90, n) | Floored | Heap | Wasm | Check |
|---|---|---|---|---|---|---|---|---|
| floor | JS | ok | 152 ms | 2.36 ms, 4.23 ms, 20 | yes | 7.7 MB | 1.2 MB | ok |
| floor | Rust | ok | 45 ms | 71 µs, 0.23 ms, 20 | yes | 1.7 MB | 1.2 MB | ok |
| floor | cells | ok | 89 ms | 14 µs, 74 µs, 20 | yes | 2.2 MB | 2.1 MB | ok |
| discrete-sir | JS | ok | 9.9 s | 4.3 s, 4.4 s, 3 |  | 253 MB | 4.4 MB |  |
| discrete-sir | Rust | unsupported at tick | 83 ms |  |  | 1.8 MB | 2.4 MB |  |
| discrete-sir | cells | ok | 248 ms | 0.23 ms, 0.50 ms, 20 |  | 2.5 MB | 12 MB |  |
| dot-plot-4 | JS | ok | 1.2 s |  |  | 40 MB | 1.6 MB |  |
| dot-plot-4 | Rust | ok | 51 ms |  |  | 1.7 MB | 1.6 MB |  |
| dot-plot-4 | cells | ok | 94 ms |  |  | 2.3 MB | 2.6 MB |  |
| dot-plot-drag-50 | JS | unsupported at tick | 431 ms |  |  | 16 MB | 1.4 MB |  |
| dot-plot-drag-50 | Rust | unsupported at tick | 49 ms |  |  | 1.7 MB | 1.4 MB |  |
| dot-plot-drag-50 | cells | ok | 121 ms | 28 µs, 0.15 ms, 20 | yes | 2.2 MB | 2.9 MB |  |
| hardware-assignment-2 | JS | ok | 9.2 s |  |  | 228 MB | 14 MB |  |
| hardware-assignment-2 | Rust | ok | 297 ms |  |  | 1.8 MB | 28 MB |  |
| hardware-assignment-2 | cells | ok | 298 ms |  |  | 4.7 MB | 8.5 MB |  |
| homework | JS | ok | 890 ms | 6.18 ms, 10 ms, 20 |  | 27 MB | 1.9 MB |  |
| homework | Rust | unsupported at tick | 84 ms |  |  | 1.9 MB | 2.1 MB |  |
| homework | cells | ok | 182 ms | 0.11 ms, 0.33 ms, 20 |  | 2.4 MB | 2.8 MB |  |
| lesson | JS | ok | 786 ms | 9.63 ms, 18 ms, 20 |  | 25 MB | 1.8 MB |  |
| lesson | Rust | ok | 168 ms | 0.36 ms, 0.47 ms, 20 |  | 6.9 MB | 2.4 MB |  |
| lesson | cells | ok | 153 ms | 26 µs, 0.11 ms, 20 | yes | 2.4 MB | 2.4 MB |  |
| measures-of-spread | JS | ok | 5.5 s |  |  | 144 MB | 6.2 MB |  |
| measures-of-spread | Rust | ok | 272 ms |  |  | 6.9 MB | 6.9 MB |  |
| measures-of-spread | cells | ok | 343 ms |  |  | 3.1 MB | 4.3 MB |  |
| sir | JS | ok | 9.9 s | 2.3 s, 2.4 s, 3 |  | 253 MB | 4.4 MB |  |
| sir | Rust | ok | 77 ms | 44 µs, 77 µs, 20 | yes | 1.8 MB | 2.4 MB |  |
| sir | cells | ok | 148 ms | 0.10 ms, 0.14 ms, 20 |  | 2.4 MB | 12 MB |  |
| textbook | JS | ok | 23 s | 10 ms, 22 ms, 20 |  | 619 MB | 34 MB |  |
| textbook | Rust | unsupported at tick | 1.4 s |  |  | 0.0 MB | 470 MB |  |
| textbook | cells | ok | 993 ms | 0.31 ms, 8.32 ms, 20 |  | 9.6 MB | 44 MB |  |
| unit-circle-labeling | JS | ok | 1.5 s | 15 ms, 23 ms, 20 |  | 46 MB | 2.7 MB |  |
| unit-circle-labeling | Rust | ok | 84 ms | 83 µs, 0.16 ms, 20 | yes | 1.8 MB | 3.6 MB |  |
| unit-circle-labeling | cells | unsupported at load |  |  |  |  |  |  |
| venn | JS | ok | 1.3 s | 67 ms, 76 ms, 20 |  | 42 MB | 4.7 MB |  |
| venn | Rust | unsupported at tick | 119 ms |  |  | 1.8 MB | 4.7 MB |  |
| venn | cells | ok | 131 ms | 26 µs, 82 µs, 20 | yes | 2.8 MB | 3.1 MB |  |

</details>
