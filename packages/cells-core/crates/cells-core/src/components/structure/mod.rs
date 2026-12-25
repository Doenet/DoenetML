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

/// The spec of `repeat_for_sequence`, an inline module below, so its spec
/// file sits beside this one.
#[cfg(all(test, feature = "testing"))]
#[path = "repeat_for_sequence.spec.rs"]
mod repeat_for_sequence_spec;

pub(crate) mod repeat_for_sequence {
    use super::*;
    use crate::compile::api::{ItemCtx, Wire};
    use crate::components::prop;

    component! {
        /// `<repeatForSequence>`: its children are every iteration's expanded
        /// template, flattened; its `count` prop is the structural cell. The
        /// iteration count is derived like any other cell and read by the
        /// builder:
        ///
        /// ```text
        /// lengthFromTo = floor((to - from) / step + 1 + 1e-10)
        /// count        = min(max(round(length or lengthFromTo), 0), maxNumber)
        /// ```
        ///
        /// Of a parameter that is no number, no iterations: a count of 0.
        tags: ["repeatForSequence"],
        flags: [rebuilt_on_copy, passes_disabled],
        structure: Repeat { count: count },
        item: Number(item),
        props {
            // Its attributes and what they make, not properties (LISTS-2.3).
            from: attr(1.0) { unnamed },
            to: attr_or(tenth) { unnamed },
            step: attr(1.0) { unnamed },
            // With no `to` and no `length`, ten values, as a `<sequence>`
            // has (`repeatForSequence.sequence`, #3793).
            nineSteps: computed(OpSpec::Mul, [step, (9.0)]) { unnamed },
            tenth: computed(OpSpec::Add, [from, nineSteps]) { unnamed },
            maxNumber: attr(f64::INFINITY) { unnamed },
            span: computed(OpSpec::Sub, [to, from]) { unnamed },
            spanSteps: computed(OpSpec::Div, [span, step]) { unnamed },
            spanStepsEps: computed(OpSpec::Add, [spanSteps, (1.0 + 1e-10)]) { unnamed },
            lengthFromTo: computed(OpSpec::Floor, [spanStepsEps]) { unnamed },
            length: attr_or(lengthFromTo) { unnamed },
            // Given `to` and `length` and no `step`, they give the step,
            // as a `<sequence>`'s do (`sequence_parameters`): the item
            // reads the span and this.
            // A length is a whole number, rounded (ATTRIBUTES-1.1).
            lengthRounded: computed(OpSpec::Round, [length]) { unnamed },
            lengthLess1: computed(OpSpec::Sub, [lengthRounded, (1.0)]) { unnamed },
            lengthNonNeg: computed(OpSpec::Max, [lengthRounded, (0.0)]) { unnamed },
            lengthUpToMax: computed(OpSpec::Min, [lengthNonNeg, maxNumber]) { unnamed },
            count: computed(OpSpec::NanTo, [lengthUpToMax, (0.0)]),
            // Hides it and what it holds: a literal or a reference a
            // tick may change, planned as a display setting is (ADR 0071).
            hide: display,
            // The list of its iterations' values: what a bare reference to
            // it reads where a value is read (ADR 0041 decision 5, #3822).
            values: aggregate(Values { first: None }, Iterations) { unnamed, derived },
            // Where each iteration holds several, the list of their
            // products: what a math reads of it (ADR 0136).
            products: aggregate(Products, Iterations) { unnamed, derived },
        }
        alternate_names {
            // How many iterations it makes, as the current core names it.
            numItems: count,
        }
        presentation { asList }
        // `type="number"`, or one the attribute does not allow, is numbers,
        // as the current core falls back; letters and math are a type of
        // their own (`RepeatForTypedSequence`, ADR 0074).
        attributes {
            r#type: Text,
        }
        // Its props are its table's; the hidden elements its `valueName`
        // and `indexName` make in its body are planned with it: the value
        // by `item` (ADR 0040), the index as every repeat's.
        planner: Props,
    }

    /// The value of iteration `k`, the item `valueName` names: a `<number>`
    /// holding `from + (k - 1) * step`, `from` and `step` the repeat's.
    fn item(ctx: &mut ItemCtx<'_>) -> prop::number::Planned {
        let at = Props::PORTS;
        let k = ctx.index_from_zero();
        // `to` and `length` give the step when no `step` is written:
        // `k (to - from) / (length - 1)`, the first `from` whatever the
        // length (a length of 1 has no step).
        let ends_at_to = ctx.owner_writes("to") && !ctx.owner_writes("from");
        let from_length = ctx.owner_writes("to")
            && ctx.owner_writes("from")
            && ctx.owner_writes("length")
            && !ctx.owner_writes("step");
        let scaled = if from_length {
            let span = ctx.owner(at.span);
            let less1 = ctx.owner(at.lengthLess1);
            let spanned = ctx.computed(OpSpec::Mul, vec![k, span]);
            let ratio = ctx.computed(OpSpec::Div, vec![spanned, less1]);
            let zero = ctx.constant(0.0);
            ctx.computed(OpSpec::NanTo, vec![ratio, zero])
        } else {
            let step = ctx.owner(at.step);
            ctx.computed(OpSpec::Mul, vec![k, step])
        };
        // With `to` and no `from`, it ends at `to`, counted back from there
        // by the step (sequence.parameters).
        let from = if ends_at_to {
            let to = ctx.owner(at.to);
            let step = ctx.owner(at.step);
            let less1 = ctx.owner(at.lengthLess1);
            let back = ctx.computed(OpSpec::Mul, vec![step, less1]);
            ctx.computed(OpSpec::Sub, vec![to, back])
        } else {
            ctx.owner(at.from)
        };
        prop::number::Planned {
            value: Wire::computed(OpSpec::Add, vec![scaled, from]),
        }
    }
}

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
