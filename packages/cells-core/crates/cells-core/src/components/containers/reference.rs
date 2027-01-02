//! `<ref>`: a link around its content, and the text a reference reads
//! of it: where it goes and what it shows (sweep 6, ADR 0101).

use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;
use crate::program::{OpSpec, SymKind, texts::Sep};

component! {
    /// `<ref to="$sec">See it</ref>`, `<ref to="https://doenet.org"/>`: a
    /// link around its children, which the renderer draws from `to` as
    /// written. `url` is where it goes, as text: `#` and the name of the
    /// component it names, else `to` as written (`#` with neither);
    /// `activityId` and `activityUrlPostfix` split a `doenet:` address
    /// (`doenet:abc?x` is `abc` and `?x`). `linkText` is its children's
    /// text joined, else the title of the component it names, else its
    /// address; `???` when that leaves nothing. A numbered equation it
    /// names has no title: its text is its `equationTag` in parentheses,
    /// "(1)" (ADR 0044, amended), `???` while it has none. It shows as
    /// `linkText`.
    tags: ["ref"],
    flags: [container, copyable],
    text: Text(linkText),
    props {
        url: by_planner { text },
        linkText: by_planner { rendered, text },
        activityId: by_planner { text },
        activityUrlPostfix: by_planner { text },
        // Attributes read back as the current core shows them (ADR 0124).
        textType: echo("type-global"),
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
    }
    // Its text is what it shows, as the current core's.
    alternate_names {
        text: linkText,
    }
    // Drawn as a button rather than a link (#3350).
    presentation { createButton, textType }
    attributes {
        to: Link,
    }
    planner: Plan(plan),
}

/// Its address from `to` and its text from its children or what it names.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ctx.component_type());
    let text = |ctx: &mut PlanCtx<'_, '_>, s: &str| -> Wire {
        Source::Leaf(Leaf::GivenText(Some(ctx.intern(s)))).into()
    };
    let (url, activity_id, postfix, target) = match attrs.to {
        Some(LinkAttr::Component(p)) => {
            let name = ctx.ref_shown(p);
            (
                format!("#{}", name.trim_start_matches('$')),
                String::new(),
                String::new(),
                Some(p),
            )
        }
        Some(LinkAttr::Text(s)) => {
            let url = if s.is_empty() { "#".to_string() } else { s };
            let (id, postfix) = doenet_address(&url).unwrap_or_default();
            (url, id, postfix, None)
        }
        None => ("#".to_string(), String::new(), String::new(), None),
    };
    let empty = ctx.intern("");
    let children = ctx.children_joined(&mut wiring)?;
    let no_children = matches!(
        &children,
        Some(Source::Leaf(Leaf::GivenText(Some(id)))) if *id == empty
    );
    let link_text = match (children, target) {
        (Some(joined), _) if !no_children => Wire::from(joined),
        (None, _) => Wire::absent(),
        // A titled section whose heading shows its name and its number
        // before its title shows them, "Section 2" (ref.text, #4150).
        (_, Some(p)) if let Some(name) = named_and_numbered(ctx, &mut wiring, p) => name.into(),
        // A figure or a table shows its name, "Figure 1", even with a
        // title (#3001). While `to` names nothing, `???` (ref.text).
        (_, Some(p)) => match ctx
            .ref_prop(p, "figureName")
            .or_else(|| ctx.ref_prop(p, "tableName"))
            .or_else(|| ctx.ref_prop(p, "title"))
        {
            Some(name) if ctx.may_be_missing(p) => {
                let name = wiring.hidden(Source::reference(name));
                let none = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(
                    ctx.intern(NOTHING_TO_SHOW),
                ))));
                Wire::computed(OpSpec::Sym(SymKind::TextOnBlank), vec![name, none])
            }
            Some(name) => Source::reference(name).into(),
            None => match equation_number(ctx, &mut wiring, p) {
                Some(number) => number.into(),
                None => no_link_text(ctx),
            },
        },
        (_, None) if url == "#" => no_link_text(ctx),
        (_, None) => text(ctx, &url),
    };
    wiring.set_planned(Planned {
        url: text(ctx, &url),
        linkText: link_text,
        activityId: text(ctx, &activity_id),
        activityUrlPostfix: text(ctx, &postfix),
    });
    Ok(wiring)
}

/// The text of a ref to an equation: its tag in parentheses, "(1)" (ADR
/// 0044, amended), and `???` while it has none, one `to` names past what
/// there is or a row a value leaves unnumbered. None for what is no
/// equation, or a row never numbered.
fn equation_number(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, p: RefId) -> Option<Source> {
    if ctx.names_unnumbered_row(p) {
        return None;
    }
    let tag = ctx.ref_prop(p, "equationTag")?;
    let mut word = |ctx: &mut PlanCtx<'_, '_>, s: &str| {
        wiring.hidden(Source::Leaf(Leaf::GivenText(Some(ctx.intern(s)))))
    };
    let (open, close) = (word(ctx, "("), word(ctx, ")"));
    let none = word(ctx, NOTHING_TO_SHOW);
    let tag = wiring.hidden(Source::reference(tag));
    let shown = Source::computed(
        OpSpec::Sym(SymKind::JoinWith {
            n: 3,
            kinds: 0,
            sep: Sep::Empty,
        }),
        vec![open, tag, close],
    );
    let always = !ctx.may_be_missing(p) && ctx.ref_prop(p, "numbered").is_none();
    if always {
        return Some(shown);
    }
    let shown = wiring.hidden(shown);
    // Whether there is a tag: its length, none of the missing value's.
    let some = wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::TextLength),
        vec![tag],
    ));
    Some(Source::vector(
        crate::program::VecOp::Follow,
        vec![some, none, shown],
    ))
}

/// What a ref shows whose target has nothing a link could name.
const NOTHING_TO_SHOW: &str = "???";

/// The text of a ref to a division whose heading writes both its name and
/// its number (`includeAutoName` and `includeAutoNumber` on, as literals):
/// its name, in English, and its number, "Section 2" (ref.text, #4150).
/// None for any other target, a division renamed (`renameTo`) or written
/// as a `<division>` among them.
fn named_and_numbered(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: RefId,
) -> Option<Source> {
    let tag = match ctx.ref_written_tag(p)? {
        "division" => ctx.ref_written_text(p, "type")?,
        tag => tag.to_string(),
    };
    // Only these take a `renameTo`, which the name would then follow.
    if matches!(tag.as_str(), "problems" | "exercises") {
        return None;
    }
    let word = super::section::SECTION_TAGS
        .iter()
        .find(|s| s.tag == tag)?
        .title;
    let on = |ctx: &PlanCtx<'_, '_>, name| {
        ctx.ref_written_text(p, name)
            .is_some_and(|t| t.is_empty() || t.eq_ignore_ascii_case("true"))
    };
    if !on(ctx, "includeAutoName") || !on(ctx, "includeAutoNumber") {
        return None;
    }
    let number = ctx.ref_prop(p, "sectionNumber")?;
    let word = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(ctx.intern(word)))));
    let number = wiring.hidden(Source::reference(number));
    Some(Source::computed(
        OpSpec::Sym(SymKind::JoinWith {
            n: 2,
            kinds: 0,
            sep: Sep::Space,
        }),
        vec![word, number],
    ))
}

/// The text of a ref with no content whose target shows nothing a link
/// could name (ref.text, #4150): `???`, with a warning to write the
/// link's text.
fn no_link_text(ctx: &mut PlanCtx<'_, '_>) -> Wire {
    ctx.warn(
        "cells-ref-no-text",
        "This `<ref>` has no content, and what it links to has no title or number to show, so it shows ???. Write the link's text inside the `<ref>`.",
    );
    Source::Leaf(Leaf::GivenText(Some(ctx.intern(NOTHING_TO_SHOW)))).into()
}

/// The activity and what follows it of a `doenet:` address
/// (`doenet:abc#p` is `abc` and `#p`), as the current core's `<ref>`
/// splits one.
fn doenet_address(url: &str) -> Option<(String, String)> {
    let rest = url
        .get(..7)?
        .eq_ignore_ascii_case("doenet:")
        .then(|| &url[7..])?;
    let end = rest
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(rest.len());
    let (id, postfix) = rest.split_at(end);
    let well_formed = !id.is_empty() && (postfix.is_empty() || postfix.starts_with(['?', '#']));
    well_formed.then(|| (id.to_string(), postfix.to_string()))
}

#[cfg(test)]
mod tests {
    use super::doenet_address;

    #[test]
    fn a_doenet_address_splits_after_its_activity() {
        let split = |s| doenet_address(s).unwrap_or_default();
        assert_eq!(split("doenet:abc"), ("abc".into(), "".into()));
        assert_eq!(split("doenet:abc#p"), ("abc".into(), "#p".into()));
        assert_eq!(
            split("Doenet:abc?cid=def"),
            ("abc".into(), "?cid=def".into())
        );
        assert_eq!(split("doenet:abc/d"), (String::new(), String::new()));
        assert_eq!(split("https://doenet.org"), (String::new(), String::new()));
    }
}

#[cfg(all(test, feature = "testing"))]
#[path = "reference.spec.rs"]
mod spec;
