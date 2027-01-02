//! What planning hands on to linking, sealing and sharing ([`Planned`]):
//! the reads it recorded, the given leaves copies share, and the extends
//! whose referent is in another template.

use crate::compile::*;

/// What planning makes for linking and sealing, beside the plans
/// themselves in the templates.
#[derive(Default)]
pub(in crate::compile) struct Planned {
    /// What copies share of their referents' given leaves.
    pub(in crate::compile) shares: Vec<Share>,
    /// By (template, element), which port holds each given leaf of an
    /// element planned by a `Plan` type's planner, by what gave it.
    pub(in crate::compile) given: HashMap<(TemplateId, ElemId), HashMap<GivenId, Port>>,
    /// Every read recorded, outlining's and planning's: an element whose
    /// plan read the type of what a reference names.
    pub(in crate::compile) reads: Vec<Read>,
    /// The extends whose referent is in another template.
    pub(in crate::compile) paths: Vec<PathExtend>,
    /// The echoes an element writes (ADR 0124, 0127), by its DAST node and
    /// the echo's row in `components::derived::DERIVED`: the hidden port
    /// holding what it writes. An echo it does not write is its extend's
    /// referent's, else the row's default, read where a reference names it.
    pub(in crate::compile) echoes: HashMap<(crate::dast::NodeId, u8), Port>,
    /// Those of each clone of a container copy, which is written nowhere:
    /// it holds what its original writes in ports of its own (COPIES-1.5).
    pub(in crate::compile) clone_echoes: HashMap<(TemplateId, ElemId, u8), Port>,
    /// Each echo row's default, as a value (a text's string id), for the
    /// rows the document reads.
    pub(in crate::compile) echo_defaults: HashMap<u8, f64>,
    /// The settings a bare reference to an input, which is its value, has as
    /// a component of the value's type (`$c[1].renderMode` of a collected
    /// `$mi`, #5038): each prop's default, for those the document reads.
    pub(in crate::compile) value_defaults: HashMap<(ComponentType, &'static str), f64>,
    /// The display settings containers write (INHERITANCE-1.5, #3214).
    pub(in crate::compile) container_settings: crate::document::ContainerSettings,
    /// The style values an element writes as a reference, by its DAST
    /// node: each setting's number (`style::setting_key`; a component's
    /// overrides, #3010, a style definition's values and a palette, #4203)
    /// and the hidden port holding the value. One written as literal text
    /// is read from the text.
    pub(in crate::compile) style_overrides: HashMap<crate::dast::NodeId, Vec<(u8, Port)>>,
    /// Those of each clone of a container copy, as [`Self::clone_echoes`].
    pub(in crate::compile) clone_overrides: HashMap<(TemplateId, ElemId), Vec<(u8, Port)>>,
}

/// A given leaf copy `e` shares with its referent: port `port` of the copy
/// is to alias the referent's port holding the leaf `id` gave. The referent
/// is an element of the same template, or reached by a path from `e`'s.
pub(in crate::compile) struct Share {
    pub(in crate::compile) t: TemplateId,
    pub(in crate::compile) e: ElemId,
    pub(in crate::compile) port: Port,
    pub(in crate::compile) referent: Referent,
    pub(in crate::compile) id: GivenId,
    /// Whether the port takes the referent's value when first built and
    /// goes its own way (a copy with state's, ADR 0056), rather than
    /// aliasing it.
    pub(in crate::compile) seed: bool,
}

/// What an extend names: an element of the copy's template, or a path to
/// one in another.
#[derive(Clone, Copy)]
pub(in crate::compile) enum Referent {
    Here(ElemId),
    Path(RefId, TemplateId, ElemId),
}

/// An extend whose referent is in another template: an element of template
/// `t` extending element `re` of template `rt` through reference `path`.
#[derive(Debug, Clone, Copy)]
pub(in crate::compile) struct PathExtend {
    pub(in crate::compile) t: TemplateId,
    pub(in crate::compile) path: RefId,
    pub(in crate::compile) rt: TemplateId,
    pub(in crate::compile) re: ElemId,
}
