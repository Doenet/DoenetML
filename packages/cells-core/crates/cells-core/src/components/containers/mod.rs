//! Document, graph, p, setup, group, sticky group, section, the text
//! and layout containers, and the text markup: types that hold other components. Document and section also hold credit.

use super::define::*;

/// Containers that are only that, as a list: each entry a type in a module
/// of its own, `name: ["tag", ..];`, a rendered container planned from its
/// table, with its other flags after `with` (`with [passes_divisions]`)
/// and what else its block says between braces (`{ structure:
/// Transparent, presentation { widths } }`, the sections of
/// [`component!`](crate::components::define::component) that come after
/// `flags`, in its order). The entry's doc comment is its definition's.
macro_rules! containers {
    ($(
        $(#[$doc:meta])*
        $module:ident: [$($tag:literal),+ $(,)?]
            $(with [$($flag:ident),+ $(,)?])?
            $({ $($more:tt)* })?;
    )*) => {$(
        pub(crate) mod $module {
            use $crate::components::define::*;

            component! {
                $(#[$doc])*
                tags: [$($tag),+],
                flags: [container $($(, $flag)+)?],
                $($($more)*)?
                planner: Props,
            }
        }
    )*};
}

pub(crate) mod image;
pub(crate) mod layout;
pub(crate) mod table_layout;
pub(crate) mod tabular;
pub(crate) use tabular::row;
pub(crate) mod markup;
pub(crate) mod media;
pub(crate) mod prefigure_formula;
pub(crate) mod reference;
pub mod section;
pub(crate) mod side_by_side;
pub(crate) mod spreadsheet;
pub(crate) mod title;
pub(crate) mod video;

pub(crate) mod blocks;
pub(crate) mod cascade;
pub(crate) mod cell;
pub mod graph;
pub(crate) mod label;
pub(crate) mod style;
// structure-pages group
pub(crate) mod module;
pub(crate) mod paginator;

pub use section::SECTION_TAGS;
pub(crate) use section::{CountersStart, counters_start};

/// The children that describe what holds them, one written in a group there
/// included (PLACEMENT-1.1).
pub(crate) const DESCRIBED_THROUGH: &[super::ComponentType] = &[
    super::ComponentType::Title,
    super::ComponentType::Caption,
    super::ComponentType::ShortDescription,
];

#[cfg(all(test, feature = "testing"))]
#[path = "document.spec.rs"]
mod document_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "short_description.spec.rs"]
mod short_description_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "inline_math.spec.rs"]
mod inline_math_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "display_math.spec.rs"]
mod display_math_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "math_row.spec.rs"]
mod math_row_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "numbered_equation.spec.rs"]
mod numbered_equation_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "numbered_display_math.spec.rs"]
mod numbered_display_math_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "stack.spec.rs"]
mod stack_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "row.spec.rs"]
mod row_spec;

/// `<document>`: the root, and the credit of everything scored in it.
pub mod document {
    use super::*;
    use crate::compile::api::*;
    use crate::document::ActionView;
    use crate::error::Result;
    use crate::tick::Request;

    component! {
        /// The root. `creditAchieved` and `percentCreditAchieved` are
        /// aggregates over the scored items. With `sectionWideCheckWork`
        /// it submits every answer at once (ADR 0097). The sections of one
        /// in another are numbered among those around it (section.number).
        tags: ["document"],
        flags: [style_scope, passes_both, passes_disabled],
        roles: [Root],
        props {
            creditAchieved: aggregate(Credit, ScoredItems) { score },
            percentCreditAchieved: aggregate(PercentCredit, ScoredItems),
            // The digits its credit shows where it is referenced (ADR
            // 0124, `credit_digits`).
            displayDigitsForCreditAchieved: echo("3"),
            sectionWideCheckWork: by_planner { boolean },
            numSubmissions: by_planner { written_by_action, read_by_action, rendered },
            maxNumAttempts: by_planner,
            numAttemptsLeft: by_planner { read_by_action, rendered },
            suppressAnswerSubmitButtons: by_planner { rendered, boolean },
            createSubmitAllButton: by_planner { rendered, boolean },
            justSubmitted: aggregate(JustSubmitted, ScoredItems) { rendered, boolean },
            creditAchievedForCheckWork: by_planner { rendered },
            // Whether the answers in it show correctness and color their
            // inputs (answer.show-correctness, answer.color-correctness):
            // its own, else true (INHERITANCE-1.5).
            showCorrectness: by_planner { boolean },
            drawsCorrectness: by_planner { private, rendered, boolean },
            colorCorrectness: by_planner { boolean },
            colorCorrectnessWritten: by_planner { private, boolean },
            // What its check-work button says (answer.submit-label).
            submitLabel: by_planner { text, derived },
            // The language of its content, a BCP-47 tag (CORE-REQUESTS
            // 55): its `lang`, else the host's, as the bridge resolves it
            // and sends it (`locale` among the words), else `en`.
            locale: by_planner { text, derived },
            // Its `<title>` child's text, else blank, as the current core's.
            title: by_planner { text, derived },
        }
        presentation {
            colorAnswersSeparately,
            submitLabel,
            submitLabelNoCorrectness,
        }
        attributes {
            showCorrectness: OptFlag,
            colorCorrectness: OptFlag,
            sectionWideCheckWork: OptFlag,
            maxNumAttempts: Value,
            // Read by the answers in it (`nearest_attr`, #3221).
            disableAfterCorrect: LiteralFlag,
            lang: Text,
            // A document type identifier, which the current core keeps
            // and nothing reads: accepted, with no effect.
            r#type: Text,
            // An XML namespace declaration, accepted as the current core
            // accepts it, with no effect.
            xmlns: Text,
            // The digits its credit shows where a reference reads it.
            displayDigitsForCreditAchieved: Written,
        }
        actions { submitAllAnswers: submit_all }
        planner: Plan(plan),
    }

    /// `submitAllAnswers`: each answer not just submitted submits, and the
    /// submission counts (ADR 0097).
    fn submit_all(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
        super::check_work::submit_all(view, Props::AT.numAttemptsLeft, Props::AT.numSubmissions)
    }

    /// Its section-wide check work; it holds no other wiring.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let attrs = Attrs::of(ctx.record());
        let at = Props::PORTS;
        let mut wiring = ElemWiring::of(ctx.component_type());
        let check = super::check_work::plan(
            ctx,
            &mut wiring,
            super::check_work::Ports {
                section_wide: at.sectionWideCheckWork,
                num_submissions: at.numSubmissions,
                max_num_attempts: at.maxNumAttempts,
                suppress: at.suppressAnswerSubmitButtons,
                show_correctness: at.showCorrectness,
            },
            attrs.sectionWideCheckWork,
            attrs.maxNumAttempts,
        );
        let correctness = ctx.correctness(
            (attrs.showCorrectness, attrs.colorCorrectness),
            (at.showCorrectness, at.colorCorrectnessWritten),
        );
        // Not read: not made (ADR 0127).
        let locale = if ctx.reads_prop("locale") {
            let locale = ctx.language();
            Wire::given_text(GivenId::Attr(attr::lang, 0), ctx.intern(&locale))
        } else {
            Wire::absent()
        };
        // Its first `<title>` child's text, as the current core reads it:
        // with more than one, the one this core keeps may not be that.
        let title = if !ctx.reads_prop("title") {
            Wire::absent()
        } else if ctx.supersedes(crate::components::ComponentType::Title) {
            return Err(crate::error::Error::Unsupported(
                "the `title` of a document with more than one <title>".into(),
            ));
        } else {
            super::title::of_child(ctx, "").into()
        };
        let submit_label =
            crate::components::containers::section::submit_label_if_read(ctx, &mut wiring);
        wiring.set_planned(Planned {
            locale,
            title,
            showCorrectness: correctness.show.into(),
            colorCorrectness: correctness.color.into(),
            colorCorrectnessWritten: correctness.color_written.into(),
            submitLabel: submit_label,
            sectionWideCheckWork: check.section_wide,
            numSubmissions: check.num_submissions,
            maxNumAttempts: check.max_num_attempts,
            numAttemptsLeft: check.num_attempts_left,
            suppressAnswerSubmitButtons: check.suppress,
            createSubmitAllButton: check.create_button,
            creditAchievedForCheckWork: check.credit_for_check_work,
            drawsCorrectness: check.draws_correctness,
        });
        Ok(wiring)
    }

    /// The position of `creditAchieved`: the weighted credit of the document's scored items.
    pub const CREDIT: usize = Props::AT.creditAchieved;
}

pub(crate) mod short_description {
    use crate::compile::api::*;
    use crate::components::define::*;
    use crate::error::Result;

    component! {
        /// `<shortDescription>`: the accessible description of its parent
        /// (a graph, an input), not rendered in place; its text a value a
        /// reference reads, as a label's is (ADR 0075):
        /// `$g.shortDescription` is that text.
        tags: ["shortDescription"],
        flags: [container, copyable, read_by_view],
        renders: Never,
        reads_as: Text,
        structure: Transparent,
        default_prop: value,
        props {
            // What its parent's accessible name is, which the view reads.
            value: by_planner { text, rendered },
        }
        alternate_names {
            text: value,
        }
        planner: Plan(plan),
    }

    /// Its value: one literal text a given value, as a label's; else its
    /// children as text, as the current core writes them (CORE-REQUESTS row
    /// 181): an `<m>`, a referenced math and a referenced function as their
    /// text (`x²`), a blank as one; else as they show.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        if let Some(id) = ctx.sole_literal_text() {
            let value = Wire::given_text(GivenId::Children(0), id);
            wiring.set_planned(Planned { value });
            return Ok(wiring);
        }
        let value = match ctx.children_as_text(&mut wiring, false)? {
            Some(source) => Some(source),
            None => ctx.children_shown(&mut wiring)?,
        };
        let value = value.map_or_else(Wire::absent, Wire::from);
        wiring.set_planned(Planned { value });
        Ok(wiring)
    }
}

pub(crate) mod error {
    use super::*;

    component! {
        /// `_error`: what an element that could not be built stands as in the
        /// document: no props; its DAST node names its diagnostic. Made by
        /// the build, never by a tag.
        tags: ["_error"],
        flags: [internal, owned, bare],
        roles: [Refused],
    }
}

/// `<hint>`: a container the reader opens; `open` is its own state (0 or
/// 1), and `title` its title.
pub(crate) mod hint {
    use super::*;
    use crate::compile::api::*;

    component! {
        /// `<hint>`: a container the reader opens; `open` is its own state
        /// (0 or 1).
        tags: ["hint"],
        flags: [container, navigation],
        props {
            // Its own state, from `open` as written, else closed.
            open: by_planner { interactive, rendered },
            // Its title as its heading shows it: its `<title>`'s text,
            // else the host's word for a hint ("Hint"), as the current
            // core's (#4116); drawn in its heading where it has no
            // `<title>`, in the document's language (#5573).
            title: by_planner { text, rendered },
            // Shown or not, a display setting (ADR 0071, #2982).
            hide: display,
        }
        // The current core's names for opening and closing it, which a
        // `<callAction>` may name (#4367).
        attributes { open: Value }
        actions { revealHint: super::reveal_hint, closeHint: super::close_hint }
        planner: Plan(plan),
    }

    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        let title = heading_title(ctx, "hint-title", "Hint");
        let attrs = Attrs::of(ctx.record());
        let open =
            Wire::attr(attr::open, attrs.open).unwrap_or_else(|| Wire::given_by(attr::open, 0.0));
        wiring.set_planned(Planned { open, title });
        Ok(wiring)
    }
}

/// The title a hint or a solution is headed by, where it is read: its
/// `<title>`'s text, else the host's word `id`, `english` by default.
pub(crate) fn heading_title(
    ctx: &mut crate::compile::api::PlanCtx<'_, '_>,
    id: &str,
    english: &str,
) -> crate::compile::api::Wire {
    use crate::compile::api::*;
    use crate::components::ComponentType;
    if !ctx.reads_prop("title") {
        return Wire::absent();
    }
    let words = match ctx.kept_child_text(ComponentType::Title) {
        Some(Some(child)) => child,
        Some(None) => {
            return match ctx.kept_child(ComponentType::Title) {
                Some(title) => Wire::from(title.port(title::VALUE)),
                None => Wire::absent(),
            };
        }
        None => ctx.host_word(id).unwrap_or_else(|| english.into()),
    };
    Source::Leaf(Leaf::GivenText(Some(ctx.intern(&words)))).into()
}

/// `revealHint`: opens a `<hint>`.
fn reveal_hint(view: &crate::ActionView<'_>, _args: &[f64]) -> Vec<crate::Request> {
    vec![view.request(hint::Props::AT.open, 1.0)]
}

/// `closeHint`: closes a `<hint>`.
fn close_hint(view: &crate::ActionView<'_>, _args: &[f64]) -> Vec<crate::Request> {
    vec![view.request(hint::Props::AT.open, 0.0)]
}

containers! {
    /// `<option>` outside a `<select>`: an unrendered container, what an
    /// `<option copy>` in a select copies (COPIES-1.1, #3900), by the index
    /// of one a collect gathers too (#5403), with what it says of its picks.
    loose_option: ["option"] with [gathered_whole] {
        renders: Never,
        scored: Skip,
        presentation { selectWeight, selectForVariants }
    };

    /// `<setup>`: an unrendered container.
    setup: ["setup"] with [style_holder] {
        renders: Never,
        scored: Skip,
    };

    /// What an option or a case holds, where the normalizer writes the whole
    /// as one value beside it (`dast/mixed_cases.rs`), for a collect, which
    /// gathers these in place of that value.
    parts: ["_parts"] {
        renders: Never,
        scored: Skip,
    };
}

/// `<group>`. The `<asList>` it replaced is retired (LISTS-1.1): see
/// [`RETIRED`](group::RETIRED).
pub(crate) mod group {
    use crate::components::define::*;

    component! {
        /// A rendered container with no props of its own, looked through.
        tags {
            /// `<group>`: what a repeat is over the items of (its role). The
            /// prototype renders `<label>` (`label.rs`) the same way.
            "group",
        }
        flags: [container, gathered_whole],
        roles: [Group],
        structure: Transparent,
        props {
            // Shown or not, a display setting (ADR 0071, #2982).
            hide: display,
        }
        presentation { asList }
        planner: Props,
    }

    /// The tag `<group displayWithCommas>` replaced (LISTS-1.1), with what an
    /// author writes instead.
    pub(crate) const RETIRED: (&str, &str) = ("asList", "<group displayWithCommas>");
}

// The specs of the inline modules here sit beside this file.
#[cfg(all(test, feature = "testing"))]
#[path = "group.spec.rs"]
mod group_spec;
#[cfg(all(test, feature = "testing"))]
#[path = "loose_option.spec.rs"]
mod loose_option_spec;
#[cfg(all(test, feature = "testing"))]
#[path = "parts.spec.rs"]
mod parts_spec;
#[cfg(all(test, feature = "testing"))]
#[path = "setup.spec.rs"]
mod setup_spec;
#[cfg(all(test, feature = "testing"))]
#[path = "sticky_group.spec.rs"]
mod sticky_group_spec;

/// `<stickyGroup>`: members that snap to one another when dragged.
pub mod sticky_group {
    use super::*;
    use crate::compile::api::*;
    use crate::components::ComponentType;

    component! {
        /// `<stickyGroup>`: a container whose members snap to one another when
        /// dragged. `threshold` NaN is a blank one, which attracts nothing.
        tags: ["stickyGroup"],
        flags: [container],
        encloses: Sticky(threshold, relativeToGraphScales, angleThreshold),
        props {
            // The default while it isn't written (#5606); a negative one is
            // read as not written (INTERACTION-2.5, #5605).
            threshold: by_planner,
            relativeToGraphScales: by_planner { boolean },
            // How near an edge's direction, in radians, a rigid member that
            // turns snaps onto it.
            angleThreshold: by_planner,
            // Its label as text (INHERITANCE-1.9), as a legend's.
            label: display { text, derived },
            // Attributes read back as the current core shows them (ADR 0124).
            labelIsName: echo("false"),
            applyStyleToLabel: echo("false"),
            maskLabel: echo("false"),
        }
        // A box behind its members' labels, which the renderer draws.
        presentation { maskLabel, applyStyleToLabel }
        attributes {
            threshold: Scalar,
            relativeToGraphScales: Value,
            angleThreshold: Scalar,
        }
        planner: Plan(plan),
    }

    /// How near the members snap, as written, else the default; a
    /// negative one read as not written, and one asked for refused
    /// (INTERACTION-2.5, #5605).
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        use crate::components::geometry::threshold_checks;
        let a = Attrs::of(ctx.record());
        threshold_checks(ctx, None, "threshold", a.threshold.as_ref(), true);
        threshold_checks(ctx, None, "angleThreshold", a.angleThreshold.as_ref(), true);
        // Not written, the threshold is half a unit, or a fiftieth of the
        // graph's scale.
        let relative = ctx
            .attr_fixed_text("relativeToGraphScales")
            .is_some_and(|t| t.trim().eq_ignore_ascii_case("true") || t.trim().is_empty());
        let in_graph = ctx
            .enclosing_graph_prop(super::graph::Props::PORTS.curveXmin)
            .is_some();
        let default = if relative && in_graph { 0.02 } else { 0.5 };
        let angle_default = 0.03 * std::f64::consts::PI;
        let mut wiring = ElemWiring::of(ComponentType::StickyGroup);
        let held =
            |wiring: &mut ElemWiring, source: Option<Source>, id: Attr, unwritten: f64, k: f64| {
                match Wire::attr(id, source) {
                    Some(w) => {
                        let p = wiring.hidden_wire(w);
                        Wire::from(Source::computed_k(OpSpec::NonNegTo, p, k))
                    }
                    None => Wire::given_by(id, unwritten),
                }
            };
        // By a `relativeToGraphScales` a value gives, by that value.
        let follows = a.threshold.is_none()
            && in_graph
            && a.relativeToGraphScales.is_some()
            && ctx.attr_fixed_text("relativeToGraphScales").is_none();
        let threshold = if follows {
            let at = Props::PORTS.relativeToGraphScales;
            let place = wiring.hidden(Source::computed_k(OpSpec::Add, at, 1.0));
            let [apart, scaled] = [0.5, 0.02].map(|v| wiring.hidden(Source::constant(v)));
            Source::vector(
                crate::program::VecOp::Choose { n: 2 },
                vec![place, apart, scaled],
            )
            .into()
        } else {
            held(&mut wiring, a.threshold, attr::threshold, default, default)
        };
        let angle = held(
            &mut wiring,
            a.angleThreshold,
            attr::angleThreshold,
            angle_default,
            angle_default,
        );
        let relative_wire = Wire::attr(attr::relativeToGraphScales, a.relativeToGraphScales)
            .unwrap_or_else(|| Wire::given_by(attr::relativeToGraphScales, 0.0));
        wiring.set_planned(Planned {
            threshold,
            relativeToGraphScales: relative_wire,
            angleThreshold: angle,
        });
        Ok(wiring)
    }
}

// Text and layout containers: rendered, with no props of their own. What
// they look like (a list's bullets, a side-by-side's widths, a
// spreadsheet's height) is presentation, read by the renderer from the
// element's attributes (`Document::attr_text`), not state.

/// `<m>`: inline math notation.
pub(crate) mod inline_math {
    use crate::compile::api::*;
    use crate::components::define::*;

    component! {
        /// `<m>`: inline math notation. Its text is LaTeX; a `$ref` inside
        /// shows the referent's value. Its `latex` is the LaTeX it draws,
        /// and its `text` that LaTeX's text (#4266).
        tags: ["m"],
        flags: [container, gathered_whole],
        encloses: Notation,
        // Read where a value is, it is its math (#4267).
        default_prop: math,
        props {
            latex: by_planner { text, derived },
            text: by_planner { text, derived },
            // Its LaTeX read as math: what a `<math>` reads of it (as
            // `<math><m>x^2</m></math>`, #3163).
            math: by_planner,
            // Planned as a display setting is (ADR 0071).
            hide: display,
            ..anchor
        }
        planner: Plan(plan),
    }

    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        super::notation::given_latex(ctx, &mut wiring);
        let (latex, text) = super::notation::latex_and_text(ctx, &mut wiring, None)?;
        let math = super::notation::math_of_latex(ctx, &mut wiring)?;
        wiring.set_planned(Planned { latex, text, math });
        Ok(wiring)
    }
}

/// `<md>` and `<me>`: displayed math notation.
pub(crate) mod display_math {
    use crate::compile::api::*;
    use crate::components::define::*;

    component! {
        /// `<md>` and `<me>`: displayed math notation, one line per
        /// `<mrow>`. Its `latex` is the LaTeX it draws, and its `text` that
        /// LaTeX's text, a row's number after it (#4266).
        tags: ["md", "me"],
        flags: [container, gathered_whole, tags_rows],
        encloses: Notation,
        // Read where a value is, it is its text (#4267); written where
        // math is read (an answer's content), its math (#3666).
        default_prop: text,
        props {
            latex: by_planner { text, derived },
            text: by_planner { text, derived },
            // Its LaTeX read as math, as the current core's `<me>` has
            // it: what a math reads of it (#3666).
            math: by_planner,
            // Planned as a display setting is (ADR 0071).
            hide: display,
            ..anchor
        }
        planner: Plan(plan),
    }

    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        let (latex, text) = super::notation::latex_and_text(ctx, &mut wiring, Some(false))?;
        let math = super::notation::math_of_latex(ctx, &mut wiring)?;
        wiring.set_planned(Planned { latex, text, math });
        Ok(wiring)
    }
}

pub(crate) mod aside;
pub(crate) mod check_work;
pub(crate) mod equation;
pub(crate) mod notation;
pub(crate) use equation::{math_row, numbered_display_math, numbered_equation};

containers! {
    /// `<stack>`: its children one above the other. It forwards a list
    /// item's lead to its first child that renders, as a `<div>` does
    /// (the current core's pass-through, CORE-REQUESTS row 251).
    stack: ["stack"] {
        list_item: Wrapper,
    };

    /// `<legend>` of a graph: one `<label>` per curve, in the order the
    /// graph's curves appear.
    legend: ["legend"] {
        renders: InGraph,
        // Its label as the current core's graphical components find
        // one (INHERITANCE-1.9, `plan_label`): its last `<label>`, else
        // its name with `labelIsName`, else empty; planned only where
        // read (ADR 0127), as its labels are its entries.
        props {
            label: display { text, derived },
            // The corner it is drawn in, lower-cased as the current core's
            // legend reads it.
            position: choice(&["upperright", "upperleft", "lowerright", "lowerleft"]) { rendered },
        }
        // A box behind it, and a rectangle swatch for a closed shape, as
        // the current core's `Legend.js` (CORE-REQUESTS row 21): the
        // renderer reads the first, the view the second. A reference reads
        // each as its echo (`derived.rs`), as the view does where one is
        // written as a reference.
        presentation { boxed, displayClosedSwatches, maskLabel, applyStyleToLabel }
        // A `<label>` per curve: of what describes it, only its title and
        // short description are read once (REFERENCES-1.7).
        read_once { Title, ShortDescription, Caption }
    };
}

/// The hint's and the legend's specs: each is an inline module above, so
/// its spec file sits beside this one.
#[cfg(all(test, feature = "testing"))]
#[path = "hint.spec.rs"]
mod hint_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "legend.spec.rs"]
mod legend_spec;

// markup-text group

/// `<annotation>`: a node of a graph's annotations (ADR 0119).
pub(crate) mod annotation;

containers! {
    /// `<description>`: a longer description of what holds it (a graph,
    /// an input, an image), shown to every reader on demand, as the
    /// current core's renders it in a disclosure. An input or an answer
    /// takes it as presentation, as its `<label>`, never as its content.
    description: ["description"] {
        list_item: Wrapper,
    };

    /// `<annotations>`: a graph's annotations for screen readers, each an
    /// `<annotation>`; nothing is drawn (ADR 0119).
    annotations: ["annotations"] {
        // Placed in a graph, not drawn: its annotations are read by the
        // graph's `annotations` (CORE-REQUESTS row 188).
        renders: InGraph,
    };

    /// `<cellBlock>` of a spreadsheet: its cells, rows and blocks, placed
    /// from its `rowNum` and `colNum`, presentation as written; looked
    /// through, so its rows are the spreadsheet's.
    cell_block: ["cellBlock"] {
        structure: Transparent,
        props {
            // Where it lands, read back as written (ADR 0124).
            rowNum: echo(""),
            colNum: echo(""),
        }
        presentation { rowNum, colNum }
    };
}

#[cfg(all(test, feature = "testing"))]
#[path = "description.spec.rs"]
mod description_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "annotations.spec.rs"]
mod annotations_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "cell_block.spec.rs"]
mod cell_block_spec;
