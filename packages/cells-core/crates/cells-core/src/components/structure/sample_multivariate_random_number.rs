//! `<sampleMultivariateRandomNumber>`: its definition and its planner.

use super::select_random_numbers::plan_draws;
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::{Dist, Reduction, VecOp};

component! {
    /// `<sampleMultivariateRandomNumber type="hypergeometric"
    /// numInCategories="5 3 2" numDraws="4">`: one number per category,
    /// drawn together, how many of each `numDraws` items drawn without
    /// replacement take from a population of the categories' sizes; no
    /// value where those describe no population (ADR 0067). Drawn at load
    /// from the document seed, so its parameters must be constants (ADR
    /// 0037), and a copy draws what its referent drew (ADR 0059); the
    /// current core's `resample` action is not supported. Each
    /// category's mean and variance are its named sequences `means` and
    /// `variances` (ADR 0086).
    tags: ["sampleMultivariateRandomNumber"],
    flags: [copyable],
    default_prop: numbers,
    props {
        // How many times `resample` drew again (#3011): its draws are its
        // draw drawn again this many times, saved and restored.
        resampleCount: by_planner { private, written_by_action },
        // How many it picks: `numItems`, the one name a collection's count
        // has (LISTS-2.3).
        numItems: list_len { rendered },
        numCategories: by_planner,
        numTotal: by_planner,
        numDraws: by_planner,
        // How many are in each category, as a list (`5, 3`), as the
        // current core's (#2866); made only where read (ADR 0127).
        numInCategories: by_planner { text, derived },
        // Attributes read back as the current core shows them (ADR 0124).
        r#type: echo_choice(&["hypergeometric"]),
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
    }
    list {
        names: [numbers, values, sampledValues],
        item: number,
        values: number of Number,
        rendered: true,
        sequences: [means, variances],
    }
    // Whether a renderer shows the entries separated by commas.
    presentation { asList }
    attributes {
        r#type: Text,
        numInCategories: Scalars,
        numDraws: Scalar,
    }
    // `resample` draws again from the same parameters (CHOICES-1.1, #3011).
    actions { resample: resample }
    params { RESAMPLES }
    counted_entries { pieces: categories, count: one_each }
    children: None,
    planner: Plan(plan),
}

/// `resample`: one more redraw.
fn resample(view: &crate::document::ActionView<'_>, _args: &[f64]) -> Vec<crate::tick::Request> {
    let at = Props::AT.resampleCount;
    vec![view.request(at, view.value(at) + 1.0)]
}

/// What decides its draw: all of it.
const DRAW_ON: DrawOn = DrawOn {
    attrs: &[attr::r#type, attr::numInCategories, attr::numDraws],
    children: false,
    resample: Some(Props::PORTS.resampleCount),
};

/// Its list: one number per category, a `VecOp::Draws` of
/// [`Dist::MultivariateHypergeometric`] over `numDraws` and the sizes
/// ([`plan_draws`]); without `numDraws`, no value.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut attrs = Attrs::of(ctx.record());
    match attrs.r#type.as_deref().map(str::trim) {
        Some(t) if t.eq_ignore_ascii_case("hypergeometric") => {}
        Some(t) => {
            return Err(Error::Unsupported(format!(
                "<sampleMultivariateRandomNumber type=\"{t}\">: only hypergeometric"
            )));
        }
        None => {
            return Err(Error::UnsupportedFor {
                reason: "needsType",
                message: "<sampleMultivariateRandomNumber> without a type: it has no default"
                    .into(),
            });
        }
    }
    // A list of categories by reference is its entries (#2987).
    attrs.numInCategories = super::select_random_numbers::spliced_numbers(
        ctx,
        std::mem::take(&mut attrs.numInCategories),
    )?;
    let k = attrs.numInCategories.len();
    // No categories describe no population: no numbers, with a warning
    // (`doenet-w0135`), as in the current core (#3913).
    if k == 0 {
        let draws = ctx
            .written_attr_text("numDraws")
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty());
        let shown = draws.clone().unwrap_or_else(|| "not set".into());
        ctx.warn_with(
            "doenet-w0135",
            &format!(
                "Invalid numInCategories (not set) or numDraws ({shown}) for a multivariate hypergeometric random variable. numInCategories must list at least one category, each a non-negative whole number, and numDraws must be a non-negative whole number no larger than their total."
            ),
            &[
                ("numInCategories", "not-set".into()),
                ("numDraws", draws.unwrap_or_else(|| "not-set".into())),
            ],
        );
    }
    let num_categories = Wire::constant(k as f64);
    let Some(num_draws) = attrs.numDraws else {
        let mut wiring = ElemWiring::with_list(ctx.component_type(), k);
        wiring.set_entries((0..k).map(|_| Wire::absent()).collect());
        // No draws: no distribution, so no moments, as no values.
        for name in ["means", "variances"] {
            wiring.set_sequence(name, (0..k).map(|_| Wire::absent()).collect());
        }
        let in_cats = in_categories(ctx, &mut wiring, Err(&attrs.numInCategories));
        wiring.set_planned(Planned {
            resampleCount: Wire::param(param::RESAMPLES, 0.0),
            numCategories: num_categories,
            numTotal: Wire::absent(),
            numDraws: Wire::absent(),
            numInCategories: in_cats,
        });
        return Ok(wiring);
    };
    let dist = Dist::MultivariateHypergeometric;
    let (mut wiring, inputs) = plan_draws(
        ctx,
        dist,
        k,
        vec![num_draws],
        attrs.numInCategories,
        DRAW_ON,
        None,
    )?;
    // Each category's mean and variance (`VecOp::Moments` of the
    // multivariate hypergeometric, ADR 0086).
    let moments = if k == 0 {
        Vec::new()
    } else {
        let op = VecOp::Moments {
            dist,
            n_exclude: byte(k),
        };
        wiring.hidden_vector(op, inputs.clone())
    };
    let (means, variances) = moments.split_at(k.min(moments.len()));
    wiring.set_sequence("means", means.iter().map(|&p| Wire::own(p)).collect());
    wiring.set_sequence(
        "variances",
        variances.iter().map(|&p| Wire::own(p)).collect(),
    );
    let num_total = if k == 0 {
        Wire::constant(0.0)
    } else {
        let op = VecOp::Reduce {
            op: Reduction::Sum,
            n: byte(k),
        };
        Source::vector(op, inputs[1..].to_vec()).into()
    };
    let in_cats = in_categories(ctx, &mut wiring, Ok(&inputs[1..]));
    wiring.set_planned(Planned {
        resampleCount: Wire::param(param::RESAMPLES, 0.0),
        numCategories: num_categories,
        numTotal: num_total,
        numDraws: Wire::own(inputs[0]),
        numInCategories: in_cats,
    });
    Ok(wiring)
}

/// What its record writes in `numInCategories`, one number per category:
/// a reference among them may name a list of several.
fn categories(record: &Record) -> Vec<ListPiece> {
    Attrs::of(record)
        .numInCategories
        .into_iter()
        .map(|s| match s {
            Source::Flow(Flow::Alias(Arg::Ref(p, crate::compile::ir::Sel::Whole))) => {
                ListPiece::Reference(p)
            }
            _ => ListPiece::Text(String::new()),
        })
        .collect()
}

/// How many numbers it draws: one per category.
fn one_each(_: &Record, categories: usize) -> Option<usize> {
    Some(categories)
}

/// Its `numInCategories` where read: the categories joined as a list
/// (`5, 3`), from the draw's ports, or as written where there is no draw.
fn in_categories(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    from: std::result::Result<&[Port], &[Source]>,
) -> Wire {
    if !ctx.reads_prop("numInCategories") {
        return Wire::absent();
    }
    let ports: Vec<Port> = match from {
        Ok(ports) => ports.to_vec(),
        Err(written) => written.iter().map(|s| wiring.hidden(s.clone())).collect(),
    };
    if ports.is_empty() {
        return Wire::from(Source::Leaf(Leaf::GivenText(Some(ctx.intern("")))));
    }
    crate::components::values::join(ports, false).into()
}

#[cfg(test)]
#[path = "sample_multivariate_random_number.spec.rs"]
mod spec;
