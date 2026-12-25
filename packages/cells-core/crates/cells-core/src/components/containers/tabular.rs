//! `<tabular>` and its `<row>`: a table of rows, after its `<column>`s.
//!
//! Their alignment and borders are layout settings written as literals
//! (ADR 0089: a reference in one is refused), which the view draws as
//! written (`view/layout.rs`). Each is also a property of its name, as in
//! the current core (PROPERTIES-2.1, #4023), settled when planned by the
//! same rules (`table_layout`): its own word, else the one it falls back
//! on, else its default. A tabular's `numColumns` follows its rows as
//! they change: an aggregate over them (`AggOp::NumColumns`).

use crate::compile::api::*;
use crate::components::containers::table_layout::{BORDERS, HALIGNS, VALIGNS};
use crate::components::define::*;
use crate::components::{AggOp, Aggregate, Collection};
use crate::error::Result;

/// A text property settled when planned.
pub(super) fn given_text(ctx: &mut PlanCtx<'_, '_>, text: &str) -> Wire {
    Wire::from(Source::Leaf(Leaf::GivenText(Some(ctx.intern(text)))))
}

/// `<tabular>`.
pub(crate) mod tabular_tag {
    use super::*;

    component! {
        /// `<tabular>`: a table of `<row>`s, after its `<column>`s. Its
        /// size is presentation, as written (ADR 0089); its alignment and
        /// borders are its own words, else their defaults, and a cell's
        /// fall back on its row's, its column's and the tabular's.
        tags: ["tabular"],
        flags: [container, gathered_whole],
        list_item: Top,
        props {
            hAlign: by_planner { text, derived },
            vAlign: by_planner { text, derived },
            topBorder: by_planner { text, derived },
            startBorder: by_planner { text, derived },
            bottomBorder: by_planner { text, derived },
            endBorder: by_planner { text, derived },
            // The columns it draws: the furthest an active row reaches or
            // a `<column>` lands at (`tabular.num-columns`).
            numColumns: by_planner { derived },
            // The furthest column a `<column>` lands at, which
            // `numColumns` reads.
            columnsReach: by_planner { private },
            // Shown or not, a display setting (ADR 0071, #2982).
            hide: display,
            // Attributes read back as the current core shows them (ADR 0124).
            width: echo("100%"),
            // Its `height` as the current core writes a size, blank when
            // not written.
            height: by_planner { text, derived },
        }
        presentation { width, height, halign, valign, topBorder, startBorder, bottomBorder, endBorder }
        planner: Plan(plan),
    }

    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        let setting = |ctx: &mut PlanCtx<'_, '_>, name: &str, values: &[&str]| {
            let word = ctx.own_layout_setting(name).unwrap_or(values[0]);
            given_text(ctx, word)
        };
        // Not read: not made (ADR 0127).
        let height = if !ctx.reads_prop("height") {
            Wire::absent()
        } else {
            crate::components::containers::table_layout::written_size(ctx, "height")?
                .unwrap_or_else(|| Wire::from(Source::Leaf(Leaf::GivenText(None))))
        };
        let planned = Planned {
            height,
            hAlign: setting(ctx, "hAlign", HALIGNS),
            vAlign: setting(ctx, "vAlign", VALIGNS),
            topBorder: setting(ctx, "topBorder", BORDERS),
            startBorder: setting(ctx, "startBorder", BORDERS),
            bottomBorder: setting(ctx, "bottomBorder", BORDERS),
            endBorder: setting(ctx, "endBorder", BORDERS),
            numColumns: Wire::from(Source::aggregate(Aggregate {
                op: AggOp::NumColumns {
                    reach: Props::PORTS.columnsReach.index() as u8,
                },
                over: Collection::TableRows,
            })),
            // A `<column>` only a build places (in a repeat or a choice)
            // is not counted here: the walk over the rows counts none.
            columnsReach: Wire::from(Source::constant(
                ctx.columns_reach()
                    .map_or(crate::compile::api::NO_VALUE, |n| n as f64),
            )),
        };
        wiring.set_planned(planned);
        Ok(wiring)
    }
}

/// `<row>`.
pub(crate) mod row {
    use super::*;

    component! {
        /// `<row>` of a tabular or a spreadsheet: its alignment and borders,
        /// its own words, else its tabular's, else their defaults, and
        /// whether it is a header row. Where it lands (`rowNum`) is
        /// presentation, as written (ADR 0089).
        tags: ["row"],
        flags: [container, gathered_whole],
        props {
            hAlign: by_planner { text, derived },
            vAlign: by_planner { text, derived },
            startBorder: by_planner { text, derived },
            bottomBorder: by_planner { text, derived },
            // Attributes read back as the current core shows them (ADR 0124).
            header: echo("false"),
            rowNum: echo(""),
            // Shown or not, a display setting (ADR 0071, #2982).
            hide: display,
            // Whether it is a header row, live where its `header` is a
            // reference (`header="$bi"`, CORE-REQUESTS row 135), which its
            // cells' `inHeader` and a spreadsheet's view follow; else not
            // made, the view reading the literal.
            headerFlag: by_planner { private, boolean },
        }
        presentation { rowNum, header, halign, valign, startBorder, bottomBorder }
        attributes {
            header: OptFlag,
        }
        planner: Plan(plan),
    }

    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        crate::components::containers::spreadsheet::check_places(ctx, &["rowNum"]);
        let mut wiring = ElemWiring::of(ctx.component_type());
        let setting = |ctx: &mut PlanCtx<'_, '_>, name: &str, values: &[&str]| {
            let word = ctx
                .own_layout_setting(name)
                .or_else(|| ctx.tabular_layout_setting(name))
                .unwrap_or(values[0]);
            given_text(ctx, word)
        };
        // Written with something in it, and not as text alone: a
        // reference (a bare `header` is on, a literal).
        let reference = ctx
            .written_attr_nodes("header")
            .is_some_and(|nodes| !nodes.is_empty())
            && ctx.written_attr_text("header").is_none();
        let header = match Attrs::of(ctx.record()).header {
            Some(source) if reference => Wire::from(source),
            _ => Wire::absent(),
        };
        let planned = Planned {
            headerFlag: header,
            hAlign: setting(ctx, "hAlign", HALIGNS),
            vAlign: setting(ctx, "vAlign", VALIGNS),
            startBorder: setting(ctx, "startBorder", BORDERS),
            bottomBorder: setting(ctx, "bottomBorder", BORDERS),
        };
        wiring.set_planned(planned);
        Ok(wiring)
    }
}

pub(crate) use tabular_tag::DEFINITION as TABULAR;

#[cfg(all(test, feature = "testing"))]
#[path = "tabular.spec.rs"]
mod tabular_spec;
