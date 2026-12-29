# What a load costs

The compile does more each time an ADR moves a question from the build or
the tick to the source (ADRs 0026 to 0036): constants folded and pooled,
equal computations shared, types and ports settled once. Each makes a
tick or a rebuild cheaper and is paid for at every load. This page keeps
the load's side of that trade: how to measure it, what it has cost so
far, and where its time goes.

## Measuring

- `crates/cells-bench/examples/load_cost.rs` loads each `tick_cost` shape
  (`src/shapes.rs`) and prints the median of `REPS` loads (default 7) as
  JSON lines. `CELLS_SHAPES` and `CELLS_SIZES` choose what runs; `sir`
  (`fixtures/sir.doenet`, path in `SIR`) needs `@doenet/parser` built.
- `scripts/load-diff.sh [base] [shapes] [sizes]` builds `load_cost` at a
  base commit and in the working tree, runs them alternately seven times,
  and prints the working tree's load over the base's, as
  `scripts/tick-diff.sh` does for a tick. A base older than `load_cost`
  gets the working tree's copy.
- `LoadTimings::spans` (`document/load.rs`) splits one load into the
  compile's stages, its check (`check`, with the template graph's
  stamping and checks) and each build's expand, resolve,
  define, emit and schedule. `CELLS_SPANS=1 load_cost` prints, with each
  load, the median of the stages the table below reads: the compile and,
  within it, the plan and the check; the builds and, within them, the
  emit; the schedule.

An ADR that changes the compile or the build records `load-diff.sh`
beside `tick-diff.sh`. A load of one shape at 10,000 elements varies by
about 5% between runs; a ratio inside that is no change.

## Today

At main's fc55397 (measured on 8b37910, which changes only the bench's
`load_cost`), 2026-12-11, native release builds on a shared four-core
cloud container (Intel Xeon 2.1 GHz, the run pinned to two cores while
the benchmark ran on the other two): for each shape the better of two
runs, each the median of nine loads, in ms. Reproduce with

```bash
cargo build --release -p cells-bench --example load_cost
CELLS_SPANS=1 CELLS_SIZES=1000,10000 REPS=9 SIR=fixtures/sir.doenet \
    target/release/examples/load_cost
```

| shape    | 1,000 | 10,000 | 10,000 ÷ 1,000 | 90654e1, 10,000 | today ÷ 90654e1 |
| -------- | ----: | -----: | -------------: | --------------: | --------------: |
| depth    |  18.9 |  185.8 |            9.8 |            42.6 |             4.4 |
| breadth  |  14.0 |  198.3 |           14.2 |            91.5 |             2.2 |
| isolated |  14.5 |  188.9 |           13.0 |            94.1 |             2.0 |
| mixed    |  13.1 |  163.2 |           12.5 |            39.7 |             4.1 |
| cutoff   |  13.0 |  178.4 |           13.8 |            40.5 |             4.4 |
| refs     |  25.3 |  397.3 |           15.7 |           102.2 |             3.9 |
| coords   |  17.6 |  249.6 |           14.1 |           107.2 |             2.3 |
| poly     |  19.1 |  281.1 |           14.7 |           103.3 |             2.7 |

`sir` (`fixtures/sir.doenet`, from its DAST) loads in 18.5 ms.

A load of 10,000 elements is two to four and a half times what it was
at 90654e1, five weeks earlier on a machine of the same kind (the
breadth and isolated rows of 90654e1 are before the fix below halved
them, so theirs are the smallest ratios but not the smallest change).
And a load grows faster than the document: ten times the elements cost
10 to 16 times the time, and from 10,000 to 40,000 about n^1.15 to n^1.35
(Doenet/DoenetML#3021). The performance gate of Doenet/DoenetML#3020
holds both where they are in CI.

## History

The commits below were squashed when their branches merged, so these
tables cannot be re-measured; they are kept for the ratios between
neighbouring commits, each measured in one sitting.

Native release builds on a shared four-core cloud container, 2026-11-05:
for each commit the better of two runs, each the median of nine loads,
in ms.

| shape, 10,000 | cda77a8 (before ADR 0026's constants) | 6fdaac1 (ADR 0027) | d9d98d8 (ADR 0028's pool) | 247b254 (ADR 0033) | 90654e1 | 90654e1 ÷ cda77a8 |
| ------------- | ------------------------------------: | -----------------: | ------------------------: | -----------------: | ------: | ----------------: |
| depth         |                                  33.5 |               32.6 |                      32.6 |               38.3 |    42.6 |              1.27 |
| mixed         |                                  32.2 |               30.4 |                      34.2 |               40.4 |    39.7 |              1.23 |
| cutoff        |                                  30.2 |               29.8 |                      32.4 |               35.7 |    40.5 |              1.34 |
| poly          |                                  69.7 |               72.1 |                      70.6 |              115.7 |   103.3 |              1.48 |
| coords        |                                  61.5 |               66.7 |                      69.7 |               92.6 |   107.2 |              1.74 |
| refs          |                                  61.1 |               62.0 |                      76.3 |               85.2 |   102.2 |              1.67 |
| breadth       |                                  36.0 |               37.5 |                      85.1 |               90.7 |    91.5 |              2.54 |
| isolated      |                                  34.7 |               34.7 |                      85.8 |               91.3 |    94.1 |              2.71 |

At 1,000 elements the ratios are 1.2 to 1.5. Over these six days a load
became about 1.2 to 1.7 times slower, most of it from ADRs 0032 to 0034.
The jump of breadth and isolated at d9d98d8 was a bug, not a cost of the
design: emit asked of every constant slot whether it was an operator's
constant by scanning all of them (`self.consts.values().any(..)`), so a
document with many distinct literals paid slots times constants. Marking
them once fixed it; `load-diff.sh` against 79761c6:

| shape, 10,000                      | before (ms) | after (ms) | after / before |
| ---------------------------------- | ----------: | ---------: | -------------: |
| breadth                            |        93.5 |       47.2 |           0.51 |
| isolated                           |        96.6 |       46.7 |           0.48 |
| refs                               |       102.0 |       91.1 |           0.89 |
| depth, mixed, cutoff, coords, poly |             |            |   0.96 to 1.06 |

ADR 0032's step 8, part 3, moved the cycle check onto the compile's
template graph, which every compile now stamps beside the abstract build
until part 6 removes the abstract build's expand and resolve.
`load-diff.sh` against 103d566:

| shape, 10,000                       | before (ms) | after (ms) | after / before |
| ----------------------------------- | ----------: | ---------: | -------------: |
| refs                                |       121.5 |      143.3 |           1.18 |
| coords                              |       126.2 |      141.3 |           1.12 |
| isolated                            |        55.9 |       60.1 |           1.08 |
| depth, breadth, mixed, cutoff, poly |             |            |   1.02 to 1.06 |

By `LoadTimings::spans`, the stamping is 2.0 ms of depth's load, 7.2 ms
of refs', 4.7 of poly's and 4.8 of coords', and the checks over it 0.6
to 2.8 ms. A second run of refs and coords alone gave 1.00 and 1.10: the
rest of refs' first difference was a run's variance.

Part 4's first piece gave the template graph each node's definition, so
it lowers the math a second time beside the abstract build: the stamping
became 3.4 ms of depth's load at 10,000, 11 ms of refs' and coords', and
15 ms of poly's. `load-diff.sh` against 5323bf3 puts poly at 1.08 to
1.14 and coords at 1.00 to 1.13, the rest within 1.05. One trap on the
way: keyed by the word hasher, the constants (a whole number's bits end
in zeros, which it keeps) fell into one bucket, and breadth and isolated,
10,000 distinct literals each, loaded 30% slower until they were keyed by
the standard one.

Part 4's last piece moved the check's define, walks and refuse warnings
onto the template graph, and the abstract build stops at resolve: its
define and walks no longer run at load, which pays for the graph's.
`load-diff.sh` against 01e4fb5 puts every shape at 0.94 to 1.04.

Part 6 removed the abstract build: the check is the template graph
alone, whose stamping raises what the build's expand and resolve did,
and a build no longer carries the folding (labels, later sources, every
option of a select). `load-diff.sh` against ac3aa16:

| shape    | 1,000 | 10,000 |
| -------- | ----: | -----: |
| depth    |  0.82 |   0.93 |
| breadth  |  0.89 |   0.96 |
| isolated |  0.91 |   1.01 |
| mixed    |  0.97 |   0.93 |
| cutoff   |  0.86 |   0.97 |
| refs     |  1.00 |   0.92 |
| coords   |  0.87 |   0.93 |
| poly     |  0.86 |   0.89 |

## Where a load's time goes

`CELLS_SPANS=1 load_cost` today (the run above), in ms: the compile and
within it the plan and the check over the template graph, the builds and
within them the emit, and the schedule. The rest is the test's building
of the DAST from Rust (`testing::dast::build`, inside the timed load),
the attributes and the first compute.

| shape, 10,000 | load | compile | plan | check | build | emit | schedule | rest |
| ------------- | ---: | ------: | ---: | ----: | ----: | ---: | -------: | ---: |
| depth         |  186 |     127 |   83 |    39 |    42 |   18 |      0.3 |   16 |
| breadth       |  198 |     123 |   87 |    35 |    56 |   27 |      0.3 |   19 |
| isolated      |  189 |     122 |   85 |    35 |    48 |   25 |      0.4 |   19 |
| mixed         |  163 |     117 |   83 |    32 |    34 |   17 |      0.3 |   11 |
| cutoff        |  178 |     125 |   83 |    38 |    40 |   21 |      0.3 |   13 |
| refs          |  397 |     274 |  184 |    86 |    91 |   38 |      0.5 |   32 |
| coords        |  250 |     188 |  142 |    43 |    33 |   10 |      7.6 |   21 |
| poly          |  281 |     196 |  135 |    54 |    63 |   22 |      0.8 |   21 |

- The compile is three fifths to three quarters of a load, and its plan
  about half: at 10,000 depth, in one profiled load, the plan's stages are planning the elements
  (52 ms, half of it the numbers' math), parsing records (9 ms), seal and
  finish (10 ms each) and the outline (6 ms). No one stage dominates.
- The check over the template graph is a fifth of a load, paid by every
  document, though one with no repeat or select does not need it (ADR
  0036, section 4).
- At 90654e1, `LoadTimings::spans` split depth's 38 ms into a plan of 25,
  the abstract build of 6, the emit 1.4 and 6 of the rest; refs' 81 into
  46, 11, 15 and 9; poly's 87 into 47, 18, 4 and 18. The plan has grown
  three to four times since, the check three to eight times.
- `Compiled` depends on the source alone (ADR 0015), so a host could
  compile once per document, when it is published, and give every
  student only the build and emit. That is the way out of the trade if
  loads come to matter; nothing does it yet.

In absolute terms a load of 10,000 elements is 160 to 400 ms natively,
against 680 to 880 ms to start the JavaScript core's worker (ADR 0020).
