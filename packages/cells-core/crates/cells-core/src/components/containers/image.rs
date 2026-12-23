//! `<image>`: an image laid out in the flow of the document (ADR 0078,
//! [`super::media`]).

use super::media::{MEDIUM, layout};
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// `<image source="..." size="small"/>`: an image, its `size` a
    /// preset (`medium` by default, else the nearest to `width`), its
    /// `width` in pixels, `horizontalAlign` and `displayMode`;
    /// `decorative` when it describes nothing, else it needs a
    /// `<shortDescription>`.
    tags: ["image"],
    // Its one value a reader moves is its anchor, which `fixLocation`
    // holds (stream 14, #4253).
    flags: [copyable, located],
    needs: Description,
    list_item: Top,
    props {
        size: by_planner,
        width: by_planner { rendered },
        horizontalAlign: choice(&["center", "left", "right"]) { rendered },
        displayMode: choice(&["block", "inline"]) { rendered },
        decorative: by_planner { rendered },
        rotate: by_planner { rendered },
        source: by_planner { rendered },
        aspectRatio: by_planner { rendered },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Attributes read back as the current core shows them (ADR 0124).
        authorName: echo(""),
        authorUrl: echo(""),
        imageName: echo(""),
        originalUrl: echo(""),
        licenseCodes: echo_choice(&["cc-by=CC-BY", "cc-by-sa=CC-BY-SA", "cc-by-nd=CC-BY-ND", "cc-by-nc=CC-BY-NC", "cc-by-nc-sa=CC-BY-NC-SA", "cc-by-nc-nd=CC-BY-NC-ND", "cc0=CC0", "pdm=PDM", "gfdl=GFDL", "fal=FAL", "ogl=OGL", "mit=MIT", "apache-2.0=APACHE-2.0"]),
        licenseVersion: echo_choice(&["4.0", "1.0", "2.0", "2.5", "3.0"]),
        asFileName: echo(""),
        mimeType: echo(""),
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        // Where it is drawn in a graph, which a drag moves (`moveImage`,
        // CORE-REQUESTS row 72).
        ..anchor
    }
    combined_props {
        anchor: [anchorX, anchorY],
    }
    // Where it came from, which the renderer reads as written to credit
    // it (#2920).
    presentation {
        authorName, authorUrl, imageName, originalUrl, licenseCodes, licenseVersion, licenseName,
        licenseUrl,
    }
    attributes {
        size: Choice(MEDIUM),
        width: Length,
        decorative: Flag(false),
        rotate: Scalar,
        source: Content,
        aspectRatio: Scalar,
    }
    // A click or a focus: what waits on it acts (ADR 0092).
    actions {
        imageClicked: crate::components::geometry::point::nothing [Click],
        imageFocused: crate::components::geometry::point::nothing [Focus],
    }
    planner: Plan(plan),
}

/// Its layout settled from its literal attributes; its rotation and
/// aspect ratio values.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let l = layout(ctx, attrs.size, attrs.width, attr::size, MEDIUM);
    let mut wiring = ElemWiring::of(ctx.component_type());
    // Its source as written, trimmed, or what a reference in it reads
    // (`source="$ti"`), as a `<text>`'s content is read.
    let source = match attrs.source {
        Some(v) if !matches!(v.value, ChildValue::Text { .. } | ChildValue::Blank) => {
            crate::components::values::text::text_of_children(
                ctx,
                &mut wiring,
                &v,
                Some(GivenId::Attr(attr::source, 0)),
            )?
        }
        v => {
            let text = match v.map(|v| v.value) {
                Some(ChildValue::Text { text, .. }) => text,
                _ => String::new(),
            };
            let id = ctx.intern(text.trim());
            Wire::given_text(GivenId::Attr(attr::source, 0), id)
        }
    };
    wiring.set_planned(Planned {
        size: l.size,
        width: l.width,
        decorative: Wire::scalar(attrs.decorative, GivenId::Attr(attr::decorative, 0)),
        rotate: Wire::attr(attr::rotate, attrs.rotate)
            .unwrap_or_else(|| Wire::given_by(attr::rotate, 0.0)),
        source,
        aspectRatio: Wire::attr(attr::aspectRatio, attrs.aspectRatio).unwrap_or_else(Wire::absent),
    });
    Ok(wiring)
}

#[cfg(test)]
#[path = "image.spec.rs"]
mod spec;
