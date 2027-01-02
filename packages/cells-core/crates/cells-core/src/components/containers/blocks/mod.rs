//! Document-structure blocks beside the numbered divisions: a proof, a
//! solution, the introduction, conclusion and statement of a division, a
//! figure and its caption, a footnote, and the wrapper the parser puts a
//! solution's content in.
//!
//! Each is a container with few or no props of its own: how it looks is the
//! renderer's. What the core cares about is whether the sections inside it
//! are numbered among the sections around it: through an introduction, a
//! conclusion or a statement they are (each passes the divisions' sequence
//! through, as a `<div>` does; ADR 0054); a proof, a solution or a figure numbers its own
//! sections from 1 and takes no number among its siblings.
//!
//! A figure's number ("Figure 2", shared with the tables) and a footnote's
//! (its marker 3) run through the whole document, apart from the sections:
//! each declares the counter it advances
//! ([`Counted`](crate::components::Counted)), and the document counts
//! when it is asked (ADR 0044).

#[cfg(all(test, feature = "testing"))]
#[path = "proof.spec.rs"]
mod proof_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "solution.spec.rs"]
mod solution_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "introduction.spec.rs"]
mod introduction_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "conclusion.spec.rs"]
mod conclusion_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "statement.spec.rs"]
mod statement_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "figure.spec.rs"]
mod figure_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "caption.spec.rs"]
mod caption_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "footnote.spec.rs"]
mod footnote_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "page.spec.rs"]
mod page_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "postpone_render_container.spec.rs"]
mod postpone_render_container_spec;

containers! {
    /// `_postponeRenderContainer`: what the parser wraps a solution's
    /// content in (a proof's or an aside's with `postponeRendering`), so
    /// the current core makes it only once opened. Here it is built
    /// with the rest and looked through; drawing it only when open is
    /// the renderer's.
    postpone_render_container: ["_postponeRenderContainer"] {
        structure: Transparent,
    };
}

/// `<caption>`: the caption of the figure it sits in.
pub(crate) mod caption {
    use crate::compile::api::*;
    use crate::components::define::*;

    component! {
        /// `<caption>`: the caption of the figure it sits in; `text` its
        /// content's text.
        tags: ["caption"],
        flags: [container],
        list_item: Naming,
        props {
            text: by_planner { text, derived },
        }
        planner: Plan(plan),
    }

    /// Its text, its content's joined, where the document reads it (ADR 0127).
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        let text = if ctx.reads_prop("text") {
            ctx.children_joined(&mut wiring)?
                .unwrap_or(Source::Leaf(Leaf::GivenText(None)))
                .into()
        } else {
            Wire::absent()
        };
        wiring.set_planned(Planned { text });
        Ok(wiring)
    }
}

/// `<footnote>`: a marker in the text.
pub(crate) mod footnote {
    use crate::compile::api::*;
    use crate::components::define::*;

    component! {
        /// `<footnote>`: a marker in the text, its number among the
        /// document's footnotes (ADR 0044), whose content is shown on
        /// demand; `text` its content's text.
        tags: ["footnote"],
        flags: [container],
        counted: Footnotes,
        props {
            text: by_planner { text, derived },
            // Its place among the document's footnotes, and that as the
            // marker it shows, as text (`$f.footnoteTag`).
            footnoteNumber: aggregate(Count, Footnotes) { private },
            footnoteTag: by_planner { text },
        }
        planner: Plan(plan),
    }

    /// Its text, its content's joined, where the document reads it (ADR 0127),
    /// and its marker.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        let tag = Source::computed(
            OpSpec::Sym(crate::program::SymKind::JoinWith {
                n: 1,
                kinds: 0,
                sep: crate::program::texts::Sep::Dot,
            }),
            vec![Props::PORTS.footnoteNumber],
        );
        let text = if ctx.reads_prop("text") {
            ctx.children_joined(&mut wiring)?
                .unwrap_or(Source::Leaf(Leaf::GivenText(None)))
                .into()
        } else {
            Wire::absent()
        };
        wiring.set_planned(Planned {
            text,
            footnoteTag: tag.into(),
        });
        Ok(wiring)
    }
}

/// `<solution>` and `<givenAnswer>`: a block the reader reveals.
pub(crate) mod solution {
    use crate::compile::api::*;
    use crate::components::define::*;

    component! {
        /// A block the reader reveals; `open` is its own state (0 or 1). The
        /// sections inside it are numbered among themselves. An answer in it
        /// is no part of the score around it (#5236).
        tags: ["solution"],
        flags: [container, navigation, solution],
        scored: Skip,
        props {
            open: by_planner { interactive, rendered },
            // What it is headed by: its `<title>`'s text, else the host's
            // word for a solution (solution.title).
            title: by_planner { text, rendered },
        }
        attributes { open: Value }
        planner: Plan(plan),
    }

    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        let title = super::super::heading_title(ctx, "section-name.solution", "Solution");
        let attrs = Attrs::of(ctx.record());
        let open =
            Wire::attr(attr::open, attrs.open).unwrap_or_else(|| Wire::given_by(attr::open, 0.0));
        wiring.set_planned(Planned { open, title });
        Ok(wiring)
    }
}

/// `<givenAnswer>`: a `<solution>` the reader reveals under the name
/// "Answer" (the current core's `GivenAnswer` extends `Solution`).
pub(crate) mod given_answer {
    use crate::compile::api::*;
    use crate::components::define::*;

    component! {
        /// A `<solution>` named "Answer"; `open` is its own state (0 or 1).
        tags: ["givenAnswer"],
        flags: [container, navigation, solution],
        props {
            open: by_planner { interactive, rendered },
            // What it is headed by: its `<title>`'s text, else the host's
            // word for an answer (givenAnswer.title).
            title: by_planner { text, rendered },
        }
        attributes { open: Value }
        planner: Plan(plan),
    }

    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        let title = super::super::heading_title(ctx, "section-name.given-answer", "Answer");
        let attrs = Attrs::of(ctx.record());
        let open =
            Wire::attr(attr::open, attrs.open).unwrap_or_else(|| Wire::given_by(attr::open, 0.0));
        wiring.set_planned(Planned { open, title });
        Ok(wiring)
    }
}

#[cfg(all(test, feature = "testing"))]
#[path = "given_answer.spec.rs"]
mod given_answer_spec;

/// `<figure>`: its definition and its planner.
pub(crate) mod figure {
    use crate::compile::api::*;
    use crate::components::ComponentType;
    use crate::components::define::*;
    use crate::error::Result;

    component! {
        /// `<figure>`: its content, then its `<caption>` under its name,
        /// "Figure 2", its number shared with the tables (ADR 0044) unless
        /// `number="false"`. Its number and its name are its
        /// `figureEnumeration` and `figureName` (#3001).
        tags: ["figure"],
        flags: [container],
        list_item: Wrapper,
        counted: Figures(numbered),
        props {
            // Whether it is numbered, its `number`: an attribute, no
            // property, as on the current core.
            numbered: by_planner { rendered, private },
            // Its place among the numbered figures and tables, NaN when
            // not numbered.
            figureNumber: aggregate(Count, Figures) { private },
            // That number while it is numbered, NaN while not.
            figureShown: by_planner { private },
            figureEnumeration: by_planner { text },
            figureName: by_planner { text },
            // Its `<caption>`'s text; missing with none (ADR 0127: made
            // only where read).
            caption: by_planner { text, derived },
        }
        presentation { suppressFigureNameInCaption }
        attributes {
            number: Flag(true),
        }
        planner: Plan(plan),
    }

    /// Its name: "Figure", then its number when it has one.
    pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        use crate::components::containers::layout::{
            counted_name, enumeration, number_flag, shown_number,
        };
        let mut wiring = ElemWiring::of(ComponentType::Figure);
        let attrs = Attrs::of(ctx.record());
        let numbered = number_flag(attrs.number);
        let at = Props::PORTS;
        let shown = shown_number(&mut wiring, &numbered, at.figureNumber, at.numbered);
        let word = ctx
            .host_word("figure-name")
            .unwrap_or_else(|| "Figure".into());
        let name = counted_name(ctx, &mut wiring, &word, at.figureShown);
        let enumeration = enumeration(&mut wiring, &numbered, at.figureNumber, at.numbered);
        let caption = if !ctx.reads_prop("caption") {
            Wire::absent()
        } else {
            match ctx.kept_child_text(ComponentType::Caption) {
                Some(Some(text)) => {
                    let id = ctx.intern(&text);
                    Source::Leaf(Leaf::GivenText(Some(id))).into()
                }
                _ => match ctx.kept_child(ComponentType::Caption) {
                    Some(child) => child.port(super::caption::Props::PORTS.text).into(),
                    None => Source::Leaf(Leaf::GivenText(None)).into(),
                },
            }
        };
        wiring.set_planned(Planned {
            caption,
            numbered: numbered.into(),
            figureShown: shown.into(),
            figureEnumeration: enumeration.into(),
            figureName: name.into(),
        });
        Ok(wiring)
    }
}

/// `<proof>`: its definition and its planner.
pub(crate) mod proof {
    use crate::compile::api::*;
    use crate::components::ComponentType;
    use crate::components::define::*;
    use crate::error::Result;

    component! {
        /// `<proof>`: a division with a heading, collapsed until opened
        /// (`startOpen`), that takes no number but as an item of a list (a
        /// `<problems>`): the sections inside it are numbered among
        /// themselves. It takes a place among its parent's list items, as
        /// every sectioning component does (ADR 0054).
        tags: ["proof"],
        flags: [container, unnumbered_division, style_scope, collapsible],
        scored: Aggregates(weight, aggregateScores),
        props {
            // Collapsible and closed unless it says otherwise (ADR 0084).
            collapsible: by_planner { rendered },
            openState: by_planner { interactive, rendered },
            notCollapsible: computed(OpSpec::Not, [collapsible]),
            open: computed(OpSpec::Max, [notCollapsible, openState]),
            // Its place among the items of the list it is in (section.as-list,
            // #5683); anywhere else it takes no number, and both of its
            // numbers are the missing value (PROPERTIES-1.4).
            number: aggregate(Count, SectionsThrough) { private, rendered },
            ownNumber: computed(OpSpec::Copy, [number]),
            sectionNumber: by_planner { text },
            // Attributes read back as the current core shows them (ADR 0124).
            displayDigitsForCreditAchieved: echo("3"),
            includeAutoName: echo("false"),
            noAutoTitle: echo("false"),
            includeAutoNameIfNoTitle: echo("true"),
            asList: echo("false"),
            // As written, else its cascade's `boxAll` (the planner's).
            boxed: echo("false"),
            // Its last `<title>` child's text, else "Proof" unless its
            // flags leave its name out, as the current core's.
            title: by_planner { text, derived },
            // Its scoring and check work, as a `<div>`'s (`check_work.rs`):
            // it aggregates scores only when told to (ADR 0097).
            creditAchieved: aggregate(Credit, ScoredItems) { score },
            percentCreditAchieved: aggregate(PercentCredit, ScoredItems),
            creditAchievedForProgress: aggregate(ProgressCredit, ScoredItems) { rendered },
            weight: aggregate(CarriedWeight, ScoredItems),
            weightWritten: by_planner { private },
            aggregateScores: by_planner { boolean, rendered },
            sectionWideCheckWork: by_planner { boolean },
            numSubmissions: by_planner { written_by_action, read_by_action, rendered },
            maxNumAttempts: by_planner,
            numAttemptsLeft: by_planner { read_by_action, rendered },
            suppressAnswerSubmitButtons: by_planner { rendered, boolean },
            createSubmitAllButton: by_planner { rendered, boolean },
            justSubmitted: aggregate(JustSubmitted, ScoredItems) { rendered, boolean },
            creditAchievedForCheckWork: by_planner { rendered },
            showCorrectness: by_planner { boolean },
            drawsCorrectness: by_planner { private, rendered, boolean },
            colorCorrectness: by_planner { boolean },
            colorCorrectnessWritten: by_planner { private, boolean },
            // What its check-work button says (answer.submit-label).
            submitLabel: by_planner { text, derived },
            // Whether its heading bar shows its credit rather than its
            // progress: its own, else the nearest section's around it.
            completedColorRequiresCredit: by_planner { boolean, derived },
        }
        presentation {
            // Its heading's depth (proof.depth).
            level,
            boxed,
            postponeRendering,
            // Whether its heading bar shows its credit rather than its
            // progress.
            completedColorRequiresCredit,
            completedColor,
            inProgressColor,
            notStartedColor,
            completedColorDarkMode,
            inProgressColorDarkMode,
            notStartedColorDarkMode,
            colorAnswersSeparately,
            submitLabel,
            submitLabelNoCorrectness,
        }
        attributes {
            // The digits its credit shows where a reference reads it.
            displayDigitsForCreditAchieved: Written,
            collapsible: Flag(true),
            startOpen: Flag(false),
            // Which words its untitled heading shows (ADR 0058), and the
            // name it goes by: the view composes the heading from them.
            includeAutoName: LiteralFlag,
            includeAutoNameIfNoTitle: LiteralFlag,
            noAutoTitle: LiteralFlag,
            renameTo: Text,
            // Off unless written: the sections inside it are no list's
            // items (a literal on is refused, the planner's).
            asList: LiteralFlag,
            weight: Value,
            aggregateScores: OptFlag,
            sectionWideCheckWork: OptFlag,
            maxNumAttempts: Value,
            // Read by the answers in it (`nearest_attr`, #3221).
            disableAfterCorrect: LiteralFlag,
            showCorrectness: OptFlag,
            colorCorrectness: OptFlag,
        }
        actions { submitAllAnswers: submit_all }
        planner: Plan(plan),
    }

    fn submit_all(
        view: &crate::document::ActionView<'_>,
        _args: &[f64],
    ) -> Vec<crate::tick::Request> {
        crate::components::containers::check_work::submit_all(
            view,
            Props::AT.numAttemptsLeft,
            Props::AT.numSubmissions,
        )
    }

    /// Its title, where the document reads it (ADR 0127).
    fn title(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, attrs: &Attrs) -> Source {
        if !ctx.reads_prop("title") {
            return Source::absent();
        }
        let text =
            |ctx: &mut PlanCtx<'_, '_>, s: &str| Source::Leaf(Leaf::GivenText(Some(ctx.intern(s))));
        match ctx.kept_child_text(ComponentType::Title) {
            Some(Some(child)) => return text(ctx, &child),
            Some(None) => {
                return match ctx.kept_child(ComponentType::Title) {
                    Some(t) => t.port(crate::components::containers::title::VALUE),
                    None => Source::absent(),
                };
            }
            None => {}
        }
        let word = match attrs.renameTo.as_deref().map(str::trim) {
            Some(name) => name.to_string(),
            None => ctx
                .host_word("section-name.proof")
                .unwrap_or_else(|| "Proof".to_string()),
        };
        let at = Props::PORTS;
        crate::components::containers::section::auto_title(
            ctx,
            wiring,
            &word,
            [
                (attrs.includeAutoName, at.includeAutoName, false),
                (
                    attrs.includeAutoNameIfNoTitle,
                    at.includeAutoNameIfNoTitle,
                    true,
                ),
                (attrs.noAutoTitle, at.noAutoTitle, false),
            ],
            None,
        )
    }

    /// Its `collapsible` and its open state, from `startOpen`.
    pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let attrs = Attrs::of(ctx.record());
        crate::components::containers::section::refuse_as_list(attrs.asList, "proof")?;
        let mut wiring = ElemWiring::of(ComponentType::Proof);
        let at = Props::PORTS;
        let (w, correctness, aggregate, weight_written) = crate::components::containers::check_work::sectioning_scoring!(
            ctx,
            &mut wiring,
            attrs,
            at
        );
        let title = title(ctx, &mut wiring, &attrs);
        let section_number = crate::components::containers::section::section_number(
            ctx,
            &mut wiring,
            at.number,
            crate::components::containers::section::IncludeParent::Told(false),
        );
        if let Some(boxed) = crate::components::containers::section::unwritten_boxed(
            ctx,
            &mut wiring,
            "proof",
            false,
        )? {
            wiring.replace(Props::PORTS.boxed, boxed);
        }
        let submit_label =
            crate::components::containers::section::submit_label_if_read(ctx, &mut wiring);
        wiring.set_planned(Planned {
            collapsible: Wire::scalar(attrs.collapsible, GivenId::Attr(attr::collapsible, 0)),
            openState: Wire::scalar(attrs.startOpen, GivenId::Attr(attr::startOpen, 0)),
            sectionNumber: section_number.into(),
            title: title.into(),
            weightWritten: weight_written,
            aggregateScores: aggregate,
            showCorrectness: correctness.show.into(),
            colorCorrectness: correctness.color.into(),
            colorCorrectnessWritten: correctness.color_written.into(),
            submitLabel: submit_label,
            completedColorRequiresCredit:
                crate::components::containers::section::completed_color_requires_credit(ctx),
            sectionWideCheckWork: w.section_wide,
            numSubmissions: w.num_submissions,
            maxNumAttempts: w.max_num_attempts,
            numAttemptsLeft: w.num_attempts_left,
            suppressAnswerSubmitButtons: w.suppress,
            createSubmitAllButton: w.create_button,
            creditAchievedForCheckWork: w.credit_for_check_work,
            drawsCorrectness: w.draws_correctness,
        });
        Ok(wiring)
    }
}

/// `<page>`: its definition and its planner.
pub(crate) mod page {
    use crate::compile::api::*;
    use crate::components::define::*;
    use crate::error::Result;

    component! {
        /// `<page>`: the content of one printed page, on screen a block
        /// around its children. Both sequences pass through it (ADR 0058):
        /// a section inside it is numbered as if written beside it, and the
        /// problems each on a page in a `<problems>` are its items.
        tags: ["page"],
        flags: [container, passes_both],
        props {
            // Its parent's `asList`, which it passes through, else false,
            // as the current core's.
            asList: by_planner { boolean, derived },
        }
        planner: Plan(plan),
    }

    /// Its `asList`, where the document reads it (ADR 0127): its parent's.
    pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        wiring.set_planned(Planned {
            asList: parent_as_list(ctx),
        });
        Ok(wiring)
    }

    /// The `asList` of an element that passes its parent's through (a
    /// `<page>`, a `<cascade>`): its parent's, else false; where the
    /// document reads it (ADR 0127).
    pub(crate) fn parent_as_list(ctx: &mut PlanCtx<'_, '_>) -> Wire {
        if !ctx.reads_prop("asList") {
            return Wire::absent();
        }
        match ctx.ancestor_prop(|_| true, "asList") {
            Some(Some(parent)) => Wire::from(parent),
            _ => Wire::constant(0.0),
        }
    }
}
