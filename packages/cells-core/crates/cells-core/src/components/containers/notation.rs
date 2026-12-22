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
pub(crate) fn latex_and_text(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    rows: Option<bool>,
) -> Result<(Wire, Wire)> {
    if !ctx.reads_prop("latex") && !ctx.reads_prop("text") {
        return Ok((Wire::absent(), Wire::absent()));
    }
    let rows = rows.map(|numbered| (ComponentType::MathRow, numbered));
    let Some((latex, rows)) = ctx.notation_latex(wiring, rows)? else {
        let tag = ctx.component_type().tag();
        ctx.warn(
            "cells-unsupported",
            &format!(
                "this <{tag}>'s LaTeX is not known: it holds what has no LaTeX or text (a block such as a <p>), or a row whose number is a reference"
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
