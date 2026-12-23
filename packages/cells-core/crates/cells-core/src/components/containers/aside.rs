//! `<aside>`: a collapsible block, numbered among the divisions around it
//! as the current core numbers it ("Aside 2"; `Sectioning.js`, an aside is a
//! division numbered with its siblings).

use super::section::join_with;
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;
use crate::program::texts::Sep;

component! {
    /// `<aside>`: a collapsible block whose `<title>` is the summary,
    /// numbered among its sibling sections, whatever their tag, as a
    /// section is (`number`, an aggregate). The renderer reads
    /// `startOpen`; the parser, `postponeRendering`.
    tags: ["aside"],
    flags: [container, style_scope, collapsible],
    list_item: Section,
    numbered: Titled(includeParentNumber, label, title_word),
    props {
        number: aggregate(Count, SectionsThrough) { rendered },
        includeParentNumber: by_planner { rendered },
        label: by_planner,
        // Collapsible and closed unless it says otherwise (ADR 0084).
        collapsible: by_planner { rendered },
        openState: by_planner { interactive, rendered },
        notCollapsible: computed(OpSpec::Not, [collapsible]),
        open: computed(OpSpec::Max, [notCollapsible, openState]),
        // Attributes read back as the current core shows them (ADR 0124).
        sectionWideCheckWork: echo("false"),
        displayDigitsForCreditAchieved: echo("3"),
        includeAutoName: echo("false"),
        includeAutoNumber: echo("false"),
        noAutoTitle: echo("false"),
        includeAutoNameIfNoTitle: echo("true"),
        includeAutoNumberIfNoTitle: echo("true"),
        asList: echo("false"),
        // As written, else its cascade's `boxAll` (the planner's).
        boxed: echo("false"),
        // Its last `<title>` child's text, else "Aside" and its number,
        // as the current core's default title (CORE-REQUESTS 106).
        title: by_planner { text, derived },
    }
    presentation { postponeRendering }
    attributes {
        includeParentNumber: LiteralFlag,
        collapsible: Flag(true),
        startOpen: Flag(false),
    }
    planner: Plan(plan),
}

/// The word an aside's title shows.
fn title_word(_label: usize) -> &'static str {
    "Aside"
}

/// An aside's `includeParentNumber`, a literal (off unless given), and its
/// `label`, which has one word.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let include = match attrs.includeParentNumber {
        None => 0.0,
        Some(Some(on)) => f64::from(on),
        Some(None) => {
            return Err(crate::error::Error::Unsupported(
                "'includeParentNumber' on an <aside> must be a literal: it decides how it is numbered"
                    .into(),
            ));
        }
    };
    let mut wiring = ElemWiring::of(ComponentType::Aside);
    if let Some(boxed) = super::section::unwritten_boxed(ctx, "aside", false)? {
        wiring.replace(Props::PORTS.boxed, Source::constant(boxed));
    }
    let title = title(ctx, &mut wiring, include != 0.0);
    wiring.set_planned(Planned {
        title: title.into(),
        includeParentNumber: Wire::constant(include),
        label: Wire::constant(0.0),
        collapsible: Wire::scalar(attrs.collapsible, GivenId::Attr(attr::collapsible, 0)),
        openState: Wire::scalar(attrs.startOpen, GivenId::Attr(attr::startOpen, 0)),
    });
    Ok(wiring)
}

/// An aside's title, where the document reads it: its last `<title>` child's text (joined in the tick
/// when it holds more than text), else its word and its number in the
/// host's order, "Aside 2" in English. Under a parent's number
/// (`includeParentNumber`) the number is one this core does not compose:
/// none, not a wrong one.
fn title(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, include: bool) -> Source {
    // Not read: not made (ADR 0127).
    if !ctx.reads_prop("title") {
        return Source::absent();
    }
    let at = Props::PORTS;
    let text =
        |ctx: &mut PlanCtx<'_, '_>, s: &str| Source::Leaf(Leaf::GivenText(Some(ctx.intern(s))));
    match ctx.kept_child_text(ComponentType::Title) {
        Some(Some(child)) => return text(ctx, &child),
        Some(None) => {
            return match ctx.kept_child(ComponentType::Title) {
                Some(title) => title.port(super::title::VALUE),
                None => Source::absent(),
            };
        }
        None => {}
    }
    if include {
        return Source::absent();
    }
    let number = wiring.hidden(Source::computed(join_with(1, Sep::Dot), vec![at.number]));
    let word = ctx
        .host_word("section-name.aside")
        .unwrap_or_else(|| "Aside".to_string());
    if let Some(template) = ctx.host_word("section-title-prefix[name-number]") {
        return super::section::from_template(ctx, wiring, &template, &word, number);
    }
    let word = wiring.hidden(text(ctx, &word));
    Source::computed(join_with(2, Sep::Space), vec![word, number])
}

#[cfg(all(test, feature = "testing"))]
#[path = "aside.spec.rs"]
mod spec;
