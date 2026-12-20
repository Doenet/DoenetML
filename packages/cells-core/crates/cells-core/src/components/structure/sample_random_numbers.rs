//! `<sampleRandomNumbers>`: its definition and its planner.

use super::select_random_numbers::{
    RandomParams, draw_count, plan_random, plan_random_sampler, random_numbers,
};
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;

random_numbers! {
    /// `<sampleRandomNumbers type from to step mean standardDeviation
    /// exclude numSamples>`: as `<selectRandomNumbers>`, `numSamples`
    /// values, of the same distributions (ADR 0079). The samples are drawn
    /// from the document seed, so a fresh build of the same document under
    /// the same seed draws them again, and their parameters must be
    /// constants (ADR 0037); the current core's `resample` action and
    /// samples that follow a changing parameter are not supported.
    "sampleRandomNumbers", count: numSamples
}

#[cfg(test)]
#[path = "sample_random_numbers.spec.rs"]
mod spec;
