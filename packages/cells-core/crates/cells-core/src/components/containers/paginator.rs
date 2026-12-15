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
    flags: [container],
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
        props {
            currentPage: by_planner { rendered },
            numPages: by_planner { rendered },
            disabled: by_planner { rendered, boolean },
        }
        presentation { previousLabel, nextLabel, pageLabel }
        attributes {
            paginator: Component,
            disabled: Flag(false),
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
        let paginator = match attrs.paginator {
            Some(p) if ctx.reference_type(p)? == Some(ComponentType::Paginator) => Some(p),
            _ => None,
        };
        let (current, pages) = match paginator {
            Some(p) => (
                Wire::from(Source::reference(ctx.with_prop(p, "currentPage")?)),
                Wire::from(Source::reference(ctx.with_prop(p, "numPages")?)),
            ),
            None => (Wire::constant(1.0), Wire::constant(1.0)),
        };
        wiring.set_planned(Planned {
            currentPage: current,
            numPages: pages,
            disabled: Wire::scalar(attrs.disabled, GivenId::Attr(attr::disabled, 0)),
        });
        Ok(wiring)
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
