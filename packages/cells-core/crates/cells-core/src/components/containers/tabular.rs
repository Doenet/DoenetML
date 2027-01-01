//! `<tabular>` and its `<row>`: a table of rows, after its `<column>`s.
//!
//! Their alignment and borders are layout settings, which the view draws
//! as written (ADR 0089, `view/layout.rs`), or as the reference in one
//! reads (#4032). Each is also a property of its name, as in
//! the current core (PROPERTIES-2.1, #4023), settled when planned by the
//! same rules (`table_layout`): its own word, else the one it falls back
//! on, else its default. A tabular's `numColumns` follows its rows as
//! they change: an aggregate over them (`AggOp::NumColumns`).

use crate::compile::api::*;
use crate::components::containers::table_layout::{TableRead, own_setting, setting_words, settled};
use crate::components::define::*;
use crate::components::{AggOp, Aggregate, Collection};
use crate::error::Result;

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
            // The text a setting written with a reference reads (#4032),
            // which the view and the cells fall back on; else not made.
            hAlignRead: by_planner { text, rendered, private },
            vAlignRead: by_planner { text, rendered, private },
            topBorderRead: by_planner { text, rendered, private },
            startBorderRead: by_planner { text, rendered, private },
            bottomBorderRead: by_planner { text, rendered, private },
            endBorderRead: by_planner { text, rendered, private },
            widthRead: by_planner { text, rendered, private },
            heightRead: by_planner { text, rendered, private },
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
        let setting = |ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, name: &str, read| {
            let (own, given) = own_setting(ctx, wiring, name, read)?;
            let default = setting_words(name).map_or("", |words| words[0]);
            Ok::<_, crate::error::Error>((own, settled(ctx, wiring, name, given, default)))
        };
        let at = Props::PORTS;
        let (h_align_read, h_align) = setting(ctx, &mut wiring, "hAlign", at.hAlignRead)?;
        let (v_align_read, v_align) = setting(ctx, &mut wiring, "vAlign", at.vAlignRead)?;
        let (top_border_read, top_border) =
            setting(ctx, &mut wiring, "topBorder", at.topBorderRead)?;
        let (start_border_read, start_border) =
            setting(ctx, &mut wiring, "startBorder", at.startBorderRead)?;
        let (bottom_border_read, bottom_border) =
            setting(ctx, &mut wiring, "bottomBorder", at.bottomBorderRead)?;
        let (end_border_read, end_border) =
            setting(ctx, &mut wiring, "endBorder", at.endBorderRead)?;
        crate::components::containers::table_layout::refuse_unreadable_size(ctx, "height");
        // Not read: not made (ADR 0127).
        let height = if !ctx.reads_prop("height") {
            Wire::absent()
        } else if let Some(live) = ctx.live_own(&mut wiring, "height", TableRead::Size) {
            live
        } else {
            crate::components::containers::table_layout::written_size(ctx, "height")
                .unwrap_or_else(|| Wire::from(Source::Leaf(Leaf::GivenText(None))))
        };
        let mut read = |name: &str| {
            let text = ctx.layout_setting_read(name, &mut wiring)?;
            Ok::<_, crate::error::Error>(text.map_or_else(Wire::absent, Wire::from))
        };
        let (width_read, height_read) = (read("width")?, read("height")?);
        // A `<column>` only a build places (in a repeat or a choice) is not
        // counted here: the walk over the rows counts none.
        let columns_reach = match ctx.live_columns_reach(&mut wiring) {
            Some(live) => live,
            None => (ctx.columns_reach()).map_or_else(Wire::absent, |n| Wire::constant(n as f64)),
        };
        let planned = Planned {
            widthRead: width_read,
            heightRead: height_read,
            height,
            hAlign: h_align,
            hAlignRead: h_align_read,
            vAlign: v_align,
            vAlignRead: v_align_read,
            topBorder: top_border,
            topBorderRead: top_border_read,
            startBorder: start_border,
            startBorderRead: start_border_read,
            bottomBorder: bottom_border,
            bottomBorderRead: bottom_border_read,
            endBorder: end_border,
            endBorderRead: end_border_read,
            numColumns: Wire::from(Source::aggregate(Aggregate {
                op: AggOp::NumColumns {
                    reach: Props::PORTS.columnsReach.index() as u8,
                },
                over: Collection::TableRows,
            })),
            columnsReach: columns_reach,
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
            // The text a setting written with a reference reads (#4032),
            // which the view and the cells fall back on; else not made.
            hAlignRead: by_planner { text, rendered, private },
            vAlignRead: by_planner { text, rendered, private },
            startBorderRead: by_planner { text, rendered, private },
            bottomBorderRead: by_planner { text, rendered, private },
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
        let setting = |ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, name: &str, read| {
            let (own, mut given) = own_setting(ctx, wiring, name, read)?;
            given.extend(ctx.tabular_layout_setting(name));
            let default = setting_words(name).map_or("", |words| words[0]);
            Ok::<_, crate::error::Error>((own, settled(ctx, wiring, name, given, default)))
        };
        let at = Props::PORTS;
        let (h_align_read, h_align) = setting(ctx, &mut wiring, "hAlign", at.hAlignRead)?;
        let (v_align_read, v_align) = setting(ctx, &mut wiring, "vAlign", at.vAlignRead)?;
        let (start_border_read, start_border) =
            setting(ctx, &mut wiring, "startBorder", at.startBorderRead)?;
        let (bottom_border_read, bottom_border) =
            setting(ctx, &mut wiring, "bottomBorder", at.bottomBorderRead)?;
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
            hAlign: h_align,
            hAlignRead: h_align_read,
            vAlign: v_align,
            vAlignRead: v_align_read,
            startBorder: start_border,
            startBorderRead: start_border_read,
            bottomBorder: bottom_border,
            bottomBorderRead: bottom_border_read,
        };
        wiring.set_planned(planned);
        Ok(wiring)
    }
}

pub(crate) use tabular_tag::DEFINITION as TABULAR;

#[cfg(all(test, feature = "testing"))]
#[path = "tabular.spec.rs"]
mod tabular_spec;
