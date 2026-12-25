//! Numbered equations (ADR 0044, amended): `<men>`, `<mdn>` and an
//! `<mrow>`. Each numbered one holds its number as an aggregate over the
//! numbered equations of the document up to it
//! ([`Collection::Equations`](crate::components::Collection::Equations)),
//! wired by the build as a section's number is, and its `equationTag`, that
//! number as text, which a `<ref>` to it shows as "(1)".

use crate::program::{OpSpec, SymKind, texts::Sep};

/// An equation's number as text, its `equationTag`: a join of its
/// `equationNumber`, made as a join is when a count changes (ADR 0058).
const TAG: OpSpec = OpSpec::Sym(SymKind::JoinWith {
    n: 1,
    kinds: 0,
    sep: Sep::Dot,
});

/// `<men>`: one displayed equation, numbered.
pub(crate) mod numbered_equation {
    use crate::compile::api::*;
    use crate::components::define::*;

    component! {
        /// `<men>`: displayed math notation, an `<me>` that is numbered
        /// among the document's equations: its `equationNumber` counts them
        /// up to it, and its `equationTag` is that number as text.
        tags: ["men"],
        flags: [container],
        encloses: Notation,
        props {
            equationNumber: aggregate(Count, Equations) { rendered },
            equationTag: computed(super::TAG, [equationNumber]) { text, rendered },
            // Its LaTeX and that LaTeX's text, as an `<me>`'s (#4266).
            latex: by_planner { text, derived },
            text: by_planner { text, derived },
            // Its LaTeX read as math, as an `<me>`'s: what a choice of it
            // reads (#3723).
            math: by_planner,
            // Planned as a display setting is (ADR 0071).
            hide: display,
            // Attributes read back as the current core shows them (ADR 0124).
            positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
            ..anchor
        }
        planner: Plan(plan),
    }

    const ROWS: Option<bool> = None;

    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        let (latex, text) =
            crate::components::containers::notation::latex_and_text(ctx, &mut wiring, ROWS)?;
        let math = crate::components::containers::notation::math_of_latex(ctx, &mut wiring)?;
        wiring.set_planned(Planned { latex, text, math });
        Ok(wiring)
    }
}

/// `<mdn>`: an `<md>` whose rows are numbered.
pub(crate) mod numbered_display_math {
    use crate::compile::api::*;
    use crate::components::define::*;

    component! {
        /// `<mdn>`: displayed math notation, one line per `<mrow>`, as an
        /// `<md>`; each row is numbered unless its own `number` says not.
        tags: ["mdn"],
        flags: [container],
        encloses: Notation,
        props {
            // Its LaTeX and that LaTeX's text, as an `<md>`'s (#4266).
            latex: by_planner { text, derived },
            text: by_planner { text, derived },
            // Planned as a display setting is (ADR 0071).
            hide: display,
            // Attributes read back as the current core shows them (ADR 0124).
            positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
            ..anchor
        }
        planner: Plan(plan),
    }

    const ROWS: Option<bool> = Some(true);

    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        let (latex, text) =
            crate::components::containers::notation::latex_and_text(ctx, &mut wiring, ROWS)?;
        wiring.set_planned(Planned { latex, text });
        Ok(wiring)
    }
}

/// `<mrow>`: one line of a display, numbered or not.
pub(crate) mod math_row {
    use crate::compile::api::*;
    use crate::components::ComponentType;
    use crate::components::define::*;
    use crate::error::{Error, Result};

    component! {
        /// `<mrow>`: one line of an `<md>` or an `<mdn>`, LaTeX like an
        /// `<m>`. It is `numbered` by its own `number`, a literal, else
        /// when it sits in an `<mdn>`; numbered, its `equationNumber` counts
        /// the document's numbered equations up to it, and its `equationTag`
        /// is that number as text, empty otherwise.
        tags: ["mrow"],
        flags: [container],
        encloses: Notation,
        props {
            numbered: by_planner { rendered },
            equationNumber: aggregate(Count, Equations) { rendered },
            equationTag: by_planner { text, rendered },
            // Its LaTeX and that LaTeX's text, as an `<m>`'s (#4266).
            latex: by_planner { text, derived },
            text: by_planner { text, derived },
            // Planned as a display setting is (ADR 0071): a hidden row is
            // left out of its display.
            hide: display,
            // Attributes read back as the current core shows them (ADR 0124).
            positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
            // As an `<m>`'s: its display draws it.
            ..anchor
        }
        combined_props {
            anchor: [anchorX, anchorY],
        }
        attributes {
            number: LiteralFlag,
        }
        planner: Plan(plan),
    }

    /// Whether it is numbered, decided when compiled: its `number`
    /// attribute, which must be a literal (whether it is numbered decides
    /// what each equation after it counts), else whether the display it
    /// sits in, through the structure, is an `<mdn>`.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let attrs = Attrs::of(ctx.record());
        let numbered = match attrs.number {
            Some(Some(on)) => on,
            Some(None) => {
                return Err(Error::Unsupported(
                    "'number' on an <mrow> must be a literal true or false: \
                     it decides what the equations after it count"
                        .into(),
                ));
            }
            None => ctx.enclosing_type() == Some(ComponentType::NumberedDisplayMath),
        };
        let tag = if numbered {
            Source::computed(super::TAG, vec![Props::PORTS.equationNumber])
        } else {
            Source::Leaf(Leaf::GivenText(Some(ctx.intern(""))))
        };
        let mut wiring = ElemWiring::of(ctx.component_type());
        let (latex, text) =
            crate::components::containers::notation::latex_and_text(ctx, &mut wiring, None)?;
        wiring.set_planned(Planned {
            numbered: Wire::constant(f64::from(numbered)),
            equationTag: tag.into(),
            latex,
            text,
        });
        Ok(wiring)
    }
}
