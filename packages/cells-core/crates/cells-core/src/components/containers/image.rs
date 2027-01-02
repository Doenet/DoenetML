//! `<image>`: an image laid out in the flow of the document (ADR 0078,
//! [`super::media`]).

use super::media::{MEDIUM, Shown, layout_following, sizing_infos};
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// `<image source="..." size="small"/>`: an image, its `size` a
    /// preset (`medium` by default, else the nearest to `width`), its
    /// `width` the text of it, `horizontalAlign` and `displayMode`;
    /// `decorative` when it describes nothing, else it needs a
    /// `<shortDescription>`.
    tags: ["image"],
    // Its one value a reader moves is its anchor, which `fixLocation`
    // holds (stream 14, #4253).
    flags: [copyable, located],
    needs: Description,
    list_item: Top,
    props {
        size: by_planner { text, rendered },
        // Its preset's in pixels (`425px`), or in a graph the width it is
        // drawn at there, as the current core's.
        width: by_planner { text },
        // How wide it is drawn in a graph, whichever it is written in: an
        // extend of one outside may be drawn in one (`Layout::in_graph`).
        graphWidth: by_planner { text, rendered, private },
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
        // Its licenses' names and URLs, side by side, as the current
        // core's `Image.js` derives them from `licenseCodes`, else
        // `licenseName` and `licenseUrl` (#2866); each list joined with
        // commas. Made only where read (ADR 0127).
        licenseNames: by_planner { text, derived },
        licenseUrls: by_planner { text, derived },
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
        // How a download of it is named and typed, which the current core's
        // renderer is given and reads no further.
        asFileName, mimeType,
    }
    attributes {
        size: ChoiceOrRef(MEDIUM),
        width: LengthOrRef,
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
    let mut wiring = ElemWiring::of(ctx.component_type());
    sizing_infos(ctx, "medium");
    let l = layout_following(
        ctx,
        &mut wiring,
        attrs.size,
        attrs.width,
        MEDIUM,
        Shown::Image,
    )?;
    // A code that is no license's: an error at `licenseCodes`, read as
    // not written (DIAGNOSTICS-2.8).
    if let Some(codes) = ctx.written_attr_text("licenseCodes")
        && bad_license_codes(&codes)
    {
        let allowed = LICENSES
            .iter()
            .map(|l| l.0.to_uppercase())
            .collect::<Vec<_>>()
            .join(", ");
        ctx.error_not_boxing(&crate::error::Error::BadKeyword {
            attr: "licenseCodes".into(),
            text: codes.trim().to_string(),
            allowed,
        });
    }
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
        width: match ctx.within(|ty| ty.tag() == "graph") {
            true => Wire::own(Props::PORTS.graphWidth),
            false => l.width,
        },
        graphWidth: l.in_graph,
        decorative: Wire::scalar(attrs.decorative, GivenId::Attr(attr::decorative, 0)),
        rotate: Wire::attr(attr::rotate, attrs.rotate)
            .unwrap_or_else(|| Wire::given_by(attr::rotate, 0.0)),
        source,
        // Not written, a blank a write can set and clear (#4555), as the
        // current core's: an input bound to it gives it a value.
        aspectRatio: Wire::attr(attr::aspectRatio, attrs.aspectRatio)
            .unwrap_or_else(|| Wire::given_by(attr::aspectRatio, crate::program::MISSING)),
        licenseNames: license_list(ctx, "licenseNames")?,
        licenseUrls: license_list(ctx, "licenseUrls")?,
    });
    Ok(wiring)
}

/// Its licenses' names (`licenseNames`) or URLs where a reference reads
/// them, from its literal attributes, joined with commas.
fn license_list(ctx: &mut PlanCtx<'_, '_>, name: &str) -> Result<Wire> {
    if !ctx.reads_prop(name) {
        return Ok(Wire::absent());
    }
    let text = |attr: &str| -> Result<Option<String>> {
        match (ctx.written_attr_nodes(attr), ctx.written_attr_text(attr)) {
            (None, _) => Ok(None),
            (Some(_), Some(t)) => Ok(Some(t)),
            (Some(_), None) => Err(crate::error::Error::Unsupported(format!(
                "<image {attr}> written with a reference, its `{name}` read back"
            ))),
        }
    };
    let codes = text("licenseCodes")?;
    let version = license_version(text("licenseVersion")?.as_deref());
    let (license, url) = (text("licenseName")?, text("licenseUrl")?);
    let (names, urls) = licenses(
        codes.as_deref(),
        &version,
        license.as_deref(),
        url.as_deref(),
    );
    let list = if name == "licenseNames" { names } else { urls };
    let id = ctx.intern(&list.join(", "));
    Ok(Source::Leaf(Leaf::GivenText(Some(id))).into())
}

/// The licenses an image's `licenseCodes` may name, as the current core's
/// `mediaLicenses` (`@doenet/utils`): each code, its name, and its URL, in
/// which a Creative Commons license's `{v}` is its version.
pub(crate) const LICENSES: &[(&str, &str, &str)] = &[
    (
        "cc-by",
        "Creative Commons Attribution",
        "https://creativecommons.org/licenses/by/{v}/",
    ),
    (
        "cc-by-sa",
        "Creative Commons Attribution-ShareAlike",
        "https://creativecommons.org/licenses/by-sa/{v}/",
    ),
    (
        "cc-by-nd",
        "Creative Commons Attribution-NoDerivatives",
        "https://creativecommons.org/licenses/by-nd/{v}/",
    ),
    (
        "cc-by-nc",
        "Creative Commons Attribution-NonCommercial",
        "https://creativecommons.org/licenses/by-nc/{v}/",
    ),
    (
        "cc-by-nc-sa",
        "Creative Commons Attribution-NonCommercial-ShareAlike",
        "https://creativecommons.org/licenses/by-nc-sa/{v}/",
    ),
    (
        "cc-by-nc-nd",
        "Creative Commons Attribution-NonCommercial-NoDerivatives",
        "https://creativecommons.org/licenses/by-nc-nd/{v}/",
    ),
    (
        "cc0",
        "CC0 1.0 Public Domain Dedication",
        "https://creativecommons.org/publicdomain/zero/1.0/",
    ),
    (
        "pdm",
        "Public Domain Mark 1.0",
        "https://creativecommons.org/publicdomain/mark/1.0/",
    ),
    (
        "gfdl",
        "GNU Free Documentation License",
        "https://www.gnu.org/licenses/fdl-1.3.html",
    ),
    (
        "fal",
        "Free Art License 1.3",
        "https://artlibre.org/licence/lal/en/",
    ),
    (
        "ogl",
        "Open Government Licence v3.0 (UK)",
        "https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/",
    ),
    ("mit", "MIT License", "https://opensource.org/license/mit"),
    (
        "apache-2.0",
        "Apache License 2.0",
        "https://www.apache.org/licenses/LICENSE-2.0",
    ),
];

/// The versions a Creative Commons `licenseVersion` may be, the first its
/// default (`Image.js`).
pub(crate) const LICENSE_VERSIONS: &[&str] = &["4.0", "1.0", "2.0", "2.5", "3.0"];

/// The licenses `licenseCodes` names, as written, read without case:
/// none when one of its codes is no license's, as if it were not written
/// (an error at it, DIAGNOSTICS-2.8).
pub(crate) fn license_codes(
    text: &str,
) -> Vec<&'static (&'static str, &'static str, &'static str)> {
    text.split_whitespace()
        .map(|code| {
            let code = code.to_lowercase();
            LICENSES.iter().find(|l| l.0 == code)
        })
        .collect::<Option<Vec<_>>>()
        .unwrap_or_default()
}

/// Whether `license`, one of [`LICENSES`], has versions.
pub(crate) fn license_has_versions(license: &(&str, &str, &str)) -> bool {
    license.2.contains("{v}")
}

/// Whether `licenseCodes` written as `text` holds a code that is no
/// license's.
fn bad_license_codes(text: &str) -> bool {
    text.split_whitespace()
        .any(|code| !LICENSES.iter().any(|l| l.0 == code.to_lowercase()))
}

/// `licenseVersion` as written, lower-cased; `4.0` when not written or no
/// version.
pub(crate) fn license_version(text: Option<&str>) -> String {
    text.map(|t| t.trim().to_lowercase())
        .filter(|v| LICENSE_VERSIONS.contains(&v.as_str()))
        .unwrap_or_else(|| LICENSE_VERSIONS[0].to_string())
}

/// Its licenses' names and URLs, side by side, as `Image.js` derives
/// them: of the codes `codes` names, else of `name` (with `url`, or
/// `""`), else none.
pub(crate) fn licenses(
    codes: Option<&str>,
    version: &str,
    name: Option<&str>,
    url: Option<&str>,
) -> (Vec<String>, Vec<String>) {
    let read: Vec<_> = codes.map(license_codes).unwrap_or_default();
    if !read.is_empty() {
        return read
            .iter()
            .map(|l| (l.1.to_string(), l.2.replace("{v}", version)))
            .unzip();
    }
    match name {
        Some(name) => (
            vec![name.to_string()],
            vec![url.unwrap_or_default().to_string()],
        ),
        None => (Vec::new(), Vec::new()),
    }
}

#[cfg(test)]
#[path = "image.spec.rs"]
mod spec;
