//! The cells core's CI performance gate (`src/bin/perf_gate.rs`,
//! `scripts/perf-gate.sh`) and the synthetic shapes it measures, which the
//! benches in `cells-bench` share. It depends on the core without its
//! `testing` feature, so the gate measures the core the browser runs.

pub mod shapes;
