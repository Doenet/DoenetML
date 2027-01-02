//! The check, the compile's last stage: stamp the plans' template graph
//! (ADR 0032, step 8), which stands for every count and every pick and
//! fails on an element that cannot be built, check that for loops at any
//! count (ADR 0012), define it and walk it (ADR 0018, ADR 0019, ADR 0035),
//! and find what no tick changes and check every load-time choice over it
//! (ADR 0037). What it fails on, the driver boxes and compiles again.

use crate::compile::*;
use graph::CycleFindings;

/// What the check finds of a document that passes it.
pub(in crate::compile) struct Checks {
    /// The structural depth: 0 with the cycle check off.
    pub(in crate::compile) structural_depth: u32,
    /// Each port's attributes, per template by template slot.
    pub(in crate::compile) attrs: Vec<Vec<PortAttrs>>,
    /// Each select's `numToSelect`, by choice (ADR 0037).
    pub(in crate::compile) picks: Vec<(ChoiceId, PickCount)>,
    /// The options' weights of each select that writes one with a reference.
    pub(in crate::compile) weights: Vec<(ChoiceId, Vec<f64>)>,
    /// The repeats' counts' warnings and the refuse warnings.
    pub(in crate::compile) warnings: Vec<Diagnostic>,
    /// The `<math>`s an input or an action writes to, by node (#3509).
    pub(in crate::compile) written_maths: HashSet<NodeId>,
}

/// The check of `compiled`: its template graph, whose stamping fails on an
/// element that cannot be built; checked for loops at any count with
/// `check_cycles` (a cycle boxes the component it names), defined, which boxes a
/// prefill the rule refuses, and walked, which gives each port's
/// attributes, and the refuse analysis's warnings.
pub(in crate::compile) fn check(
    compiled: CompiledRef<'_>,
    check_cycles: bool,
) -> std::result::Result<Checks, Failure> {
    let mut g =
        crate::trace::span("template graph").run(|| graph::template_graph_checked(compiled))?;
    graph::check_component_orders(&g, compiled)?;
    let cycles = if check_cycles {
        let _s = crate::trace::span("cycle check");
        graph::check_cycles(&g, compiled)?
    } else {
        CycleFindings::default()
    };
    let defined = crate::trace::span("define").run(|| graph::define(&mut g, compiled))?;
    // What no tick changes, and every load-time choice over it (ADR 0037).
    let (constant, picks, ignored, weights) = crate::trace::span("constants").run(|| {
        let mut constants = graph::Constants::for_choices(&g, &defined, compiled);
        let picks = graph::check_choices(&g, &mut constants, compiled)?;
        graph::check_sizes(&mut constants, compiled)?;
        Ok::<_, Failure>((
            constants.constants(),
            picks,
            std::mem::take(&mut constants.warnings),
            std::mem::take(&mut constants.weights),
        ))
    })?;
    let attrs = defined.attrs(&g, compiled, &constant);
    let mut warnings = cycles.warnings;
    warnings.extend(ignored);
    warnings.extend(graph::refuse_warnings(&g, &defined, compiled)?);
    // A container's display setting read from a number something changes:
    // what is in it shows by what the document starts with (#3214).
    for (node, attr, (t, e)) in &compiled.plans.container_settings.read {
        let row = compiled.plans.templates[t.index()].row(*e);
        let value = (row.component_type.default_prop())
            .and_then(|name| row.component_type.prop_index(name))
            .map(|pi| g.port(*t, *e, pi));
        if value.is_some_and(|n| !constant[n.index()]) {
            let error = Error::UnsupportedAttribute {
                tag: compiled.dast.str(*node).to_string(),
                attr: attr.clone(),
            };
            warnings.push(Diagnostic::error(Some(*node), &error));
        }
    }
    // A spreadsheet's cell a later one at its place displaces is never
    // shown (spreadsheet.cell-placement).
    for &node in &g.displaced_cells {
        let warning = Diagnostic::warning(
            "cells-spreadsheet-cell-displaced",
            Some(node),
            "This `<cell>` is not shown, because a later cell is placed at the same row and column.".into(),
        );
        if !warnings.contains(&warning) {
            warnings.push(warning);
        }
    }
    warnings.extend(graph::numbers_a_reader_makes(&g, &defined, compiled));
    let written_maths = graph::written_maths(&g, &defined, compiled);
    Ok(Checks {
        structural_depth: cycles.structural_depth,
        attrs,
        picks,
        weights,
        warnings,
        written_maths,
    })
}
