//! Math notation's `latex` and `text` (#4266): an `<m>`'s, an `<me>`'s, an
//! `<md>`'s and their numbered kin's.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::error::Result;
use crate::program::{OpSpec, SymKind};

/// Its `latex`, the LaTeX it draws ([`PlanCtx::notation_latex`]), its
/// `rows` `<mrow>`s, numbered when they write no `number` as the bool
/// says, and its `text`, that LaTeX read as math and written as text, its
/// rows read apart with their numbers when it has rows (an `<md>`'s); both
/// made only when the document reads either (ADR 0127). Neither, with a
/// warning, where only a build knows the LaTeX.
/// An `<m>`'s LaTeX read as math (#3163), what a `<math>` reads of it: its
/// LaTeX in a hidden port of its own, which no unread `latex` drops.
pub(crate) fn math_of_latex(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring) -> Result<Wire> {
    // Planned where something reads it: a math, a list of maths or an operator it
    // is written in, or a reference naming it.
    let in_maths = ctx.enclosing_type().is_some_and(|ty| {
        ty.list_entry() == Some(crate::components::EntryKind::Math)
            // An operator reads each of its children as an operand.
            || ty.def().children.kind == crate::components::ChildrenKind::List
    });
    // The one child of a `<choice>` is the math it records when chosen.
    let in_choice = ctx.enclosing_type() == Some(crate::components::ComponentType::Choice);
    // A bare reference to it reads its math too (#4267).
    if !in_choice
        && !ctx.written_as_value()
        && !in_maths
        && !crate::compile::reads_name("math")
        && !ctx.named_by_bare_reference()
    {
        return Ok(Wire::absent());
    }
    if let Some(latex) = wiring.given_port(GivenId::Children(0)) {
        return Ok(Wire::computed(
            OpSpec::Sym(SymKind::LatexAsMath),
            vec![latex],
        ));
    }
    match ctx.notation_latex(wiring, None)? {
        Some((latex, _)) => {
            let latex = wiring.hidden(latex);
            Ok(Wire::computed(
                OpSpec::Sym(SymKind::LatexAsMath),
                vec![latex],
            ))
        }
        None => Ok(Wire::absent()),
    }
}

/// An `<m>` of one literal text, where its `latex` is read (a label of
/// one `<m>` reads it): that LaTeX a given text, which a change written
/// to the label sets (#4375), and what its `latex`, `text` and `math`
/// read.
pub(crate) fn given_latex(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring) {
    if !ctx.reads_prop("latex") {
        return;
    }
    if let Some(id) = ctx.sole_literal_trimmed() {
        wiring.hidden_wire(Wire::given_text(GivenId::Children(0), id));
    }
}

pub(crate) fn latex_and_text(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    rows: Option<bool>,
) -> Result<(Wire, Wire)> {
    // A bare reference to an `<me>` reads its text (#4267).
    if !ctx.reads_prop("latex") && !ctx.reads_prop("text") && !ctx.named_by_bare_reference() {
        return Ok((Wire::absent(), Wire::absent()));
    }
    if rows.is_none()
        && let Some(latex) = wiring.given_port(GivenId::Children(0))
    {
        let text = Source::computed(
            OpSpec::Sym(SymKind::NotationText { rows: false }),
            vec![latex],
        );
        return Ok((
            Wire::from(Source::Flow(Flow::Alias(Arg::Own(latex)))),
            Wire::from(text),
        ));
    }
    let rows = rows.map(|numbered| (ComponentType::MathRow, numbered));
    let Some((latex, rows)) = ctx.notation_latex(wiring, rows)? else {
        let tag = ctx.component_type().tag();
        ctx.warn(
            "cells-unsupported",
            &format!(
                "this <{tag}>'s LaTeX is not known: it holds what has no LaTeX or text (a block such as a <p>), rows from a conditional, a collect or a repeat holding more than rows, or a row whose number is a reference"
            ),
        );
        return Ok((Wire::absent(), Wire::absent()));
    };
    let latex = wiring.hidden(latex);
    let text = Source::computed(OpSpec::Sym(SymKind::NotationText { rows }), vec![latex]);
    Ok((
        Wire::from(Source::Flow(Flow::Alias(Arg::Own(latex)))),
        Wire::from(text),
    ))
}
