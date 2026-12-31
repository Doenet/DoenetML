//! Layout and presentation containers beside the text markup: a titled
//! `<table>` around a `<tabular>`, a tabular's `<column>`, an `<sbsGroup>` of
//! side-by-sides, a
//! `<latex>` snippet, the graph's axis labels, and the
//! PreTeXt wrappers `<pretext>`, `<article>` and `<book>`.
//!
//! Only a table has a prop, its `number` flag: what each looks like is its
//! renderer's, from its
//! children and its attributes. What the core cares about is where its
//! sections are numbered, and what it shows in text. A table numbers the
//! sections inside it among themselves, as a figure does, and itself
//! takes no place among them: its number ("Table 2") runs through the
//! document apart from the sections, shared with the figures (ADR 0044,
//! see [`blocks`](super::blocks)). An sbsGroup and the PreTeXt
//! wrappers are looked through: a section inside one is numbered among the
//! sections around it.

use crate::components::{ComponentDef, ComponentType};
use crate::dast::{Dast, NodeId, NodeKind};
use crate::diagnostics::Sink;

/// The definition of `<table>`.
mod table {
    use crate::compile::api::*;
    use crate::components::ComponentType;
    use crate::components::define::*;
    use crate::error::Result;

    component! {
        /// A table: its `<title>`, under its name, "Table 2", its number
        /// shared with the figures (ADR 0044) unless `number="false"`,
        /// then its content, usually a `<tabular>`. Its number and its
        /// name are its `tableEnumeration` and `tableName` (#3001).
        tags: ["table"],
        flags: [container],
        counted: Figures(numbered),
        props {
            // Whether it is numbered, its `number`: an attribute, no
            // property, as on the current core.
            numbered: by_planner { rendered, private },
            // Its place among the numbered figures and tables, NaN when
            // not numbered.
            tableNumber: aggregate(Count, Figures) { private },
            // That number while it is numbered, NaN while not: the count
            // takes it behind a `number` given by a reference.
            tableShown: by_planner { private },
            tableEnumeration: by_planner { text },
            tableName: by_planner { text },
            // Its `<title>`'s text, the missing value with none.
            title: by_planner { text },
            // Shown or not, a display setting (ADR 0071, #2982).
            hide: display,
        }
        presentation { suppressTableNameInTitle }
        attributes {
            number: Flag(true),
        }
        planner: Plan(plan),
    }

    /// Its last `<title>`'s text, as a section's title reads it; the
    /// missing value with none (table.title).
    fn title_text(ctx: &mut PlanCtx<'_, '_>) -> Source {
        match ctx.kept_child_text(ComponentType::Title) {
            Some(Some(text)) => Source::Leaf(Leaf::GivenText(Some(ctx.intern(&text)))),
            // A title holding a reference or an element: its text joined
            // in the tick.
            Some(None) => match ctx.kept_child(ComponentType::Title) {
                Some(title) => title.port(crate::components::containers::title::VALUE),
                None => Source::absent(),
            },
            None => Source::constant(crate::program::MISSING),
        }
    }

    /// Its name: "Table", then its number when it has one; its title.
    pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ComponentType::Table);
        let attrs = Attrs::of(ctx.record());
        let numbered = super::number_flag(attrs.number);
        let at = Props::PORTS;
        let shown = super::shown_number(&mut wiring, &numbered, at.tableNumber, at.numbered);
        let word = ctx
            .host_word("table-name")
            .unwrap_or_else(|| "Table".into());
        let name = super::counted_name(ctx, &mut wiring, &word, at.tableShown);
        let enumeration = super::enumeration(&mut wiring, &numbered, at.tableNumber, at.numbered);
        wiring.set_planned(Planned {
            numbered: numbered.into(),
            tableShown: shown.into(),
            tableEnumeration: enumeration.into(),
            tableName: name.into(),
            title: title_text(ctx).into(),
        });
        Ok(wiring)
    }
}

/// A figure's or a table's number as text, its `figureEnumeration` or
/// `tableEnumeration` (#3001), from its count at port `number`: the
/// missing value while it is not numbered, by its `numbered` flag `flag`
/// (port `numbered` when a reference gives it).
pub(crate) fn enumeration(
    wiring: &mut crate::compile::api::ElemWiring,
    flag: &crate::compile::api::Source,
    number: crate::compile::api::Port,
    numbered: crate::compile::api::Port,
) -> crate::compile::api::Source {
    use crate::compile::api::*;
    use crate::program::{MISSING, OpSpec, SymKind, VecOp, texts::Sep};
    let text = |number| {
        Source::computed(
            OpSpec::Sym(SymKind::JoinWith {
                n: 1,
                kinds: 0,
                sep: Sep::Dot,
            }),
            vec![number],
        )
    };
    match flag {
        Source::Leaf(Leaf::Const(on)) if *on != 0.0 => text(number),
        Source::Leaf(Leaf::Const(_)) => Source::constant(MISSING),
        _ => {
            let pick = wiring.hidden(Source::computed_k(OpSpec::Add, numbered, 1.0));
            let off = wiring.hidden(Source::constant(MISSING));
            let on = wiring.hidden(text(number));
            Source::vector(VecOp::Choose { n: 2 }, vec![pick, off, on])
        }
    }
}

/// A figure's or a table's `number`: a constant as written, which the
/// count of the figures reads; one given by a reference follows it.
pub(crate) fn number_flag(number: crate::compile::api::Source) -> crate::compile::api::Source {
    use crate::compile::api::*;
    match number {
        Source::Leaf(Leaf::Given(v, _)) => Source::constant(v),
        other => other,
    }
}

/// A figure's or a table's number as it shows: its count, from port
/// `number`, while `numbered` is on; NaN while off, when a reference gives
/// it (`number="$b"`), as the count takes it behind that flag.
pub(crate) fn shown_number(
    wiring: &mut crate::compile::api::ElemWiring,
    flag: &crate::compile::api::Source,
    number: crate::compile::api::Port,
    numbered: crate::compile::api::Port,
) -> crate::compile::api::Source {
    use crate::compile::api::*;
    if matches!(flag, Source::Leaf(Leaf::Const(_))) {
        return Source::own(number);
    }
    let pick = wiring.hidden(Source::computed_k(
        crate::program::OpSpec::Add,
        numbered,
        1.0,
    ));
    let off = wiring.hidden(Source::constant(NO_VALUE));
    Source::vector(
        crate::program::VecOp::Choose { n: 2 },
        vec![pick, off, number],
    )
}

/// A figure's or a table's name (#3001): `word` ("Figure", "Table", or
/// the host's word in the document's language, CORE-REQUESTS 217), then
/// its number, from port `number`, when it has one.
pub(crate) fn counted_name(
    ctx: &mut crate::compile::api::PlanCtx<'_, '_>,
    wiring: &mut crate::compile::api::ElemWiring,
    word: &str,
    number: crate::compile::api::Port,
) -> crate::compile::api::Source {
    use crate::compile::api::*;
    let word = Source::Leaf(Leaf::GivenText(Some(ctx.intern(word))));
    let word = wiring.hidden(word);
    let join = crate::program::OpSpec::Sym(crate::program::SymKind::JoinWith {
        n: 2,
        kinds: 0,
        sep: crate::program::texts::Sep::Words,
    });
    Source::computed(join, vec![word, number])
}

/// The definition of `<sbsGroup>`.
mod sbs_group {
    use super::super::table_layout::{
        fit_panels, margins_written, valigns_written, widths_written,
    };
    use crate::compile::api::*;
    use crate::components::ComponentType;
    use crate::components::define::*;
    use crate::error::Result;

    component! {
        /// A group of `<sideBySide>`s, one above the other, sharing the
        /// widths, margins and alignments a side-by-side gives none of:
        /// presentation, as written (ADR 0089).
        tags: ["sbsGroup"],
        flags: [container, gathered_whole],
        structure: Transparent,
        // The layout it gives a row of as many panels as its widest, read
        // back as the current core's.
        sequence: [widths, vAligns] quiet [widths, vAligns],
        props {
            margin1: by_planner,
            margin2: by_planner,
            gapWidth: by_planner,
            // Sizes are percents here, as a side-by-side's.
            absoluteMeasurements: echo("false"),
            // The text each reads where it is written with a reference
            // (#4032), which its side-by-sides fall back on.
            widthsRead: by_planner { text, rendered, private },
            widthRead: by_planner { text, rendered, private },
            marginsRead: by_planner { text, rendered, private },
            vAlignsRead: by_planner { text, rendered, private },
            vAlignRead: by_planner { text, rendered, private },
        }
        combined_props {
            margins: [margin1, margin2],
        }
        presentation { width, widths, margins, valign, valigns }
        planner: Plan(plan),
    }

    /// Its layout from its attributes as written, in rows of as many
    /// panels as its widest `<sideBySide>`; absent where it can't count
    /// them.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        crate::components::containers::side_by_side::refuse_unreadable(ctx);
        let ty = ComponentType::SbsGroup;
        let count = ctx.most_held_by(ComponentType::SideBySide);
        let mut wiring = ElemWiring::with_list(ty, count.unwrap_or(0));
        let mut live = false;
        let mut read = |name: &str| {
            let text = ctx.layout_setting_read(name, &mut wiring)?;
            live |= text.is_some();
            Ok::<_, crate::error::Error>(text.map_or_else(Wire::absent, Wire::from))
        };
        let (widths_read, width_read) = (read("widths")?, read("width")?);
        let (margins_read, valigns_read) = (read("margins")?, read("vAligns")?);
        let valign_read = read("vAlign")?;
        let Some(n) = count else {
            wiring.set_planned(Planned {
                widthsRead: widths_read,
                widthRead: width_read,
                marginsRead: margins_read,
                vAlignsRead: valigns_read,
                vAlignRead: valign_read,
                margin1: Wire::absent(),
                margin2: Wire::absent(),
                gapWidth: Wire::absent(),
            });
            return Ok(wiring);
        };
        if live {
            let own = super::super::side_by_side::LAYOUT
                .map(|name| ctx.live_layout_text(name).unwrap_or_else(Source::absent));
            let none = own.iter().map(|_| Source::absent()).collect::<Vec<_>>();
            let [margin1, margin2, gap] =
                super::super::side_by_side::live_layout(ctx, &mut wiring, n, own, none)?;
            wiring.set_planned(Planned {
                widthsRead: widths_read,
                widthRead: width_read,
                marginsRead: margins_read,
                vAlignsRead: valigns_read,
                vAlignRead: valign_read,
                margin1,
                margin2,
                gapWidth: gap,
            });
            return Ok(wiring);
        }
        let written = |name: &str| ctx.written_attr_text(name);
        let widths: Vec<Option<f64>> =
            widths_written(written("widths").as_deref(), written("width").as_deref(), n)
                .into_iter()
                .map(Option::flatten)
                .collect();
        let margins =
            margins_written(written("margins").as_deref()).unwrap_or_else(|| vec![None, None]);
        let valigns = valigns_written(
            written("valigns").as_deref(),
            written("valign").as_deref(),
            n,
        );
        let (widths, margins, gap) = fit_panels(n, &widths, &margins);
        wiring.set_sequence("widths", widths.into_iter().map(Wire::constant).collect());
        let valigns = valigns
            .iter()
            .map(|v| {
                super::super::side_by_side::fixed_text(
                    ctx,
                    &mut wiring,
                    v.as_deref().unwrap_or("top"),
                )
            })
            .collect();
        wiring.set_sequence("vAligns", valigns);
        wiring.set_planned(Planned {
            widthsRead: widths_read,
            widthRead: width_read,
            marginsRead: margins_read,
            vAlignsRead: valigns_read,
            vAlignRead: valign_read,
            margin1: Wire::constant(margins[0]),
            margin2: Wire::constant(margins[1]),
            gapWidth: Wire::constant(gap),
        });
        Ok(wiring)
    }
}

/// The definition of `<column>`, a table's.
mod col {
    use crate::compile::api::*;
    use crate::components::define::*;

    component! {
        /// A column of a `<tabular>` or a `<spreadsheet>`: its width,
        /// alignment and borders, which the cells fall back on.
        /// Presentation, as written (ADR 0089): the table draws it, and it
        /// draws nothing itself. A `<matrix>`'s `<column>` is its own type
        /// (ADR 0055); `<col>` is the old name, retired as in the current
        /// core.
        tags: ["column"],
        // Its table draws by its settings, which may follow a reference.
        flags: [container, read_by_view],
        renders: Never,
        props {
            // Its `width` as the current core writes a size ("35%",
            // "40px"), blank when not written (`spreadsheet.rows-and-columns`).
            width: by_planner { text, derived },
            // Where it lands, and its own alignment and borders, read back
            // as written (ADR 0124): a setting's word, blank when not
            // written or no word of its (an error at the cells that read it).
            colNum: echo(""),
            hAlign: by_planner { text, derived },
            topBorder: by_planner { text, derived },
            endBorder: by_planner { text, derived },
            // The text a setting written with a reference reads (#4032),
            // which the view and the cells fall back on; else not made.
            hAlignRead: by_planner { text, rendered, private },
            topBorderRead: by_planner { text, rendered, private },
            endBorderRead: by_planner { text, rendered, private },
            widthRead: by_planner { text, rendered, private },
            colNumRead: by_planner { text, rendered, private },
        }
        presentation { colNum, width, halign, topBorder, endBorder }
        planner: Plan(plan),
    }

    /// Nothing of its own: a `colNum` that names no column (below 1, or no
    /// number or letters) is an error at it, and the column lands one past
    /// the one before it (`tabular.column-placement`, DIAGNOSTICS-2.8).
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        use crate::components::containers::table_layout::{self, ColNum, TableRead, col_num};
        let written = ctx.written_attr_text("colNum");
        if col_num(written.as_deref()) == ColNum::Bad {
            let text = written.unwrap_or_default();
            ctx.error_not_boxing(&crate::error::Error::BadParameter {
                attr: "colNum".into(),
                text: text.trim().into(),
                wanted: crate::error::Wanted::Place,
            });
        }
        // A width that can't be read is an error at it (#5092).
        if let Some(text) = ctx.written_attr_text("width")
            && !text.trim().is_empty()
            && !table_layout::takes("width", &text)
        {
            ctx.error_not_boxing(&crate::error::Error::BadSize {
                attr: "width".into(),
                text: text.trim().into(),
            });
        }
        let mut wiring = ElemWiring::of(ctx.component_type());
        // Not read: not made (ADR 0127).
        let width = if !ctx.reads_prop("width") {
            Wire::absent()
        } else if let Some(live) = ctx.live_own(&mut wiring, "width", TableRead::Size) {
            live
        } else {
            table_layout::written_size(ctx, "width")?
                .unwrap_or_else(|| Wire::from(Source::Leaf(Leaf::GivenText(None))))
        };
        let own = |ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, name: &str, read| {
            let text = ctx.layout_setting_read(name, wiring)?;
            let given: Vec<_> = if text.is_some() {
                vec![LayoutSetting::Text(Source::own(read))]
            } else {
                // A word it doesn't take is the cells' error that read it.
                (table_layout::setting_words(name).zip(ctx.written_attr_text(name)))
                    .and_then(|(values, text)| table_layout::vocabulary(&text, values))
                    .map(LayoutSetting::Word)
                    .into_iter()
                    .collect()
            };
            let read = text.map_or_else(Wire::absent, Wire::from);
            let word = if ctx.reads_prop(name) {
                table_layout::settled(ctx, wiring, name, given, "")
            } else {
                Wire::absent()
            };
            Ok::<_, crate::error::Error>((read, word))
        };
        let at = Props::PORTS;
        let mut read = |name: &str| {
            let text = ctx.layout_setting_read(name, &mut wiring)?;
            Ok::<_, crate::error::Error>(text.map_or_else(Wire::absent, Wire::from))
        };
        let (width_read, col_num_read) = (read("width")?, read("colNum")?);
        let (h_align_read, h_align) = own(ctx, &mut wiring, "hAlign", at.hAlignRead)?;
        let (top_border_read, top_border) = own(ctx, &mut wiring, "topBorder", at.topBorderRead)?;
        let (end_border_read, end_border) = own(ctx, &mut wiring, "endBorder", at.endBorderRead)?;
        wiring.set_planned(Planned {
            width,
            hAlign: h_align,
            topBorder: top_border,
            endBorder: end_border,
            hAlignRead: h_align_read,
            topBorderRead: top_border_read,
            endBorderRead: end_border_read,
            widthRead: width_read,
            colNumRead: col_num_read,
        });
        Ok(wiring)
    }
}

/// The definition of `<latex>`.
mod latex {
    use crate::compile::api::*;
    use crate::components::define::*;
    use crate::program::{OpSpec, SymKind, text_ops::SplitBy};

    component! {
        /// A snippet of LaTeX: its text as written, and the LaTeX of the
        /// values inside it.
        tags: ["latex"],
        flags: [container],
        default_prop: math,
        props {
            // Its LaTeX, read back (`$l.value`, `$l.text`, `$l.latex`):
            // its children's, a text as written and a value's LaTeX, as
            // an `<m>`'s; made only where it or what is made of it is read
            // (ADR 0127, the planner's).
            value: by_planner { text },
            // That LaTeX read as math, and its number, as a `<text
            // isLatex>`'s; how many characters, words and list items it has.
            math: by_planner { derived, expr_of: math },
            number: by_planner { derived },
            numCharacters: computed(OpSpec::Sym(SymKind::TextLength), [value]) { derived },
            numWords: computed(
                OpSpec::Sym(SymKind::SplitCount { by: SplitBy::TextWord }),
                [value]
            ) { derived },
            numListItems: computed(
                OpSpec::Sym(SymKind::SplitCount { by: SplitBy::ListItem }),
                [value]
            ) { derived },
            // Attributes read back as the current core shows them (ADR 0124).
            isLatex: echo("true"),
            positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
            ..anchor
        }
        alternate_names {
            text: value,
            latex: value,
        }
        attributes {
            // Whether its text is LaTeX, as its `math` reads it: as the
            // current core's, unless written false.
            isLatex: Bool(true),
        }
        planner: Plan(plan),
    }

    /// Every prop it has that is its LaTeX or made of it.
    const OF_VALUE: [&str; 8] = [
        "value",
        "text",
        "latex",
        "math",
        "number",
        "numCharacters",
        "numWords",
        "numListItems",
    ];

    /// Its LaTeX, where a reference reads it or what is made of it.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        let value = if OF_VALUE.iter().any(|n| ctx.reads_prop(n)) {
            match ctx.notation_latex(&mut wiring, None)? {
                Some((latex, _)) => latex.into(),
                None => Wire::absent(),
            }
        } else {
            Wire::absent()
        };
        let at = Props::PORTS;
        let read = if Attrs::of(ctx.record()).isLatex {
            SymKind::LatexAsMath
        } else {
            SymKind::TextAsMath
        };
        let as_math = || Source::computed(OpSpec::Sym(read), vec![at.value]);
        let math = match ctx.reads_prop("math") {
            true => as_math().into(),
            false => Wire::absent(),
        };
        let number = match ctx.reads_prop("number") {
            true => {
                let math = wiring.hidden(as_math());
                Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![math])
            }
            false => Wire::absent(),
        };
        wiring.set_planned(Planned {
            value,
            math,
            number,
        });
        Ok(wiring)
    }
}

/// The PreTeXt wrappers.
pub(crate) mod wrapper {
    use crate::components::define::*;

    component! {
        /// A PreTeXt wrapper around a document's content, looked through.
        tags {
            /// `<pretext>`: the root of a PreTeXt document.
            "pretext",
            /// `<article>`: a PreTeXt article.
            "article",
            /// `<book>`: a PreTeXt book.
            "book",
        }
        flags: [container],
        structure: Transparent,
        planner: Props,
    }
}

/// The definition of the axis labels.
pub(crate) mod axis_label {
    use crate::compile::api::*;
    use crate::components::define::*;

    component! {
        /// `<xLabel>` and `<yLabel>`: a graph's axis labels, which the
        /// graph's view draws. `value` is its children's text joined in
        /// the tick, as a `<title>`'s is: what a reference to it shows,
        /// and its graph's `xLabel` or `yLabel` (#3000).
        tags: ["xLabel", "yLabel"],
        // A bare reference reads its value, as a `<title>`'s does.
        flags: [container, copyable, drawn_by_parent],
        renders: Never,
        reads_as: Text,
        default_prop: value,
        props {
            value: by_planner { text },
            // Whether its text holds LaTeX in `\(` and `\)`, as a
            // label's (#2866).
            hasLatex: computed(OpSpec::Sym(crate::program::SymKind::HasLatex), [value]) { derived },
            // Its text as LaTeX, as a label's; made only where read
            // (ADR 0127).
            latex: by_planner { text, derived },
            // Shown or not, a display setting (ADR 0071, #2982).
            hide: display,
            // A label's anchor, read back: its graph draws it at its axis.
            positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
            ..anchor
        }
        combined_props {
            anchor: [anchorX, anchorY],
        }
        // Its text, as the current core's (`$yl.text`).
        alternate_names {
            text: value,
        }
        // A box behind it, which the renderer draws.
        presentation { maskLabel }
        // As a `<label>`'s (the current core's `xLabel` is one): what it
        // names, which an axis label draws nothing more for.
        attributes {
            r#for: Link,
            forObject: Link,
        }
        planner: Plan(plan),
    }

    /// The position of `value`, which its graph's `xLabel` or `yLabel`
    /// reads.
    pub(crate) const VALUE: Port = Props::PORTS.value;

    /// Its value: its children's text joined as a label's (an `<m>` as
    /// `\(…\)`, as the current core's `xLabel`, a `Label`), blank text
    /// when one has no value to join (as a `<title>`'s).
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        // Literal text alone is state, as a `<text>`'s: what an input
        // bound to its graph's `xLabel` writes is kept (#3000).
        let nodes = ctx.content_nodes_of(None);
        let literal = (!nodes.is_empty())
            .then(|| ctx.literal_text(&nodes))
            .flatten();
        let value = match literal {
            Some(text) => Wire::given_text(GivenId::Children(0), ctx.intern(text.trim())),
            None => match ctx.children_shown(&mut wiring)? {
                Some(source) => Wire::from(source),
                None => Wire::from(Source::Leaf(Leaf::GivenText(None))),
            },
        };
        let latex = match ctx.reads_prop("latex") {
            false => Wire::absent(),
            true => match ctx.children_as_text(&mut wiring, true)? {
                Some(source) => Wire::from(source),
                None => Wire::from(Source::Leaf(Leaf::GivenText(None))),
            },
        };
        wiring.set_planned(Planned { value, latex });
        Ok(wiring)
    }
}

/// `<table>`.
pub(crate) const TABLE: ComponentDef = table::DEFINITION;
/// `<sbsGroup>`.
pub(crate) const SBS_GROUP: ComponentDef = sbs_group::DEFINITION;
/// `<column>`, a table's.
pub(crate) const COL: ComponentDef = col::DEFINITION;

/// Whether `component_type` lays out what it holds, its presentation read
/// by [`read_prop`](super::table_layout::read_prop)'s rules.
pub(crate) fn lays_out(component_type: ComponentType) -> bool {
    use ComponentType as C;
    matches!(
        component_type,
        C::SideBySide | C::SbsGroup | C::Tabular | C::Row | C::Col | C::Cell
    )
}

/// Whether `component_type` places its cells by their `rowNum`s and
/// `colNum`s, a spreadsheet.
pub(crate) fn places_its_cells(component_type: ComponentType) -> bool {
    component_type == ComponentType::Spreadsheet
}

/// Whether `attr` says where a `component_type`, a row, a column or a cell,
/// lands in a spreadsheet: its grid is laid out as written (ADR 0134), so a
/// reference in one is refused where it would do nothing. Every other
/// layout attribute follows a reference, held in a private prop
/// (ATTRIBUTES-1.2, #4032, [`read_prop`](super::table_layout::read_prop)),
/// and in a tabular a `<column>`'s `colNum` does too.
pub(crate) fn places_in_a_sheet(component_type: ComponentType, attr: &str) -> bool {
    use ComponentType as C;
    matches!(component_type, C::Row | C::Col | C::Cell)
        && ["rowNum", "colNum"]
            .iter()
            .any(|place| place.eq_ignore_ascii_case(attr))
}
/// `<latex>`.
pub(crate) const LATEX: ComponentDef = latex::DEFINITION;
/// `<xLabel>` and `<yLabel>`.
pub(crate) const AXIS_LABEL: ComponentDef = axis_label::DEFINITION;

/// A side-by-side's or an sbsGroup's sizes written in absolute units
/// (`100px`, or a number with none): the current core reads them as
/// relative, with a warning each for the widths and for the margins, as
/// the renderer here reads them (ADR 0089).
pub(crate) fn absolute_sizes(d: &Dast, el: NodeId, component_type: ComponentType, out: &mut Sink) {
    if !matches!(
        component_type,
        ComponentType::SideBySide | ComponentType::SbsGroup
    ) {
        return;
    }
    // The sizes an attribute writes, each whether it is absolute; none
    // when it holds a reference, which the unread check refuses.
    let absolute = |names: &[&str], at_most: usize| {
        names.iter().any(|name| {
            let Some(a) = d.attr_peek(el, name) else {
                return false;
            };
            let kids = d.attr_children(a);
            if kids.iter().any(|&c| d.kind(c) != NodeKind::Text) {
                return false;
            }
            let text: String = kids.iter().map(|&c| d.str(c)).collect();
            text.split(|c: char| c.is_whitespace() || c == ',')
                .filter(|size| !size.is_empty())
                .take(at_most)
                .any(|size| size_is_absolute(size) == Some(true))
        })
    };
    let tag = component_type.tag();
    if absolute(&["widths", "width"], usize::MAX) {
        out.warning(
            "doenet-w0018",
            Some(el),
            format!("`<{tag}>` is not implemented for absolute measurements. Setting widths to relative."),
        )
        .args(vec![("component", tag.to_string())]);
    }
    if absolute(&["margins"], 2) {
        out.warning(
            "doenet-w0019",
            Some(el),
            format!("`<{tag}>` is not implemented for absolute measurements. Setting margins to relative."),
        )
        .args(vec![("component", tag.to_string())]);
    }
}

/// Whether a size as written (`40%`, `2em`, `100px`, `100`) is absolute:
/// any unit but `%` and `em`, or none. `None` when it is no size.
fn size_is_absolute(size: &str) -> Option<bool> {
    let digits = size
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .unwrap_or(size.len());
    size[..digits].parse::<f64>().ok()?;
    let unit = size[digits..].trim();
    Some(!(unit == "%" || unit == "em"))
}

#[cfg(all(test, feature = "testing"))]
#[path = "layout.spec.rs"]
mod spec;

#[cfg(all(test, feature = "testing"))]
mod tests {
    use crate::testing::test_utils::load;

    /// The text the component named `name` shows.
    fn text(source: &str, name: &str) -> String {
        let doc = load(source).unwrap();
        doc.rendered_text(doc.resolve_path(name).unwrap())
    }

    #[test]
    fn a_group_with_display_with_commas_shows_its_children_separated_by_commas() {
        assert_eq!(
            text(
                r#"<p name="p">s = <group displayWithCommas><number>1</number> <number>2</number><text>three</text></group></p>"#,
                "p"
            ),
            "s = 1, 2, three"
        );
    }

    /// `<asList>` is retired: `<group displayWithCommas>` replaced it
    /// (LISTS-1.1), and the error says so.
    #[test]
    fn as_list_is_retired() {
        let doc = load(r#"<p name="p"><asList><number>1</number></asList></p>"#).unwrap();
        let d = doc
            .diagnostics()
            .iter()
            .find(|d| d.code == "doenet-e0002")
            .expect("an error for <asList>");
        assert!(
            d.message.contains("<group displayWithCommas>"),
            "{}",
            d.message
        );
    }

    /// The layout attributes are presentation (ADR 0089): accepted as
    /// written, for the renderer.
    #[test]
    fn layout_attributes_are_presentation() {
        let doc = load(
            r#"<sbsGroup width="40%" widths="30% 70%" margins="1% 2%" vAlign="middle" vAligns="top bottom">
                 <sideBySide width="40%" widths="30% 60%" margins="5%" vAlign="bottom" vAligns="top"><p>a</p><p>b</p></sideBySide>
               </sbsGroup>
               <tabular width="80%" height="200" hAlign="end" vAlign="top" topBorder="minor" startBorder="major" bottomBorder="medium" endBorder="minor">
                 <column width="25%" hAlign="center" topBorder="major" endBorder="minor"/>
                 <row header hAlign="start" vAlign="bottom" startBorder="minor" bottomBorder="major">
                   <cell hAlign="center" bottomBorder="minor" endBorder="major" colSpan="2">A</cell>
                 </row>
               </tabular>"#,
        )
        .unwrap();
        let found: Vec<_> = doc.diagnostics().iter().map(|d| &d.message).collect();
        assert!(found.is_empty(), "{found:?}");
    }

    /// A size in absolute units is read as relative, with a warning, as
    /// the current core reads it.
    #[test]
    fn absolute_sizes_warn() {
        let doc = load(r#"<sideBySide width="100px" margins="1px"><p>a</p><p>b</p></sideBySide>"#)
            .unwrap();
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, ["doenet-w0018", "doenet-w0019"]);
        let doc =
            load(r#"<sbsGroup widths="40% 2em"><sideBySide><p>a</p></sideBySide></sbsGroup>"#)
                .unwrap();
        assert!(doc.diagnostics().is_empty());
    }

    #[test]
    fn a_table_shows_its_title_and_content() {
        assert_eq!(
            text(
                r#"<table name="t"><title>Data</title><tabular><row><cell>1</cell></row></tabular></table>"#,
                "t"
            ),
            "Data1"
        );
    }
}
