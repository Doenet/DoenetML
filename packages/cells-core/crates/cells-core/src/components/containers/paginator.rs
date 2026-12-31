//! `<paginator>`: a block showing one of its children at a time, and
//! `<paginatorControls>`, the buttons that turn its pages.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::document::ActionView;
use crate::error::{Error, Result};
use crate::tick::Request;

component! {
    /// `<paginator initialPage="2">`: each child a page, of which the
    /// renderer shows the one `currentPage` names (the current core's
    /// `childIndicesToRender`, its place less one). Every page is in the
    /// document whichever shows, so an answer on a page not shown still
    /// counts in its section's credit, as in the current core.
    /// `currentPage` is the paginator's own state, `pageStored`, held to
    /// `1..numPages` by a `Min` and a `Max` whose bounds are forward
    /// inputs, so a request on it is a projection (the current core's
    /// inverse reading `stateValues.numPages`). Its `setPage` action
    /// requests it; `numPages` counts its children, fixed when the
    /// document is compiled.
    tags: ["paginator"],
    flags: [container, navigation],
    props {
        numPages: by_planner { rendered, read_by_action },
        pageStored: by_planner,
        atMostLast: computed(OpSpec::Min, [pageStored, numPages]),
        currentPage: computed(OpSpec::Max, [atMostLast, (1.0)]) { written_by_action, rendered },
    }
    attributes {
        initialPage: Literal(1.0),
    }
    actions {
        setPage: set_page,
        recordVisibilityChange: crate::components::geometry::point::nothing,
    }
    planner: Plan(plan),
}

/// The position of `numPages`: how many pages it has.
const NUM_PAGES: usize = Props::AT.numPages;
/// The position of `currentPage`: the page shown, from 1.
const CURRENT_PAGE: usize = Props::AT.currentPage;

/// Its pages, counted from its children, and its first page,
/// `initialPage` held to them (1 when it is no whole number, as the
/// current core's default reads it).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let pages = ctx.child_count().ok_or_else(|| {
        Error::Unsupported(
            "a <paginator> with a group, a repeat or a choice among its children: its pages are \
             counted when the document is compiled"
                .into(),
        )
    })?;
    let initial = attrs.initialPage?;
    let first = if initial.fract() == 0.0 && initial.is_finite() {
        initial.min(pages as f64).max(1.0)
    } else {
        1.0
    };
    let mut wiring = ElemWiring::of(ComponentType::Paginator);
    wiring.set_planned(Planned {
        numPages: Wire::constant(pages as f64),
        pageStored: Wire::from(Source::given(first)),
    });
    Ok(wiring)
}

/// `setPage`: shows page `args[0]`, held to `1..numPages`; nothing when
/// it is no whole number.
fn set_page(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let Some(&number) = args.first() else {
        return Vec::new();
    };
    if !number.is_finite() || number.fract() != 0.0 {
        return Vec::new();
    }
    let page = number.min(view.value(NUM_PAGES)).max(1.0);
    vec![view.request(CURRENT_PAGE, page)]
}

/// `<paginatorControls>`.
pub(crate) mod controls {
    use super::*;

    component! {
        /// `<paginatorControls paginator="$pgn">`: previous and next
        /// buttons and the page they are on, for the paginator its
        /// `paginator` names. `currentPage` and `numPages` are that
        /// paginator's, or 1 and 1 when it names none; `setPage` is its
        /// `setPage`. The labels are the renderer's text: `previousLabel`,
        /// `nextLabel` and `pageLabel`, as written, else the renderer's
        /// words in the document's language.
        tags: ["paginatorControls"],
        flags: [worked, navigation],
        props {
            currentPage: by_planner { rendered },
            numPages: by_planner { rendered },
            // The buttons' labels, read back: as written, else the
            // host's words in the document's language, else the current
            // core's English; and whether its own `disabled` disables it,
            // what an enclosing one does aside (`disabledDirectly`). Made
            // only where read (ADR 0127).
            previousLabel: by_planner { text, derived },
            nextLabel: by_planner { text, derived },
            pageLabel: by_planner { text, derived },
            disabledDirectly: by_planner { derived, boolean },
        }
        presentation { previousLabel, nextLabel, pageLabel }
        attributes {
            paginator: Component,
        }
        actions { setPage: set_page_of_paginator }
        children: None,
        planner: Plan(plan),
    }

    /// Its paginator's pages, read where they are, when its `paginator`
    /// names one; else one page.
    pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let attrs = Attrs::of(ctx.record());
        let mut wiring = ElemWiring::of(ComponentType::PaginatorControls);
        // Naming no paginator, it turns no pages: an attribute it can't
        // work without, an error at it, boxing it (DIAGNOSTICS-2.1); naming
        // something else, a value it can't use, an error at the attribute
        // (DIAGNOSTICS-2.8, #5557).
        if attrs.paginator.is_none()
            && !ctx.extends()
            && ctx.written_attr_nodes("paginator").is_none()
        {
            return Err(Error::MissingAttribute {
                tag: "paginatorControls".into(),
                attr: "paginator".into(),
                why: "without a paginator to name, it has no pages to turn".into(),
            });
        }
        let paginator = match attrs.paginator {
            Some(p) => match ctx.reference_type(p)? {
                Some(ComponentType::Paginator) => Some(p),
                Some(other) => {
                    let reference = ctx.attr_ref_written("paginator").unwrap_or_default();
                    ctx.error_at_attribute(
                        "paginator",
                        "cells-bad-attribute-value",
                        &format!(
                            "`paginator` names `{reference}`, a <{}>, which has no pages: it turns none. Name a <paginator>.",
                            other.tag()
                        ),
                        &[
                            ("attribute", "paginator".to_string()),
                            ("value", reference.clone()),
                            ("wanted", "paginator".to_string()),
                        ],
                    );
                    None
                }
                None => None,
            },
            None => None,
        };
        let (current, pages) = match paginator {
            Some(p) => (
                Wire::from(Source::reference(ctx.with_prop(p, "currentPage")?)),
                Wire::from(Source::reference(ctx.with_prop(p, "numPages")?)),
            ),
            None => (Wire::constant(1.0), Wire::constant(1.0)),
        };
        let disabled_directly = match ctx.reads_prop("disabledDirectly") {
            true => match (
                ctx.written_attr_nodes("disabled"),
                ctx.written_attr_text("disabled"),
            ) {
                (None, _) => Wire::constant(0.0),
                (Some(_), Some(text)) => {
                    Wire::constant(f64::from(!text.trim().eq_ignore_ascii_case("false")))
                }
                (Some(_), None) => {
                    return Err(Error::Unsupported(
                        "<paginatorControls disabledDirectly> of a `disabled` written with a reference"
                            .into(),
                    ));
                }
            },
            false => Wire::absent(),
        };
        let [previous, next, page] = [
            ("previousLabel", "paginator-previous", "Previous"),
            ("nextLabel", "paginator-next", "Next"),
            ("pageLabel", "paginator-page", "Page"),
        ]
        .map(|(name, id, english)| label(ctx, &mut wiring, name, (id, english)));
        wiring.set_planned(Planned {
            currentPage: current,
            numPages: pages,
            previousLabel: previous?,
            nextLabel: next?,
            pageLabel: page?,
            disabledDirectly: disabled_directly,
        });
        Ok(wiring)
    }

    /// Its label `name` where a reference reads it: as written, else the
    /// host's word for message `id`, else `english`, as the current core's
    /// localized default.
    fn label(
        ctx: &mut PlanCtx<'_, '_>,
        wiring: &mut ElemWiring,
        name: &str,
        (id, english): (&str, &str),
    ) -> Result<Wire> {
        if !ctx.reads_prop(name) {
            return Ok(Wire::absent());
        }
        let text = match (ctx.written_attr_nodes(name), ctx.written_attr_text(name)) {
            (None, _) => ctx.host_word(id).unwrap_or_else(|| english.into()),
            (Some(_), Some(text)) => text,
            (Some(nodes), None) => {
                return Ok(Source::own(ctx.text_of_nodes(wiring, &nodes)?).into());
            }
        };
        let id = ctx.intern(&text);
        Ok(Source::Leaf(Leaf::GivenText(Some(id))).into())
    }

    /// `setPage`: its paginator's, with the page asked for.
    fn set_page_of_paginator(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
        match view.target() {
            Some(p) if view.type_of(p) == ComponentType::Paginator => {
                view.act_with(p, "setPage", args)
            }
            _ => Vec::new(),
        }
    }
}

/// `<paginatorControls>`'s definition, specified beside the paginator's.
pub(crate) const CONTROLS: crate::components::ComponentDef = controls::DEFINITION;

#[cfg(all(test, feature = "testing"))]
#[path = "paginator.spec.rs"]
mod spec;
