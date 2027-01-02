//! `<functionIterates>`: its definition and its planner.

use crate::components::define::*;
use crate::program::{SymKind, VecOp};

component! {
    /// `<functionIterates function="$f" initialValue="$x0" numIterates="n">`:
    /// `n` applications of `f`, a collection (LISTS-1.3). Built like a
    /// repeat: iteration k holds one hidden tuple, the k-th iterate, `f` of
    /// the initial value when k is 1 and of iteration k-1's tuple
    /// otherwise, lowered to numeric operators. `count` (the structural
    /// cell) is `n`. `iterates` is the list of the iterations' values
    /// ([`Collection::Iterations`](crate::components::Collection::Iterations)), `allIteratesWithInitial` the same with
    /// `initialValue` first, and `finalIterate` the last of those. In text
    /// it shows its iterations' tuples, a list (#3436).
    tags: ["functionIterates"],
    flags: [copyable],
    // A bare reference reads as its iterates, a math holding their list,
    // as the current core shows it.
    reads_as: MathValue,
    structure: Repeat { count: count },
    default_prop: iterates,
    props {
        // An attribute, not a property (LISTS-2.3).
        numIterates: attr(0.0) { unnamed },
        // A count that isn't whole is rounded, as `Math.round` (#4299).
        numIteratesRounded: computed(OpSpec::Round, [numIterates]) { unnamed },
        numIteratesClamped: computed(OpSpec::Vec(VecOp::Clamp), [numIteratesRounded, (0.0), (10_000.0)]) { unnamed },
        count: computed(OpSpec::NanTo, [numIteratesClamped, (0.0)]),
        // How many iterates it makes, as the current core names it.
        numItems: computed(OpSpec::Copy, [count]),
        // How many entries each iterate has: the function's variables.
        numDimensions: by_planner,
        // The value `f` is first applied to: the one number of a function
        // of one variable, else the tuple of its entries, which follow,
        // unused ones NaN.
        initialValue: by_planner,
        initialEntry1: by_planner,
        initialEntry2: by_planner,
        initialEntry3: by_planner,
        initialEntry4: by_planner,
        initialEntry5: by_planner,
        initialEntry6: by_planner,
        initialEntry7: by_planner,
        initialEntry8: by_planner,
        iterates: by_planner,
        allIteratesWithInitial: by_planner,
        numItemsWithInitial: computed(OpSpec::Add, [count, (1.0)]),
        finalIterate: computed(OpSpec::Sym(SymKind::ListItem), [allIteratesWithInitial, numItemsWithInitial]),
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
    }
    // Its iterates by the current core's other name.
    alternate_names {
        allIterates: iterates,
    }
    // Its iterates shown separated by commas unless `asList="false"`, as
    // a list's (LISTS-1.1).
    presentation { asList }
    attributes {
        // Its iterates are numbers, as they always are here (a function
        // that is no numeric one is refused): accepted (#2866).
        forceNumeric: On,
        // A function with a formula is iterated symbolically already, as
        // the current core's symbolic function is (`a` gives `a²`, `a⁴`):
        // accepted (#2866).
        forceSymbolic: On,
    }
    machinery: FunctionIterates,
}

/// The count prop of the list a `<functionIterates>`' prop at `position`
/// holds, by position: `numItems` for its `iterates` (its default prop,
/// `None`), `numItemsWithInitial` for its `allIteratesWithInitial`; None
/// for any other prop or type. A list of these whose count is a cell is a
/// capped list's collection (ADR 0129, amended; CORE-REQUESTS row 176).
pub(crate) fn iterates_count(
    ty: crate::components::ComponentType,
    position: Option<usize>,
) -> Option<usize> {
    if ty.def().machinery != Some(crate::components::Machinery::FunctionIterates) {
        return None;
    }
    let at = Props::AT;
    match position {
        None => Some(at.numItems),
        Some(p) if p == at.iterates => Some(at.numItems),
        Some(p) if p == at.allIteratesWithInitial => Some(at.numItemsWithInitial),
        _ => None,
    }
}

/// Whether `numIterates` is written as a number: the iterates are then
/// spliced as that many entries where listed, not a live collection.
pub(crate) fn count_written(text: Option<&str>) -> bool {
    text.is_some_and(|t| t.trim().parse::<f64>().is_ok())
}

/// The iterates of a `<functionIterates>`, by reference (#3645): what a
/// `$ref` child naming one, its `iterates` or its
/// `allIteratesWithInitial` is, made where it is written by outlining,
/// extending that reference: a list of one math per iterate (LISTS-1.3).
/// Its count is the referent's, a structural cell, so the document
/// rebuilds only when the count changes (ADR 0032).
pub(crate) mod shown {
    use super::iterates_count;
    use crate::compile::api::*;
    use crate::components::define::*;
    use crate::components::values::math_value;
    use crate::error::Result;
    use crate::program::SymKind;

    /// The prop of `ty` that counts what a reference to its prop named
    /// `name` (its default prop, `None`) lists; None for no list of
    /// iterates.
    pub(crate) fn count_of(
        ty: crate::components::ComponentType,
        name: Option<&str>,
    ) -> Option<&'static str> {
        let position = match name {
            None => None,
            Some(name) => Some(ty.prop_index(name)?),
        };
        iterates_count(ty, position).map(|at| ty.prop_defs()[at].name)
    }

    component! {
        /// The iterates, made for `$fi.iterates` and its kin.
        tags: ["_iterates"],
        flags: [internal, copyable, derived_items],
        roles: [Iterates],
        structure: Repeat { count: numComponents },
        item: MathValue(item),
        extend_value: Children,
        props {
            // The math holding the list of them.
            original: by_planner,
            numComponents: by_planner { rendered },
        }
        alternate_names {
            numItems: numComponents,
        }
        presentation { asList }
        children: Value,
        planner: Plan(plan),
    }

    /// The list, the reference it extends, and its referent's count.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let attrs = Attrs::of(ctx.record());
        let mut wiring = ElemWiring::of(ctx.component_type());
        let ChildValue::Reference(p) = attrs.children.value else {
            unreachable!("made for a reference")
        };
        let name = ctx.ref_prop_name(p);
        let count = ctx.ref_of_elem(p).and_then(|elem| {
            let ty = ctx.ref_elem_type(elem)?;
            ctx.ref_prop(elem, count_of(ty, name.as_deref())?)
        });
        let id = ctx
            .entry_math(&ListEntry::Ref(p))
            .expect("a reference is math");
        wiring.set_planned(Planned {
            original: Source::sym_expr(id, crate::program::Post::None).into(),
            numComponents: match count {
                Some(count) => Source::reference(count).into(),
                None => Wire::constant(0.0),
            },
        });
        Ok(wiring)
    }

    /// Iterate `k`: the `k`-th item of the list.
    fn item(ctx: &mut ItemCtx<'_>) -> math_value::Planned {
        let args = vec![ctx.owner(Props::PORTS.original), ctx.index()];
        math_value::Planned {
            value: Wire::computed(OpSpec::Sym(SymKind::ListItem), args),
        }
    }
}

// One initial entry for each of the `MAX_TUPLE` an iterate holds.
const _: () = assert!(
    Props::AT.initialEntry8 - Props::AT.initialEntry1 + 1 == crate::components::MAX_TUPLE,
    "an initial entry per entry of a tuple"
);

#[cfg(all(test, feature = "testing"))]
#[path = "function_iterates.spec.rs"]
mod spec;
