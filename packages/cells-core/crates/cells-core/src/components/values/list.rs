//! `<list>`: the one tag for a list of values (D46 part 1, the list
//! plan, step 1). Its entry type is decided at load: from a literal
//! `type`, else from the components in it and what its references name,
//! else math; outlining then makes it the typed list of that type
//! ([`settled`]), so a `<list>` does all a typed list does.

use crate::compile::api::{ElemWiring, PlanCtx};
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};

component! {
    /// `<list>`: settled by outlining as the typed list of its entry type
    /// ([`settled`]); never planned as itself.
    tags: ["list"],
    flags: [copyable],
    settle: ListByEntry(settled),
    attributes {
        // The entry type, a literal tag name (D63.4).
        r#type: Text,
        maxNumber: Literal(f64::INFINITY),
    }
    children: List,
    planner: Plan(plan),
}

/// A `<list>` is always settled as a typed list before planning.
fn plan(_: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    Err(Error::Internal("a <list> left unsettled".into()))
}

/// The entry types `type` takes (D46 part 1, item 11), each with the
/// typed list it makes; `None` for a type the core has no list of yet.
const TYPES: [(&str, Option<ComponentType>); 7] = [
    ("math", Some(ComponentType::MathList)),
    ("number", Some(ComponentType::NumberList)),
    ("text", Some(ComponentType::TextList)),
    ("boolean", Some(ComponentType::BooleanList)),
    ("point", Some(ComponentType::PointList)),
    ("vector", None),
    ("interval", Some(ComponentType::IntervalList)),
];

/// What a `<list>` settles as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Settled {
    /// The typed list it is.
    pub ty: ComponentType,
    /// A `type` written in another letter case (`Text`), applied.
    pub case_warning: Option<String>,
    /// A `type` naming no type of list (`doenet-e0099`), ignored.
    pub unknown_type: Option<String>,
}

/// The typed list a `<list>` is: the one its literal `type` names (in
/// any letter case), else the one for the type its items share (`items`,
/// each item's author type: an element's, or what a reference names),
/// else a math list. Items of no shared type are `doenet-e0076`.
pub(crate) fn settled(written: Option<&str>, items: &[ComponentType]) -> Result<Settled> {
    let mut out = Settled {
        ty: ComponentType::MathList,
        case_warning: None,
        unknown_type: None,
    };
    if let Some(w) = written.map(str::trim) {
        match TYPES.iter().find(|(t, _)| t.eq_ignore_ascii_case(w)) {
            Some((t, ty)) => {
                if *t != w {
                    out.case_warning = Some((*t).to_string());
                }
                out.ty = ty.ok_or_else(|| Error::Unsupported(format!("a <list type=\"{t}\">")))?;
                return Ok(out);
            }
            None => out.unknown_type = Some(w.to_string()),
        }
    }
    if items.is_empty() {
        return Ok(out);
    }
    let entry = crate::components::types::join(items).ok_or_else(|| {
        let mut tags: Vec<&str> = items.iter().map(|t| t.tag()).collect();
        tags.dedup();
        Error::ListKindsMix(tags.join(", "))
    })?;
    out.ty = of_entry(entry)
        .ok_or_else(|| Error::Unsupported(format!("a <list> of <{}>s", entry.tag())))?;
    Ok(out)
}

/// The typed list whose entries are of type `entry`, or of a type it is
/// (an integer is a number).
fn of_entry(entry: ComponentType) -> Option<ComponentType> {
    crate::components::types::supertypes(entry)
        .into_iter()
        .find_map(|s| {
            TYPES.iter().find_map(|(_, ty)| {
                ty.filter(|ty| ty.type_decl() == crate::components::TypeDecl::ListOf(s))
            })
        })
}

#[cfg(test)]
#[path = "list.spec.rs"]
mod spec;
