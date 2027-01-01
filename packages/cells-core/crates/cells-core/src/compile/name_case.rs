//! The name an unknown tag or property differs from only in case, for its
//! error to suggest (NAMES-1.1, #5343): names are matched as written.

use crate::components::{ComponentType, PropType};
use crate::dast::{CopyKind, Dast, NodeId, NodeKind};
use crate::diagnostics::{Arg, Diagnostic};

/// The type each typed list tag's `<list>` has.
const TYPED_LISTS: [(&str, &str); 8] = [
    ("mathList", "math"),
    ("numberList", "number"),
    ("textList", "text"),
    ("booleanList", "boolean"),
    ("pointList", "point"),
    ("vectorList", "vector"),
    ("intervalList", "interval"),
    ("tupleList", "math"),
];

/// The one of `candidates` that `written` differs from only in case; None
/// where it is one of them, or several are.
fn differing_in_case(
    written: &str,
    candidates: impl IntoIterator<Item = &'static str>,
) -> Option<&'static str> {
    let mut found = None;
    for candidate in candidates {
        if candidate == written {
            return None;
        }
        if candidate.eq_ignore_ascii_case(written) {
            if found.is_some_and(|f| f != candidate) {
                return None;
            }
            found = Some(candidate);
        }
    }
    found
}

/// The tag to suggest for `written`, one no component has: a typed list tag
/// in another case is read as a `<list>` of its type, or of its source's
/// where it `extends` one.
fn tag(written: &str, extends: bool) -> Option<String> {
    if let Some(list) = differing_in_case(written, TYPED_LISTS.map(|(t, _)| t)) {
        let of = TYPED_LISTS.iter().find(|(t, _)| *t == list)?.1;
        return Some(if extends {
            "list".to_string()
        } else {
            format!("list type=\"{of}\"")
        });
    }
    let tags = (ComponentType::ALL.iter())
        .flat_map(|ty| ty.def().tags.iter().copied())
        .filter(|t| !t.starts_with('_'));
    differing_in_case(written, tags).map(str::to_string)
}

/// The property of `ty` to suggest for `written`, one it doesn't have: the
/// one it is in another case, or by an index the entry it names
/// (`X1`, `xs[1]`; `VertexX2_1`, `vertices[2][1]`).
fn property(ty: ComponentType, written: &str) -> Option<String> {
    let unnamed = |name: &str| {
        (ty.prop_defs().iter()).any(|p| p.name == name && (p.private || p.unnamed))
            || (ty.alternate_names())
                .any(|(from, to)| to == name && from != to && from.eq_ignore_ascii_case(to))
    };
    let props: Vec<&'static str> = crate::components::prop_names(ty)
        .into_iter()
        .filter(|name| !unnamed(name))
        .chain(ty.list().into_iter().flat_map(|l| l.names.iter().copied()))
        .chain((ty.structure_kind().is_some() || ty.list().is_some()).then_some("numItems"))
        .collect();
    let whole = (props.iter().copied()).filter(|name| !ty.is_entry_name(name));
    if let Some(name) = differing_in_case(written, whole) {
        return Some(name.to_string());
    }
    let (entry, coordinate) = match written.rsplit_once('_') {
        Some((entry, k)) => (entry, Some(number(k)?)),
        None => (written, None),
    };
    let word = entry.trim_end_matches(|c: char| c.is_ascii_digit());
    let k = number(&entry[word.len()..])?;
    if coordinate.is_none() && word.eq_ignore_ascii_case("x") && ty.named_prop("xs").is_some() {
        return Some(format!("xs[{k}]"));
    }
    // An entry of a list named by its one (`valign2`, `vAligns[2]`).
    let lists = (props.iter().copied())
        .filter(|name| matches!(ty.prop_type(name), Some(PropType::ListOf(_))));
    if coordinate.is_none()
        && let Some(name) = differing_in_case(&format!("{word}s"), lists)
    {
        return Some(format!("{name}[{k}]"));
    }
    let list = ty.list()?;
    let name = list.names.first()?;
    match coordinate {
        None => (word.eq_ignore_ascii_case(list.item)).then(|| format!("{name}[{k}]")),
        Some(c) => word
            .eq_ignore_ascii_case(&format!("{}x", list.item))
            .then(|| format!("{name}[{k}][{c}]")),
    }
}

/// The entry or the coordinate `digits` writes, counted from 1.
fn number(digits: &str) -> Option<u32> {
    digits
        .parse()
        .ok()
        .filter(|&k| k > 0 && !digits.starts_with('+'))
}

/// Has the error of each unknown tag and property suggest the name it
/// differs from only in case, where there is one.
pub(super) fn suggest_names(dast: &Dast, list: &mut [Diagnostic]) {
    for d in list {
        let arg = |name: &str| match d.args.get(name) {
            Some(Arg::Text(text)) => Some(text.clone()),
            _ => None,
        };
        let suggestion = match d.code {
            "doenet-e0002" => {
                let Some(n) = d
                    .node
                    .filter(|&n| n != NodeId::NONE && dast.kind(n) == NodeKind::Element)
                else {
                    continue;
                };
                arg("componentType")
                    .and_then(|t| tag(&t, dast.copy_kind(n) == Some(CopyKind::Extend)))
            }
            "doenet-e0106" => (|| {
                let ty = ComponentType::from_tag(&arg("componentType")?)?;
                let (reference, written) = (arg("reference")?, arg("property")?);
                let owner = reference.strip_suffix(&written)?;
                Some(format!("{owner}{}", property(ty, &written)?))
            })(),
            _ => continue,
        };
        let Some(suggestion) = suggestion else {
            continue;
        };
        d.message = match d.code {
            "doenet-e0002" => format!("{}. Did you mean `<{suggestion}>`?", d.message),
            _ => format!("{}. Did you mean `{suggestion}`?", d.message),
        };
        d.args.extend(crate::diagnostics::texts(vec![
            ("hasSuggestion", "true".to_string()),
            ("suggestion", suggestion),
        ]));
    }
}
