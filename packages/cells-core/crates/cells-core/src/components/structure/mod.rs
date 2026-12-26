//! Repeat, function iterates, collect, conditional
//! content, case, select and select from sequence: types whose children the builder makes, so they shape the document
//! rather than hold a value.

use super::define::*;

pub mod collect;
pub mod conditional_content;
pub mod function_iterates;
pub mod repeat_for;
pub mod select;
pub mod select_from_sequence;
pub(crate) mod variant_control;

pub(crate) mod added_children;
pub(crate) mod case_condition;
pub(crate) mod sample_prime_numbers;
pub(crate) mod sample_random_numbers;
pub(crate) mod select_prime_numbers;
pub(crate) mod select_random_numbers;

pub(crate) mod combinations;
pub(crate) mod distributions;

pub(crate) mod sample_multivariate_random_number;

/// A `<repeatForSequence>` of letters or math (ADR 0074).
pub(crate) mod repeat_for_typed_sequence;

// markup-text group
/// `<lorem>`: placeholder text (ADR 0119).
pub(crate) mod lorem;

/// The spec of `<repeatForSequence>`, whose types are the structural
/// sequence's (`structural_sequence::REPEAT_FOR`).
#[cfg(all(test, feature = "testing"))]
#[path = "repeat_for_sequence.spec.rs"]
mod repeat_for_sequence_spec;

/// `case`: one branch of a `<conditionalContent>`.
pub mod case {
    use super::*;

    component! {
        /// One built branch of a reactive choice: `active` is 1 while it is the
        /// chosen one. Its children are the branch's content. A renderer shows
        /// the children of an active case only.
        tags: ["case"],
        flags: [owned, not_extendable],
        roles: [Case],
        structure: Gate { active: active },
        props {
            active: by_planner { rendered },
        }
        owner: ConditionalContent,
    }
}

/// The attribute that says how many values an element of type `ty` draws,
/// when it is a sampler or a selection of numbers that draws one unless
/// told otherwise: as the current core has it, one drawn is one value,
/// which a math reads as that number, not as a list (LISTS-1.7).
pub(crate) fn one_draw_count_attr(ty: crate::components::ComponentType) -> Option<&'static str> {
    use crate::components::ComponentType as C;
    match ty {
        C::SampleRandomNumbers | C::SamplePrimeNumbers => Some("numSamples"),
        C::SelectRandomNumbers | C::SelectPrimeNumbers | C::SelectFromSequence => {
            Some("numToSelect")
        }
        _ => None,
    }
}

/// The attribute a list of type `ty` is made from, one entry or more for
/// what it holds, whatever the content: an `<indexOf>`'s `target`, a
/// `<binCounts>`'s `bins`. None for a list its content makes.
pub(crate) fn entries_attr(ty: crate::components::ComponentType) -> Option<&'static str> {
    use crate::components::ComponentType as C;
    match ty {
        C::IndexOfList => Some("target"),
        C::BinCounts => Some("bins"),
        C::Tally => Some("categories"),
        C::SampleMultivariateRandomNumber => Some("mean"),
        _ => None,
    }
}
