//! `<module>`: a group whose `<moduleAttributes>` declare the attributes
//! a module, or a copy of it, may write, each the value of the component
//! of its name (ADR 0117).

use crate::components::define::*;

component! {
    /// `<module name="m"><moduleAttributes><text name="item">who?</text>
    /// </moduleAttributes><p>Hello $item!</p></module>`: a group, looked
    /// through as one is. An attribute it writes that names a component
    /// its `<moduleAttributes>` holds is that component's content instead
    /// of what the component wrote, on the module and on each `copy` or
    /// `copyWithState` of it (`<module copy="$m" item="plant"/>`); an
    /// `extend` of it shows the same module, and is given none (ADR 0117).
    tags: ["module"],
    flags: [container],
    roles: [Module],
    structure: Transparent,
    // A group's, which it is in the current core: whether what it holds
    // is shown separated by commas (LISTS-1.1, #5076).
    presentation { asList }
    planner: Props,
}

/// Whether `name` is one of `<module>`'s own attributes, which no
/// component its `<moduleAttributes>` declares takes: compared without
/// case, as one written in another case is the module's too (#4226).
pub(crate) fn own_attribute(name: &str) -> bool {
    const OWN: [&str; 11] = [
        "name",
        "hide",
        "disabled",
        "fixed",
        "fixLocation",
        "isResponse",
        "extend",
        "copy",
        "copyWithState",
        "rendered",
        "asList",
    ];
    OWN.iter().any(|own| own.eq_ignore_ascii_case(name))
}

/// `<moduleAttributes>`.
pub(crate) mod attributes {
    use crate::components::define::*;

    component! {
        /// `<moduleAttributes>`: the components that are a `<module>`'s
        /// attributes, each its default; not rendered, as the `<setup>` the
        /// current core makes of it is not (ADR 0117).
        tags: ["moduleAttributes"],
        flags: [container],
        renders: Never,
        roles: [ModuleAttributes],
        scored: Skip,
        planner: Props,
    }
}

/// The definition of `<moduleAttributes>`.
pub(crate) const ATTRIBUTES: crate::components::ComponentDef = attributes::DEFINITION;

#[cfg(all(test, feature = "testing"))]
#[path = "module.spec.rs"]
mod spec;
