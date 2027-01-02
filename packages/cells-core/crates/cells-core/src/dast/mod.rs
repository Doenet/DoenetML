//! A flat, columnar DAST. Nodes live in parallel arrays indexed by [`NodeId`];
//! every string (tag names, attribute names, text, reference path parts)
//! lives once in a shared [`StringTable`]. Two loaders fill the same
//! structure: [`Dast::from_json`] for the JSON emitted by `@doenet/parser`,
//! and [`Dast::from_binary`] for the compact binary wire format.
//!
//! Node 0 is a synthetic root element whose children are the document's
//! top-level nodes. Macros (`$a.b`) reuse the attribute range fields to index
//! the `path` array instead; each path part may carry `[index]` expressions
//! (`$r[3].p`, `$r[$i-2]`) whose value nodes live in `children` like any
//! other node list.

mod answer_lists;
mod answer_runs;
mod answer_values;
mod attrs;
mod award_strays;
mod binary;
mod bound_cases;
mod case_lists;
pub(crate) use case_lists::WholeCases;
pub(crate) mod choice_cases;
pub(crate) mod choice_repeats;
mod considered_lists;
mod copied_answers;
mod copied_awards;
mod curve_functions;
mod drawn_responses;
mod fixed_settings;
mod grouped_labels;
pub(crate) use fixed_settings::written_literally;
pub(crate) mod held_awards;
pub(crate) mod held_inputs;
mod indexed_options;
mod joined_refs;
mod json;
pub(crate) mod list_actions;
mod live_choices;
mod math_cases;
mod mixed_cases;
pub(crate) use math_cases::READS as MATH_READS;
mod no_case;
mod own_branch;
mod parse_errors;
mod point_lists;
mod shown_points;
mod wrapped_items;

pub use crate::limits::MAX_DAST_DEPTH;
pub use attrs::{AttrValue, LiteralAttrs};
pub use parse_errors::{ParseError, Severity};

use crate::fx::HashMap;

crate::index::index_type! {
    /// A node of the DAST: a position in its columns.
    pub struct NodeId;
}

crate::index::index_type! {
    /// An attribute of an element: a position in the DAST's attribute
    /// columns.
    pub struct AttrId;
}

crate::index::index_type! {
    /// A string: a position in a [`StringTable`]. A text cell holds one as
    /// its `f64` value.
    pub struct StrId;
}

impl StrId {
    /// As a text cell's value.
    pub fn to_value(self) -> f64 {
        self.get() as f64
    }

    /// A text cell's value as the string id it holds. The caller has
    /// checked that it is one (not NaN, in the table).
    pub fn from_value(v: f64) -> StrId {
        StrId::new(v as u32)
    }
}

/// The attributes that name the referent an element is made from (ADR
/// 0056), as [`Dast::attr_peek`] finds `extend`.
pub const EXTEND_ATTRS: [&str; 3] = ["extend", "copy", "copyWithState"];

/// Whether attribute `name` names an element's referent: a spelling of
/// `extend` ([`EXTEND_ATTRS`]).
pub fn is_extend_attr(name: &str) -> bool {
    EXTEND_ATTRS.iter().any(|x| x.eq_ignore_ascii_case(name))
}

/// Why an attribute's written value isn't one of its own
/// ([`Dast::take_out`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Rejected {
    /// A blank, written or read.
    Blank,
    /// No number, where it takes one.
    Number,
    /// A number below 0, where it takes a count.
    Negative,
    /// No letters, where it takes some.
    Letters,
    /// No type of a sequence.
    Type,
    /// No boolean, where it takes one.
    Boolean,
    /// Said by the attributes written beside it.
    Overspecified,
    /// Written with no value, where it takes a text or a list (#5065).
    NoValue,
    /// A boolean written as a condition of constants that mixes a number
    /// with true and false (`hide="not 1"`, VALUES-1.4, #5234).
    Mixed,
    /// One the compile found to read a value of another type than it takes
    /// (`hide="$n"`), or a list where it takes one value, told by the error
    /// it made ([`Dast::mixed`], #3311).
    TypeMix,
    /// An `extend` or a `copy` that evaluates a function at nothing
    /// (`copy="$$s"`, #5118).
    NoInputs,
}

/// What an element is made from its referent as (ADR 0056).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CopyKind {
    /// `extend`: linked to the referent, sharing its state.
    #[default]
    Extend,
    /// `copy`: the referent's DoenetML written again, sharing nothing.
    Copy,
    /// `copyWithState`: a copy that starts from the referent's state when
    /// it is made, and keeps its random choices.
    CopyWithState,
}

impl CopyKind {
    /// The kind attribute `name` makes, if it is a spelling of `extend`.
    pub fn of_attr(name: &str) -> Option<CopyKind> {
        [CopyKind::Extend, CopyKind::Copy, CopyKind::CopyWithState]
            .into_iter()
            .zip(EXTEND_ATTRS)
            .find(|(_, a)| a.eq_ignore_ascii_case(name))
            .map(|(k, _)| k)
    }

    /// Whether it cuts the link to the referent: a copy of either kind.
    pub fn unlinked(self) -> bool {
        self != CopyKind::Extend
    }

    /// The attribute that writes it.
    pub fn attr(self) -> &'static str {
        match self {
            CopyKind::Extend => "extend",
            CopyKind::Copy => "copy",
            CopyKind::CopyWithState => "copyWithState",
        }
    }
}

/// What a DAST node is: an element, text, a macro (`$ref`), or anything else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum NodeKind {
    /// An element: a tag with attributes and children.
    Element = 0,
    /// A run of text.
    Text = 1,
    /// A reference (`$a.b[k]`): its path parts and their indices.
    Macro = 2,
    /// Any other node the parser emits (a comment, say); it carries no string.
    Other = 3,
}

impl NodeKind {
    fn from_u8(b: u8) -> NodeKind {
        match b {
            0 => NodeKind::Element,
            1 => NodeKind::Text,
            2 => NodeKind::Macro,
            _ => NodeKind::Other,
        }
    }
}

/// Deduplicated strings: `bytes[offsets[i]..offsets[i+1]]` is string `i`.
///
/// The offsets rise from 0 to the end of `bytes` and fall on character
/// boundaries: the binary loader checks them ([`Dast::from_binary`]), and
/// [`StringTable::push`] keeps them so.
#[derive(Debug, Clone, Default)]
pub struct StringTable {
    /// Byte offset where each string starts, then the end of the last one.
    pub offsets: Vec<u32>,
    /// Every string, end to end.
    pub bytes: String,
}

impl StringTable {
    /// An empty table.
    pub fn new() -> Self {
        StringTable {
            offsets: vec![0],
            bytes: String::new(),
        }
    }

    /// The length of string `id`, in bytes.
    #[inline(always)]
    fn len_of(&self, id: StrId) -> usize {
        (self.offsets[id.index() + 1] - self.offsets[id.index()]) as usize
    }

    /// The number of strings.
    pub fn len(&self) -> usize {
        self.offsets.len() - 1
    }

    /// Whether the table holds no string.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// String `i`.
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn get(&self, i: StrId) -> &str {
        self.get_inline(i)
    }

    /// [`StringTable::get`], compiled into its caller in the wasm too: for
    /// the search of an element's attributes by name.
    #[inline(always)]
    fn get_inline(&self, i: StrId) -> &str {
        let (a, b) = (
            self.offsets[i.index()] as usize,
            self.offsets[i.index() + 1] as usize,
        );
        &self.bytes[a..b]
    }

    /// Append without deduplication.
    pub fn push(&mut self, s: &str) -> StrId {
        self.bytes.push_str(s);
        self.offsets.push(self.bytes.len() as u32);
        StrId::from_index(self.offsets.len() - 2)
    }

    /// The heap memory the table holds, in bytes.
    pub fn heap_bytes(&self) -> usize {
        self.offsets.capacity() * 4 + self.bytes.capacity()
    }
}

/// The parser's DAST in flat, columnar form: one row per node, the children and
/// attributes as ranges, and one string table.
#[derive(Debug, Clone, Default)]
pub struct Dast {
    /// Every string the tree names: tags, attribute names, text, path parts.
    pub strings: StringTable,
    kind: Vec<u8>,
    /// element: tag string; text: value string; macro/other: unused
    str_: Vec<StrId>,
    /// element: attribute range; macro: path range
    a_start: Vec<u32>,
    a_count: Vec<u32>,
    c_start: Vec<u32>,
    c_count: Vec<u32>,
    attr_name: Vec<StrId>,
    attr_c_start: Vec<u32>,
    attr_c_count: Vec<u32>,
    /// Per attribute, whether the core has looked it up by name.
    attr_read: ReadFlags,
    /// The tags with another's attributes too ([`Dast::has_attrs_of`]).
    attrs_of: AttrsOf,
    children: Vec<NodeId>,
    path: Vec<StrId>,
    /// Per path part: range into `idx_c_*` of its `[index]` expressions.
    path_i_start: Vec<u32>,
    path_i_count: Vec<u32>,
    /// Per index expression: range into `children` of its value nodes.
    idx_c_start: Vec<u32>,
    idx_c_count: Vec<u32>,
    /// What few documents have, apart, so the rest pay one pointer.
    rare: Option<Box<Rare>>,
    /// The references declared to be shown apart from the document
    /// ([`Dast::append_sites`]), their nodes written after every node of
    /// the document.
    sites: Vec<DastSite>,
    /// What of the tree is the document's, once sites are appended.
    document: Option<DocumentPart>,
    /// The host's source of each element ([`Dast::written`]). No part of
    /// the document, so none of its version hash, which a saved state is
    /// known by: it stands here, as `rare` changes the hash by being there.
    written: Option<Sources>,
}

/// The source of an element by its node, as the host has it: None for one
/// the author didn't write.
pub type WrittenAs = dyn Fn(u32) -> Option<String> + Send + Sync;

/// A host's [`WrittenAs`], shared.
#[derive(Clone)]
struct Sources(std::sync::Arc<WrittenAs>);

impl std::fmt::Debug for Sources {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Sources")
    }
}

/// What a DAST rarely has: written only when there is some.
#[derive(Debug, Clone, Default)]
struct Rare {
    /// The parser's error nodes, by node ([`ParseError`]).
    parse_errors: Vec<ParseError>,
    /// The `<evaluate>`s a function macro written with no parentheses
    /// (`$$s`) stands for, in node order ([`Dast::is_bare_call`]).
    bare_calls: Vec<NodeId>,
    /// The elements another document gave, each with that document's
    /// index in the parser's `sources` (1 or more), in node order: content
    /// an external reference loaded (`copy="doenet:…"`, NAMES-1.6). Empty
    /// for a document of one source.
    source_docs: Vec<(NodeId, u32)>,
    /// The DoenetML the content of an element that shows or edits it was
    /// written as ([`Dast::content_source`]), in node order.
    contents: Vec<(NodeId, StrId)>,
    /// The attributes written empty that are read as not written
    /// ([`Dast::hide_empty_values`]), each with its element, in node
    /// order: each stands just past its element's attributes.
    emptied: Vec<(NodeId, AttrId)>,
    /// The attributes whose written value isn't one of theirs, read as not
    /// written and standing as the emptied ones do ([`Dast::take_out`]),
    /// each with its element and why.
    rejected: Vec<(NodeId, AttrId, Rejected)>,
    /// The extends of a fraction input written as bound to it
    /// ([`Dast::write_fraction_input_extends`]), in node order.
    fraction_extends: Vec<NodeId>,
    /// The list inputs bound to the list of what a conditional shows, each
    /// with the reference to it ([`Dast::bind_to_lists_of_cases`]).
    bound_cases: Vec<(NodeId, NodeId)>,
    /// The errors at the attributes taken out as [`Rejected::TypeMix`].
    mixed: Vec<crate::compile::diagnostics::Diagnostic>,
    /// The nodes such an attribute, or a condition made `false`, was
    /// written with, each with its element.
    mixed_in: Vec<(NodeId, NodeId)>,
    /// The text nodes of the boolean attributes loading settled to `true`
    /// or `false`, each with what it was written as
    /// ([`Dast::settle_conditions`]).
    settled: Vec<(NodeId, StrId)>,
    /// The attributes the parser's external expansion writes for its own
    /// bookkeeping (`source-1:name`, `source:sequence`, NAMES-1.6), each
    /// with its element, in node order: taken out of what the element
    /// writes, as the emptied ones are, and read by nothing.
    bookkeeping: Vec<(NodeId, AttrId)>,
    /// The lists that read a collection every case names
    /// ([`Dast::append_case_lists`]).
    case_lists: Option<Box<case_lists::CaseLists>>,
    /// The lists made around conditionals among a list's items, each with
    /// what it holds ([`Dast::with_shown_items`]).
    shown_lists: Vec<(NodeId, NodeId)>,
    /// The choices written for repeats that give a choice input choices
    /// ([`Dast::write_choice_repeats`]).
    choice_copies: Option<Box<choice_repeats::ChoiceCopies>>,
    /// The `<boolean>`s made of boolean attributes written as expressions
    /// ([`Dast::write_conditions`]), each with its element, in node order.
    conditions: Vec<(NodeId, NodeId)>,
    /// The `true` texts given to the attributes written with no value
    /// ([`Dast::write_bare_true`]), in node order.
    bare_true: Vec<NodeId>,
}

/// The document's part of a tree with sites: how many nodes and macro path
/// parts it has, and its hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DocumentPart {
    nodes: usize,
    path: usize,
    hash: u64,
}

/// A reference declared at load to be shown where it would stand, apart
/// from the document (a core API `showReference`, ADR 0120): its macro,
/// and the macro of the path to the component it is written in, as if
/// its last child, or none for the document's root. Neither is a child of
/// any node, so the document is as it would be without it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DastSite {
    /// The reference: a macro node.
    pub reference: NodeId,
    /// The path to where it stands, as a macro node; `None` for the root.
    pub at: Option<NodeId>,
}

crate::index::index_type! {
    /// Position of one part of a macro path in the `path` arrays.
    pub struct PathPart;
}

impl Dast {
    /// The synthetic root element, whose children are the document's top-level
    /// nodes.
    pub const ROOT: NodeId = NodeId::new(0);

    /// A hash of the whole tree, equal for equal trees. Not a cryptographic
    /// hash. A tree with sites ([`Dast::append_sites`]) has the hash of the
    /// document alone, so a saved state is the document's either way.
    pub fn version_hash(&self) -> u64 {
        match self.document {
            Some(part) => part.hash,
            None => self.hash_all(),
        }
    }

    /// The references declared to be shown apart from the document.
    pub fn sites(&self) -> &[DastSite] {
        &self.sites
    }

    /// Have child `old` of element `n` be `new`.
    fn replace_child(&mut self, n: NodeId, old: NodeId, new: NodeId) {
        let at = self.c_start[n.index()] as usize;
        let kids = &mut self.children[at..at + self.c_count[n.index()] as usize];
        if let Some(k) = kids.iter_mut().find(|k| **k == old) {
            *k = new;
        }
    }

    /// Take child `kid` out of element `n`.
    fn remove_child(&mut self, n: NodeId, kid: NodeId) {
        let at = self.c_start[n.index()] as usize;
        let kids = &mut self.children[at..at + self.c_count[n.index()] as usize];
        if let Some(k) = kids.iter().position(|&k| k == kid) {
            kids[k..].rotate_left(1);
            self.c_count[n.index()] -= 1;
        }
    }

    /// The site node `n` is of, by its place in [`Dast::sites`]: each
    /// site's nodes follow the one before's.
    pub fn site_of_node(&self, n: NodeId) -> Option<usize> {
        if !self.is_site_node(n) || self.is_case_list_node(n) || self.shown_list_item(n).is_some() {
            return None;
        }
        self.sites
            .iter()
            .position(|s| n.index() <= s.at.map_or(s.reference, |a| a.max(s.reference)).index())
    }

    /// Whether `n` is a node of a site, not of the document.
    pub fn is_site_node(&self, n: NodeId) -> bool {
        self.document.is_some_and(|part| n.index() >= part.nodes) && self.original(n) == n
    }

    /// Append `sites`, each its reference and the path to where it stands
    /// (`None` for the root), each a DAST macro node as `@doenet/parser`
    /// writes one in JSON. Their nodes and strings come after the
    /// document's, so no node of the document moves, and the version hash
    /// stays the document's.
    pub fn append_sites(&mut self, sites: &[(String, Option<String>)]) -> crate::Result<()> {
        if sites.is_empty() {
            return Ok(());
        }
        if self.document.is_none() {
            self.document = Some(DocumentPart {
                nodes: self.len(),
                path: self.path.len(),
                hash: self.hash_all(),
            });
        }
        let mut b = DastWriter::resume(std::mem::take(self));
        let mut out = Vec::with_capacity(sites.len());
        let mut failed = None;
        for (reference, at) in sites {
            let one = |b: &mut DastWriter, json: &str| -> crate::Result<NodeId> {
                let kids = json::parse_node(b, json)?;
                match kids.as_slice() {
                    [n] if b.dast.kind(*n) == NodeKind::Macro => Ok(*n),
                    _ => Err(crate::Error::Unsupported(
                        "a reference site that is not one reference".into(),
                    )),
                }
            };
            let r = one(&mut b, reference).and_then(|reference| {
                let at = at.as_deref().map(|a| one(&mut b, a)).transpose()?;
                Ok(DastSite { reference, at })
            });
            match r {
                Ok(site) => out.push(site),
                Err(e) => {
                    failed = Some(e);
                    break;
                }
            }
        }
        *self = b.dast;
        self.sites.extend(out);
        failed.map_or(Ok(()), Err)
    }

    fn hash_all(&self) -> u64 {
        fn words(h: u64, xs: impl ExactSizeIterator<Item = u32>) -> u64 {
            let n = xs.len();
            let h = xs.fold(h, |h, x| {
                (h ^ x as u64)
                    .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                    .rotate_left(29)
            });
            (h ^ n as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9)
        }
        let mut h = self
            .strings
            .bytes
            .as_bytes()
            .chunks(8)
            .fold(0x5eed_d457_0000_0017, |h, c| {
                let mut w = [0u8; 8];
                w[..c.len()].copy_from_slice(c);
                (h ^ u64::from_le_bytes(w))
                    .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                    .rotate_left(29)
            });
        h = words(h, self.strings.offsets.iter().copied());
        h = words(h, self.kind.iter().map(|&k| k as u32));
        h = words(h, StrId::u32s(&self.str_));
        for xs in [&self.a_start, &self.a_count, &self.c_start, &self.c_count] {
            h = words(h, xs.iter().copied());
        }
        h = words(h, StrId::u32s(&self.attr_name));
        for xs in [&self.attr_c_start, &self.attr_c_count] {
            h = words(h, xs.iter().copied());
        }
        h = words(h, NodeId::u32s(&self.children));
        h = words(h, StrId::u32s(&self.path));
        for xs in [
            &self.path_i_start,
            &self.path_i_count,
            &self.idx_c_start,
            &self.idx_c_count,
        ] {
            h = words(h, xs.iter().copied());
        }
        for &(n, s) in self.contents() {
            h = words(h, [n.index() as u32, s.index() as u32].into_iter());
        }
        if let Some(r) = &self.rare {
            h = words(h, r.bare_calls.iter().map(|n| n.index() as u32));
        }
        // What the parser's error nodes say is part of the source.
        for e in self.parse_errors() {
            let text = format!("{:?}", e);
            h = words(
                h,
                text.bytes().map(u32::from).collect::<Vec<_>>().into_iter(),
            );
        }
        h
    }

    /// The number of nodes, the root included.
    pub fn len(&self) -> usize {
        self.kind.len()
    }

    /// Whether the tree has no node, not even the root.
    pub fn is_empty(&self) -> bool {
        self.kind.is_empty()
    }

    // The readers of a node marked `inline(never)` for the wasm are called
    // from hundreds of places each, with their bounds checks: compiled into
    // every one they were 2% of the wasm, which a page downloads and
    // compiles before its first load. Natively they stay inlined.

    /// What node `n` is.
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn kind(&self, n: NodeId) -> NodeKind {
        self.kind_inline(n)
    }

    /// [`Dast::kind`], compiled into its caller in the wasm too: for the
    /// scans of every node and for `attr_peek`, which a load spends 4% of
    /// its time calling it from.
    #[inline(always)]
    fn kind_inline(&self, n: NodeId) -> NodeKind {
        NodeKind::from_u8(self.kind[n.index()])
    }

    /// Tag of an element or value of a text node.
    #[inline]
    pub fn str(&self, n: NodeId) -> &str {
        self.strings.get(self.str_[n.index()])
    }

    /// [`Dast::str`] as its string id.
    #[inline]
    pub fn str_id(&self, n: NodeId) -> StrId {
        self.str_[n.index()]
    }

    /// The children of node `n`, in source order.
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn children(&self, n: NodeId) -> &[NodeId] {
        let (s, c) = (
            self.c_start[n.index()] as usize,
            self.c_count[n.index()] as usize,
        );
        &self.children[s..s + c]
    }

    /// The attributes of element `n`, in source order; none for any other
    /// node (a macro's span of the same columns is its path parts).
    pub fn attrs(
        &self,
        n: NodeId,
    ) -> impl DoubleEndedIterator<Item = AttrId> + ExactSizeIterator + Clone + use<> {
        let count = if self.kind(n) == NodeKind::Element {
            self.a_count[n.index()]
        } else {
            0
        };
        AttrId::span(self.a_start[n.index()], count)
    }

    /// Whether any element writes attribute `name`; DoenetML attribute
    /// names ignore case. Records no read.
    pub fn writes_attr(&self, name: &str) -> bool {
        self.attr_name.iter().any(|&s| self.is_named(s, name))
    }

    /// Whether node `n` writes a `styleNumber` that counts: a reference, or
    /// a number, which a 0 is only where `zero` says so (INHERITANCE-1.5).
    pub(crate) fn writes_style_number(&self, n: NodeId, zero: bool) -> bool {
        self.attr_peek(n, "styleNumber").is_some_and(|a| {
            let nodes = self.attr_children(a);
            if nodes.iter().any(|&k| self.kind(k) != NodeKind::Text) {
                return true;
            }
            let text: String = nodes.iter().map(|&k| self.str(k)).collect();
            (text.trim().parse::<f64>()).is_ok_and(|v| v.is_finite() && (zero || v != 0.0))
        })
    }

    /// The name of attribute `a`, as written.
    #[inline]
    pub fn attr_name(&self, a: AttrId) -> &str {
        self.strings.get(self.attr_name[a.index()])
    }

    /// [`Dast::attr_name`] as its string id.
    #[inline]
    pub fn attr_name_id(&self, a: AttrId) -> StrId {
        self.attr_name[a.index()]
    }

    /// Whether node `n` is in what element `o` writes: its content, its
    /// attributes or an index of a reference there.
    pub(crate) fn holds(&self, o: NodeId, n: NodeId) -> bool {
        let mut todo = vec![o];
        while let Some(at) = todo.pop() {
            if at == n {
                return true;
            }
            match self.kind(at) {
                NodeKind::Element => {
                    todo.extend(self.children(at));
                    for a in self.attrs(at) {
                        todo.extend(self.attr_children(a));
                    }
                }
                NodeKind::Macro => {
                    for part in self.macro_parts(at) {
                        for index in self.part_indices(part) {
                            todo.extend(index);
                        }
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// The value of attribute `a`: its text and macro nodes.
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn attr_children(&self, a: AttrId) -> &[NodeId] {
        let (s, c) = (
            self.attr_c_start[a.index()] as usize,
            self.attr_c_count[a.index()] as usize,
        );
        &self.children[s..s + c]
    }

    /// An attribute by name; DoenetML attribute names ignore case. A hit
    /// is recorded as read.
    pub fn attr(&self, n: NodeId, name: &str) -> Option<AttrId> {
        let a = self.attr_peek(n, name)?;
        self.attr_read.mark(a.index());
        Some(a)
    }

    /// Whether element `n` says it holds a list (`<mathInput list>`), by its
    /// own `list`: None where it has none, and off only where it is written
    /// `false`. What an input that extends another holds is the compile's
    /// question (`input_holds_a_list`).
    pub(crate) fn says_list(&self, n: NodeId) -> Option<bool> {
        let value = self.attr_children(self.attr_peek(n, "list")?);
        let off = |k: NodeId| self.str(k).trim().eq_ignore_ascii_case("false");
        Some(!matches!(value, &[k] if self.kind(k) == NodeKind::Text && off(k)))
    }

    /// `attr` that records no read: for what looks at the source without
    /// giving the attribute a meaning. A renamed attribute is found by
    /// its old name too, the new one first ([`RENAMED_ATTRS`]). `extend` finds the attribute an
    /// element is made from by any of its spellings ([`EXTEND_ATTRS`]):
    /// `copy` and `copyWithState` are extends of their own kinds (ADR 0056).
    /// A component the core made (`n` none) writes no attribute.
    pub fn attr_peek(&self, n: NodeId, name: &str) -> Option<AttrId> {
        if n == NodeId::NONE || self.kind_inline(n) != NodeKind::Element {
            return None;
        }
        // Asked of each element for many names, so over the names at once,
        // and first whether there are any: most elements write none.
        let start = self.a_start[n.index()];
        let names = &self.attr_name[start as usize..][..self.a_count[n.index()] as usize];
        if names.is_empty() {
            return None;
        }
        // Few names have another spelling, and their lengths say which can.
        let at = if OTHER_SPELLINGS >> name.len().min(63) & 1 == 0 {
            self.named_among(names, name)
        } else if name.eq_ignore_ascii_case("extend") {
            names
                .iter()
                .position(|&s| is_extend_attr(self.strings.get(s)))
        } else if let Some(&(new, old)) = renamed(name) {
            self.named_among(names, new)
                .or_else(|| self.named_among(names, old))
        } else {
            self.named_among(names, name)
        };
        match at {
            Some(at) => {
                let at = self.in_its_own_case(n, names, at);
                Some(AttrId::from_index(start as usize + at))
            }
            None if name == "name" || is_extend_attr(name) => None,
            None => self.attr_peek(self.attrs_of.get(n)?, name),
        }
    }

    /// Have element `n`, a copy or an extend (so it writes an attribute),
    /// have the attributes of element `of` that it doesn't write, but its
    /// name and what it is made from: what a case or an option names, whose
    /// contents the tag holds (#5918). Settled while outlining, once names
    /// resolve.
    pub(crate) fn has_attrs_of(&self, n: NodeId, of: NodeId) {
        self.attrs_of.set(n, of);
    }

    /// The attributes element `n` has of another's
    /// ([`Dast::has_attrs_of`]).
    pub(crate) fn attrs_had(&self, n: NodeId) -> impl Iterator<Item = AttrId> + '_ {
        let of = self.attrs_of.get(n);
        (of.into_iter().flat_map(|of| self.attrs(of)))
            .filter(move |&a| self.attr_peek(n, self.attr_name(a)) == Some(a))
    }

    /// Of the attributes of `n`, its `names`, that are `names[at]` but for
    /// case, the one written as the language spells it, which the element
    /// takes wherever it is written (DIAGNOSTICS-2.8); `at`, the first,
    /// where none is.
    fn in_its_own_case(&self, n: NodeId, names: &[StrId], at: usize) -> usize {
        let name = self.strings.get(names[at]);
        let again = |&i: &usize| self.is_named(names[i], name);
        if !(at + 1..names.len()).any(|i| again(&i)) {
            return at;
        }
        (at..names.len())
            .filter(again)
            .find(|&i| self.is_as_spelled(n, self.strings.get(names[i])))
            .unwrap_or(at)
    }

    /// Whether `written` is an attribute of element `n` in the language's
    /// own case.
    fn is_as_spelled(&self, n: NodeId, written: &str) -> bool {
        EXTEND_ATTRS.contains(&written)
            || crate::compile::language_attributes(self.str(n))
                .is_some_and(|known| known.iter().any(|k| k == written))
    }

    /// Whether node `m` is directly in the value of an element's `copy`
    /// attribute, the one [`attr_peek`](Self::attr_peek) finds. Asked of
    /// each reference of a document, over all its elements: so an
    /// attribute's name is read only once `m` is in its value.
    #[inline(never)]
    pub(crate) fn in_copy_attribute(&self, m: NodeId) -> bool {
        self.elements().any(|n| {
            self.attrs(n).any(|a| {
                let start = self.attr_c_start[a.index()] as usize;
                let count = self.attr_c_count[a.index()] as usize;
                self.children[start..start + count].contains(&m)
                    && self.attr_peek(n, "copy") == Some(a)
            })
        })
    }

    /// Where among `names` the first is `name`, ignoring case.
    fn named_among(&self, names: &[StrId], name: &str) -> Option<usize> {
        for (i, &s) in names.iter().enumerate() {
            if self.is_named(s, name) {
                return Some(i);
            }
        }
        None
    }

    /// Whether string `id` is `name`, ignoring case. The lengths are
    /// compared first, which settles most without reading the string.
    #[inline(always)]
    pub(crate) fn is_named(&self, id: StrId, name: &str) -> bool {
        self.strings.len_of(id) == name.len()
            && self.strings.get_inline(id).eq_ignore_ascii_case(name)
    }

    /// What element `n` is made from its referent as (ADR 0056): an
    /// extend, a copy or a copy with state; `None` when it names no
    /// referent. Records no read.
    pub fn copy_kind(&self, n: NodeId) -> Option<CopyKind> {
        let a = self.attr_peek(n, "extend")?;
        Some(CopyKind::of_attr(self.attr_name(a)).expect("an extend spelling"))
    }

    /// Whether `n`, in a `<curve>`'s children, is a `<function>` of its own,
    /// which the curve reads as a reference to it: one with a name, for
    /// references to it, or that extends another (#5263, #5539).
    pub(crate) fn is_function_apart(&self, n: NodeId) -> bool {
        self.kind(n) == NodeKind::Element
            && self.str(n) == "function"
            && (self.attr_peek(n, "name").is_some() || self.copy_kind(n).is_some())
    }

    /// How many of the spellings of `extend` element `n` writes: more than
    /// one is an error.
    ///
    /// One in another case beside the same in its own (`copy="$m"
    /// Copy="$n"`) is no attribute of the element (DIAGNOSTICS-2.8).
    pub fn extend_attr_count(&self, n: NodeId) -> usize {
        EXTEND_ATTRS
            .iter()
            .filter(|x| {
                self.attrs(n)
                    .any(|a| self.attr_name(a).eq_ignore_ascii_case(x))
            })
            .count()
    }

    /// Whether `attr` has looked attribute `a` up since the tree was made:
    /// some part of the core read it. Listing a node's attributes is not a
    /// read.
    pub fn attr_read(&self, a: AttrId) -> bool {
        self.attr_read.get(a.index())
    }

    /// Whether every reference (`$a.b`) names a path of at least one
    /// part, as the parser writes every one: an error naming the first
    /// that does not. What reads a reference reads its first part, so
    /// bytes from outside the core are checked once, at load.
    pub fn check_references(&self) -> crate::Result<()> {
        let empty = (0..self.len())
            .map(NodeId::from_index)
            .find(|&n| self.kind_inline(n) == NodeKind::Macro && self.macro_path(n).is_empty());
        match empty {
            Some(n) => Err(crate::Error::WireFormat(format!(
                "reference node {} has an empty path",
                n.index()
            ))),
            None => Ok(()),
        }
    }

    /// Whether `n` is a reference written in the source: a node, and a
    /// macro. One the compiler made has no node.
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn is_macro(&self, n: NodeId) -> bool {
        n != NodeId::NONE && self.kind_inline(n) == NodeKind::Macro
    }

    /// Path parts of a macro node, as string ids.
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn macro_path(&self, n: NodeId) -> &[StrId] {
        // An element written where a value is read stands where a macro
        // would (ADR 0113): it has no path. Nor has a reference the
        // compiler made, of no node.
        if !self.is_macro(n) {
            return &[];
        }
        let (s, c) = (
            self.a_start[n.index()] as usize,
            self.a_count[n.index()] as usize,
        );
        &self.path[s..s + c]
    }

    /// Positions of a macro's path parts.
    #[inline]
    pub fn macro_parts(
        &self,
        n: NodeId,
    ) -> impl DoubleEndedIterator<Item = PathPart> + ExactSizeIterator + Clone + use<> {
        if !self.is_macro(n) {
            return PathPart::span(0, 0);
        }
        PathPart::span(self.a_start[n.index()], self.a_count[n.index()])
    }

    /// The `[index]` expressions of one path part, each as its value nodes
    /// (`$r[3]` gives one index holding a text node; `$r[$i-2]` gives one
    /// index holding a macro and a text node).
    pub fn part_indices(&self, part: PathPart) -> impl Iterator<Item = &[NodeId]> + '_ {
        let (s, c) = (
            self.path_i_start[part.index()] as usize,
            self.path_i_count[part.index()] as usize,
        );
        (s..s + c).map(move |i| {
            let (cs, cc) = (self.idx_c_start[i] as usize, self.idx_c_count[i] as usize);
            &self.children[cs..cs + cc]
        })
    }

    /// Whether any part of the macro path carries an index.
    pub fn macro_has_index(&self, n: NodeId) -> bool {
        self.macro_parts(n)
            .any(|p| self.path_i_count[p.index()] > 0)
    }

    /// Whether macro `n`'s last path part carries an index (`$s[1]`, not
    /// `$o[2].s`): it names one entry of what the path reaches.
    pub fn macro_ends_in_index(&self, n: NodeId) -> bool {
        self.macro_parts(n)
            .next_back()
            .is_some_and(|p| self.path_i_count[p.index()] > 0)
    }

    /// Whether a part of any macro's path is `name`, ignoring case
    /// (`$P.fixed` has the part `fixed`): what the source may reference,
    /// told coarsely. A site's reference is not the source's, so it plans
    /// nothing of the document.
    pub fn mentions_part(&self, name: &str) -> bool {
        let end = self.document.map_or(self.path.len(), |part| part.path);
        self.path[..end].iter().any(|&p| self.is_named(p, name))
    }

    /// [`Self::mentions_part`], a site's reference too: for a part whose
    /// value is planned only where a reference may read it, and whose
    /// planning changes nothing the document shows or saves (`anchor`).
    pub fn mentions_part_or_site(&self, name: &str) -> bool {
        self.path.iter().any(|&p| self.is_named(p, name))
    }

    /// A macro's path parts joined by `.`, without the `$` or indices: for
    /// messages. An element written where a value is read (ADR 0113) is
    /// shown as its tag, `<boolean>`.
    pub fn macro_display(&self, n: NodeId) -> String {
        if n != NodeId::NONE && self.kind(n) == NodeKind::Element {
            return format!("<{}>", self.str(n));
        }
        self.macro_path(n)
            .iter()
            .map(|&p| self.strings.get(p))
            .collect::<Vec<_>>()
            .join(".")
    }

    /// A macro as written, without the `$`: its path parts joined by
    /// `.`, each with its indices (`l[0]`, `r[$i].x`), for messages.
    pub fn macro_written(&self, n: NodeId) -> String {
        let mut out = String::new();
        // Without the response `write_answer_values` names after it.
        let written = self.macro_path(n).len() - usize::from(self.is_answer_value(n));
        for (k, (&name, part)) in self
            .macro_path(n)
            .iter()
            .zip(self.macro_parts(n))
            .take(written)
            .enumerate()
        {
            if k > 0 {
                out.push('.');
            }
            out.push_str(self.strings.get(name));
            for index in self.part_indices(part) {
                out.push('[');
                for &c in index {
                    match self.kind(c) {
                        NodeKind::Macro => {
                            out.push('$');
                            out.push_str(&self.macro_written(c));
                        }
                        _ => out.push_str(self.written_text(c)),
                    }
                }
                out.push(']');
            }
        }
        out
    }

    /// The DoenetML the content of element `n`, one whose content is
    /// source and not components (a `<codeEditor>`'s, a
    /// `<displayDoenetML>`'s), was written as: from its first child's
    /// start to its last one's end, as the current core's
    /// `childrenPosition` reads it, invalid markup and comments included.
    /// None where the parser's sources aren't at hand, as in a DAST sent
    /// without positions.
    pub(crate) fn content_source(&self, n: NodeId) -> Option<&str> {
        let contents = self.contents();
        let i = contents.binary_search_by_key(&n, |&(m, _)| m).ok()?;
        Some(self.strings.get(contents[i].1))
    }

    /// Reads the source of each element from `written`, the host's.
    pub(crate) fn read_written_from(&mut self, written: std::sync::Arc<WrittenAs>) {
        self.written = Some(Sources(written));
    }

    /// The source element `n` was written as, where the host has it.
    pub(crate) fn written(&self, n: NodeId) -> Option<String> {
        let sources = self.written.as_ref()?;
        (sources.0)(n.index() as u32)
    }

    /// The elements whose content's source is at hand, each with it.
    fn contents(&self) -> &[(NodeId, StrId)] {
        self.rare.as_ref().map_or(&[], |r| &r.contents)
    }

    // inputs-ode group
    /// `nodes` written back as DoenetML (a `<codeEditor>`'s content whose
    /// source isn't at hand, [`Dast::content_source`]; ADR 0118): elements with their attributes, text with `&` and `<`
    /// escaped, references as written. The tree keeps no source, so this
    /// is a spelling of it, not the text the author typed: an element with
    /// no children is written `<tag/>`, an attribute's value in double
    /// quotes, a comment not at all.
    pub(crate) fn source(&self, nodes: &[NodeId]) -> String {
        let mut out = String::new();
        self.write_source(nodes, &mut out);
        out
    }

    fn write_source(&self, nodes: &[NodeId], out: &mut String) {
        let escape = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;");
        for &n in nodes {
            match self.kind(n) {
                NodeKind::Text => {
                    out.push_str(&escape(self.strings.get(self.written_id(n))));
                }
                NodeKind::Macro => {
                    out.push('$');
                    out.push_str(&self.macro_written(n));
                }
                NodeKind::Element => {
                    let tag = self.str(n);
                    out.push('<');
                    out.push_str(tag);
                    // Those read as not written are written too, after the
                    // others.
                    let hidden = (self.emptied().iter().copied())
                        .chain(self.rejected().iter().map(|&(m, a, _)| (m, a)))
                        .filter(|&(m, _)| m == n)
                        .map(|(_, a)| a);
                    for a in self.attrs(n).chain(hidden) {
                        out.push(' ');
                        out.push_str(self.attr_name(a));
                        let value = self.attr_children(a);
                        if !value.is_empty() {
                            let mut v = String::new();
                            self.write_source(value, &mut v);
                            out.push_str("=\"");
                            out.push_str(&v.replace('"', "&quot;"));
                            out.push('"');
                        }
                    }
                    let children = self.children(n);
                    if children.is_empty() {
                        out.push_str("/>");
                    } else {
                        out.push('>');
                        self.write_source(children, out);
                        out.push_str("</");
                        out.push_str(tag);
                        out.push('>');
                    }
                }
                NodeKind::Other => {}
            }
        }
    }

    /// Reference `n` as written, with its `$`: a function macro's with
    /// both and its arguments (`$$f(2)`).
    pub(crate) fn reference_written(&self, n: NodeId) -> String {
        let path = self.macro_written(n);
        let Some(input) = self.function_macro_input(n) else {
            return format!("${path}");
        };
        let mut args = String::new();
        for &c in input {
            let one = self.source(&[c]);
            if args.ends_with(',') && !one.starts_with(' ') {
                args.push(' ');
            }
            args.push_str(&one);
        }
        format!("$${path}({args})")
    }

    /// The arguments of the function macro (`$$f(2)`) reference `n` is of,
    /// a comma between two; None for any other reference. The loaders
    /// write a function macro as the `<evaluate>` it stands for, with its
    /// arguments before its reference, then the commas and the element;
    /// a written `<evaluate function="$f" input="2"/>` has its `input`
    /// after it.
    fn function_macro_input(&self, n: NodeId) -> Option<&[NodeId]> {
        let e = (n.index() + 1..self.len())
            .map(NodeId::from_index)
            .find(|&k| self.kind(k) != NodeKind::Text)?;
        if self.kind(e) != NodeKind::Element || self.str(e) != "evaluate" {
            return None;
        }
        let mut attrs = self.attrs(e);
        let (function, input) = (attrs.next()?, attrs.next()?);
        let read = self.attr_children(input);
        (self.attr_children(function) == [n] && read.first()?.index() < n.index()).then_some(read)
    }

    /// Whether element `n` is the `<evaluate>` a function macro written
    /// with no parentheses stands for (`$$s`, not `$$s(2)` nor `$$s()`):
    /// one that evaluates nothing (#5118). The binary wire format doesn't
    /// carry it: the encoder refuses such a DAST, as one with a parser
    /// error, for JSON to be sent.
    pub(crate) fn is_bare_call(&self, n: NodeId) -> bool {
        self.rare
            .as_ref()
            .is_some_and(|r| r.bare_calls.binary_search(&n).is_ok())
    }

    /// The function macro element `n` stands for as written (`$$s`), one
    /// [`Dast::is_bare_call`].
    pub(crate) fn bare_call_written(&self, n: NodeId) -> String {
        let function = self.attr_peek(n, "function");
        let m = function.and_then(|a| self.attr_children(a).first());
        format!("$${}", m.map_or(String::new(), |&m| self.macro_written(m)))
    }

    /// What the function macro element `n` stands for calls and what it gives
    /// it, as written (`$$f` and `1, 2` of `$$f(1, 2)`); None for an
    /// `<evaluate>` written as a tag.
    pub(crate) fn call_written(&self, n: NodeId) -> Option<[String; 2]> {
        let input = || Some(self.source(self.attr_children(self.attr_peek(n, "input")?)));
        (self.is_from_function_macro(n))
            .then(|| [self.bare_call_written(n), input().unwrap_or_default()])
    }

    /// Whether macro `m` is the function of a function macro written with
    /// no parentheses (`$$s`, [`Dast::is_bare_call`]): it names nothing,
    /// as its `<evaluate>` is the error.
    pub(crate) fn is_bare_call_function(&self, m: NodeId) -> bool {
        if self.rare.as_ref().is_none_or(|r| r.bare_calls.is_empty()) {
            return false;
        }
        (m.index() + 1..self.len())
            .map(NodeId::from_index)
            .find(|&k| self.kind(k) != NodeKind::Text)
            .is_some_and(|e| {
                self.is_bare_call(e)
                    && self
                        .attr_peek(e, "function")
                        .is_some_and(|a| self.attr_children(a) == [m])
            })
    }

    /// Whether node `n` is the function of a function macro (`$$f(2)`).
    pub(crate) fn is_function_macro(&self, n: NodeId) -> bool {
        self.kind(n) == NodeKind::Macro && self.function_macro_input(n).is_some()
    }

    /// Whether element `ev` is an `<evaluate>` a function macro (`$$f(2)`)
    /// stands for, its `input` the arguments between commas alone.
    pub(crate) fn is_from_function_macro(&self, ev: NodeId) -> bool {
        self.attr_peek(ev, "function")
            .and_then(|a| self.attr_children(a).first())
            .is_some_and(|&m| self.is_function_macro(m))
            || self.is_empty_call(ev)
    }

    /// Whether element `ev` is the `<evaluate>` of a function macro with
    /// nothing between its parentheses (`$$f()`), whose `input` loading took
    /// out. The tree has `<evaluate function="$f" input/>` the same, which
    /// the source tells apart where the host has it.
    fn is_empty_call(&self, ev: NodeId) -> bool {
        self.str(ev) == "evaluate"
            && (self.rejected().iter()).any(|&(n, a, why)| {
                n == ev && why == Rejected::NoValue && self.attr_name(a) == "input"
            })
            && self.written(ev).is_none_or(|s| !s.starts_with('<'))
    }

    /// `nodes`, what a parameter or a `<number>` holds, as the author wrote
    /// them: [`Dast::source`], a function macro's `<evaluate>` as the macro
    /// (`$$f($a)`), and text as it is, unescaped.
    pub(crate) fn content_written(&self, nodes: &[NodeId]) -> String {
        let one = |&n: &NodeId| match self.kind(n) {
            NodeKind::Text => self.str(n).to_string(),
            NodeKind::Element if self.is_from_function_macro(n) => {
                let function = self.attr_peek(n, "function");
                let m = function.and_then(|a| self.attr_children(a).first());
                m.map(|&m| self.reference_written(m)).unwrap_or_default()
            }
            _ => self.source(&[n]),
        };
        let text: String = nodes.iter().map(one).collect();
        text.trim().to_string()
    }

    /// The heap memory the tree holds, in bytes.
    pub fn heap_bytes(&self) -> usize {
        self.strings.heap_bytes()
            + self.kind.capacity()
            + 4 * (self.str_.capacity()
                + self.a_start.capacity()
                + self.a_count.capacity()
                + self.c_start.capacity()
                + self.c_count.capacity()
                + self.attr_name.capacity()
                + self.attr_c_start.capacity()
                + self.attr_c_count.capacity()
                + self.children.capacity()
                + self.path.capacity()
                + self.path_i_start.capacity()
                + self.path_i_count.capacity()
                + self.idx_c_start.capacity()
                + self.idx_c_count.capacity())
            + self.attr_read.heap_bytes()
            + self.rare.as_ref().map_or(0, |r| {
                8 * (r.source_docs.capacity() + r.contents.capacity())
            })
    }

    /// The source document element `n` came from: 0 for the document
    /// itself, else the index of the document an external reference
    /// loaded (NAMES-1.6).
    pub fn source_doc(&self, n: NodeId) -> u32 {
        let docs = self.source_docs();
        match docs.binary_search_by_key(&n, |&(m, _)| m) {
            Ok(i) => docs[i].1,
            Err(_) => 0,
        }
    }

    /// Whether any element came from another document.
    pub fn has_source_docs(&self) -> bool {
        !self.source_docs().is_empty()
    }

    /// The elements another document gave, with its index, in node order.
    pub fn source_docs(&self) -> &[(NodeId, u32)] {
        self.rare.as_ref().map_or(&[], |r| &r.source_docs)
    }

    /// The attributes written empty that the core reads as not written,
    /// each with its element (DIAGNOSTICS-2.8): no reader sees them, and
    /// the lint warns at each.
    pub fn emptied(&self) -> &[(NodeId, AttrId)] {
        self.rare.as_ref().map_or(&[], |r| &r.emptied)
    }

    /// The attributes whose written value isn't one of theirs, which the
    /// core reads as not written, each with its element and why
    /// (DIAGNOSTICS-2.8): no reader sees them, and the lint gives an error
    /// at each.
    pub(crate) fn rejected(&self) -> &[(NodeId, AttrId, Rejected)] {
        self.rare.as_ref().map_or(&[], |r| &r.rejected)
    }

    /// Takes attribute `a` out of what element `n` writes: it moves past
    /// the element's others, which keep their order, and is listed in
    /// [`Dast::rejected`], or in [`Dast::emptied`] for a blank. As the
    /// document loads, before anything reads it.
    pub(crate) fn take_out(&mut self, n: NodeId, a: AttrId, why: Rejected) {
        let at = (n, self.move_past(n, a));
        let rare = self.rare_mut();
        match why {
            Rejected::Blank => rare.emptied.push(at),
            _ => rare.rejected.push((at.0, at.1, why)),
        }
    }

    /// Takes out each attribute that holds a type mix, by the errors `found`
    /// at its references, where it is one then read as not written
    /// ([`crate::components::attr_unwritten_by_a_mix`]); a condition that
    /// holds one is made `false`, so its case isn't shown (DIAGNOSTICS-2.8).
    /// Every finding at a reference in such an attribute is kept
    /// ([`Dast::mixed`]). Whether there is any.
    pub(crate) fn take_out_mixed(
        &mut self,
        found: &[crate::compile::diagnostics::Diagnostic],
    ) -> bool {
        let within = |value: &[NodeId], d: &crate::compile::diagnostics::Diagnostic| {
            d.node
                .is_some_and(|m| self.is_macro(m) && value.contains(&m))
        };
        let mixes: Vec<_> = (found.iter())
            .filter(|d| matches!(d.code, "doenet-w0203" | "cells-list-never-equal"))
            .filter(|d| d.node.is_some_and(|m| self.is_macro(m)) && !self.mixed().contains(d))
            .collect();
        if mixes.is_empty() {
            return false;
        }
        let (mut out, mut never, mut kept) = (Vec::new(), Vec::new(), Vec::new());
        let mut values = Vec::new();
        for n in NodeId::below(self.len()).filter(|&n| self.kind_inline(n) == NodeKind::Element) {
            for a in self.attrs(n) {
                let value = self.attr_children(a);
                if !mixes.iter().any(|d| within(value, d)) {
                    continue;
                }
                let (tag, name) = (self.str(n), self.attr_name(a));
                if matches!(tag, "case" | "conditionalContent") && same_attr(name, "condition") {
                    never.push(a);
                } else if crate::components::attr_unwritten_by_a_mix(tag, name, value.len() == 1) {
                    out.push((n, a));
                } else {
                    continue;
                }
                values.extend(value.iter().map(|&v| (v, n)));
                kept.extend(found.iter().filter(|d| within(value, d)).cloned());
            }
        }
        let any = !kept.is_empty();
        if !never.is_empty() {
            let mut w = DastWriter::resume(std::mem::take(self));
            let word = w.intern("false");
            for a in never {
                let text = w.leaf(NodeKind::Text, word);
                let d = &mut w.dast;
                d.attr_c_start[a.index()] = d.children.len() as u32;
                d.attr_c_count[a.index()] = 1;
                d.children.push(text);
            }
            *self = w.dast;
        }
        // The last of an element's first, so each earlier one stands where
        // it did.
        for &(n, a) in out.iter().rev() {
            self.take_out(n, a, Rejected::TypeMix);
        }
        let rare = self.rare_mut();
        rare.mixed.extend(kept);
        rare.mixed_in.extend(values);
        any
    }

    /// The nodes written in the attributes read as not written for a type
    /// mix in them, each with its element ([`Dast::take_out_mixed`]).
    pub(crate) fn mixed_in(&self) -> &[(NodeId, NodeId)] {
        self.rare.as_ref().map_or(&[], |r| &r.mixed_in)
    }

    /// The errors at the attributes read as not written for a type mix in
    /// them ([`Dast::take_out_mixed`]).
    pub(crate) fn mixed(&self) -> &[crate::compile::diagnostics::Diagnostic] {
        self.rare.as_ref().map_or(&[], |r| &r.mixed)
    }

    /// Moves attribute `a` of element `n` past the others it writes, no
    /// longer one of them: where it stands now.
    fn move_past(&mut self, n: NodeId, a: AttrId) -> AttrId {
        let end = self.a_start[n.index()] as usize + self.a_count[n.index()] as usize;
        let span = a.index()..end;
        self.attr_name[span.clone()].rotate_left(1);
        self.attr_c_start[span.clone()].rotate_left(1);
        self.attr_c_count[span].rotate_left(1);
        self.a_count[n.index()] -= 1;
        AttrId::from_index(end - 1)
    }

    /// What every loader does once the tree is built: takes out the
    /// attributes the core reads as not written.
    pub(crate) fn settle_attributes(&mut self) {
        self.write_bare_true();
        self.take_out_bare_calls();
        self.settle_fixed_settings();
        self.read_own_branch();
        self.settle_empty_values();
        self.hide_empty_values(crate::components::attr_takes_one_value);
        self.take_out_references_to_nothing(crate::components::attr_takes_one_of_any);
        crate::components::values::sequence_parameters::take_out_invalid(self);
        self.take_out_negative_styles();
        self.settle_conditions();
        self.round_counts();
        self.gather_table_rows();
        self.write_conditions(crate::components::attr_is_flag);
    }

    /// Each attribute written with no value (`hide`, not `hide=""`) is
    /// that attribute written `"true"`, whatever its type (ATTRIBUTES-1.1,
    /// #5065): a text attribute is the text `true`, and one that reads a
    /// number doesn't take it, an error at it. Not a name or a reference,
    /// whose own readers judge one written with nothing, nor the parser's
    /// bookkeeping.
    fn write_bare_true(&mut self) {
        // A text or a list written with no value is an error at it, read
        // as not written (ATTRIBUTES-1.1, #5065).
        for n in NodeId::below(self.len()) {
            if self.kind_inline(n) != NodeKind::Element {
                continue;
            }
            let bare: Vec<AttrId> = self
                .attrs(n)
                .filter(|&a| {
                    self.attr_children(a).is_empty()
                        && crate::components::attr_takes_text_or_list(
                            self.str(n),
                            self.attr_name(a),
                        )
                })
                .collect();
            // Last first, so each one's id stays where it is.
            for a in bare.into_iter().rev() {
                self.take_out(n, a, Rejected::NoValue);
            }
        }
        let names = ["name", "extend", "copy", "copyWithState"];
        let found: Vec<AttrId> = NodeId::below(self.len())
            .filter(|&n| self.kind_inline(n) == NodeKind::Element)
            .flat_map(|n| self.attrs(n))
            .filter(|&a| {
                let name = self.attr_name(a);
                self.attr_children(a).is_empty()
                    && !is_bookkeeping(name)
                    && !names.iter().any(|n| n.eq_ignore_ascii_case(name))
            })
            .collect();
        if found.is_empty() {
            return;
        }
        let mut w = DastWriter::resume(std::mem::take(self));
        let word = w.intern("true");
        let mut made = Vec::with_capacity(found.len());
        for a in found {
            let text = w.leaf(NodeKind::Text, word);
            let d = &mut w.dast;
            d.attr_c_start[a.index()] = d.children.len() as u32;
            d.attr_c_count[a.index()] = 1;
            d.children.push(text);
            made.push(text);
        }
        *self = w.dast;
        self.rare_mut().bare_true = made;
    }

    /// Whether text node `n` is the `true` given to an attribute written
    /// with no value ([`Dast::write_bare_true`]).
    pub(crate) fn is_bare_true(&self, n: NodeId) -> bool {
        self.rare
            .as_ref()
            .is_some_and(|r| r.bare_true.binary_search(&n).is_ok())
    }

    /// Takes out a `styleNumber` written below 0 on what a style styles: an
    /// error at it, read as not written (DIAGNOSTICS-2.8, #3314). A
    /// `<styleDefinition>`'s is its own to refuse.
    fn take_out_negative_styles(&mut self) {
        for n in NodeId::below(self.len()) {
            if self.kind_inline(n) == NodeKind::Element
                && self.str(n) != "styleDefinition"
                && let Some(a) = self.attr_peek(n, "styleNumber")
                && let [text] = *self.attr_children(a)
                && self.kind(text) == NodeKind::Text
                && (self.str(text).trim().parse::<f64>())
                    .is_ok_and(|v| v.is_finite() && crate::program::js_round(v) < 0.0)
            {
                self.take_out(n, a, Rejected::Negative);
            }
        }
    }

    /// Writes a count of a selection or a sampler that is a number and not
    /// a whole one as the nearest whole number, a half up, and one below 0
    /// as 0 (CHOICES-2.5, sampleRandomNumbers.num-samples), so every stage
    /// reads the count it draws. So is one written as math, `1+2`
    /// (ATTRIBUTES-1.1).
    fn round_counts(&mut self) {
        for n in NodeId::below(self.len()) {
            if self.kind_inline(n) != NodeKind::Element {
                continue;
            }
            let count = match self.str(n) {
                tag if tag.starts_with("select") => "numToSelect",
                tag if tag.starts_with("sample") => "numSamples",
                _ => continue,
            };
            let Some(a) = self.attr_peek(n, count) else {
                continue;
            };
            if let &[text] = self.attr_children(a)
                && self.kind(text) == NodeKind::Text
                && let said = self.str(text).trim()
                && let Some((v, number)) = match said.parse::<f64>() {
                    Ok(v) => Some((v, true)),
                    Err(_) => crate::compile::constant_math(said).map(|v| (v, false)),
                }
                && v.is_finite()
                && (!number || v < 0.0 || v.fract() != 0.0)
            {
                let whole = crate::program::js_round(v).max(0.0) + 0.0;
                let was = self.str_id(text);
                self.str_[text.index()] = self.intern_late(&whole.to_string());
                // As written, for what it is quoted as, and for a sampler
                // of `1.4`, which still has entries (#5693).
                self.rare_mut().settled.push((text, was));
            }
        }
    }

    /// Each boolean attribute `is_flag` names, by its element's tag and its
    /// name, that is written as an expression (`draggable="!$b"`) becomes
    /// one holding a `<boolean>` of it, whose value it reads
    /// (ATTRIBUTES-1.3, ADR 0113). Its node comes after the document's.
    fn write_conditions(&mut self, is_flag: impl Fn(&str, &str) -> bool) {
        let expression = |d: &Dast, a: AttrId| {
            let kids = d.attr_children(a);
            let read = |k: &&NodeId| match d.kind(**k) {
                NodeKind::Macro => true,
                NodeKind::Element => d.str(**k) == "evaluate",
                _ => false,
            };
            let text = |k: &NodeId| d.kind(*k) == NodeKind::Text && !d.str(*k).trim().is_empty();
            kids.iter().any(|k| read(&k)) && kids.iter().any(text)
        };
        let found: Vec<(NodeId, AttrId)> = NodeId::below(self.len())
            .filter(|&n| self.kind_inline(n) == NodeKind::Element)
            .flat_map(|n| self.attrs(n).map(move |a| (n, a)))
            .filter(|&(n, a)| expression(self, a) && is_flag(self.str(n), self.attr_name(a)))
            .collect();
        if found.is_empty() {
            return;
        }
        let mut w = DastWriter::resume(std::mem::take(self));
        let tag = w.intern("boolean");
        let mut made = Vec::with_capacity(found.len());
        for (n, a) in found {
            let kids = w.dast.attr_children(a).to_vec();
            let b = w.element(tag, Vec::new(), &kids);
            let doc = w.dast.source_doc(n);
            w.set_source_doc(b, doc);
            made.push((b, n));
            let d = &mut w.dast;
            d.attr_c_start[a.index()] = d.children.len() as u32;
            d.attr_c_count[a.index()] = 1;
            d.children.push(b);
        }
        *self = w.dast;
        self.rare_mut().conditions = made;
    }

    /// Each boolean attribute written as a condition of constants
    /// (`hide="2 > 1"`) is read as the `true` or `false` it says, by every
    /// reader (ATTRIBUTES-1.3). One holding a type mix (`hide="not 1"`) is
    /// taken out, read as not written, with the lint's error at it
    /// (VALUES-1.4, DIAGNOSTICS-2.8, #4485, #5234); so is one that is
    /// neither, where no planner reads it (`switchable="maybe"`, #5536).
    fn settle_conditions(&mut self) {
        let mut refused = Vec::new();
        for n in NodeId::below(self.len()) {
            if self.kind_inline(n) != NodeKind::Element {
                continue;
            }
            for i in 0..self.a_count[n.index()] as usize {
                let a = AttrId::from_index(self.a_start[n.index()] as usize + i);
                let &[text] = self.attr_children(a) else {
                    continue;
                };
                if self.kind(text) != NodeKind::Text
                    || matches!(self.str(text), "" | "true" | "false")
                    || !crate::components::attr_is_boolean(self.str(n), self.attr_name(a))
                {
                    continue;
                }
                let written = self.str(text).trim();
                if written.eq_ignore_ascii_case("true") || written.eq_ignore_ascii_case("false") {
                    continue;
                }
                // One the element doesn't accept is refused as such, not
                // taken out.
                let accepted = |d: &Dast| {
                    crate::components::ComponentType::from_tag(d.str(n))
                        .is_some_and(|ty| crate::components::accepts_attribute(ty, d.attr_name(a)))
                };
                let Some(says) = crate::compile::constant_condition(written) else {
                    // A word that is neither, on one no planner reads
                    // (`switchable="maybe"`): each that reads its own
                    // says so itself.
                    let word = !written.is_empty() && written.chars().all(char::is_alphabetic);
                    if word
                        && !crate::components::attr_is_read(self.str(n), self.attr_name(a))
                        && accepted(self)
                    {
                        refused.push((n, a, Rejected::Boolean));
                    }
                    continue;
                };
                let was = self.str_id(text);
                self.str_[text.index()] =
                    self.intern_late(if says.holds { "true" } else { "false" });
                let rare = self.rare_mut();
                rare.settled.push((text, was));
                if says.mixed && accepted(self) {
                    refused.push((n, a, Rejected::Mixed));
                }
            }
        }
        // The last of an element's first, so each earlier one stands where
        // it did.
        for (n, a, why) in refused.into_iter().rev() {
            self.take_out(n, a, why);
        }
    }

    /// A `credit` written empty is 0, and a `condition` written empty is
    /// `false`: read as not written, one would give full credit and the other
    /// show its case (DIAGNOSTICS-2.8, #5984). The lint warns at each
    /// ([`Dast::settled_empty`]).
    fn settle_empty_values(&mut self) {
        for n in NodeId::below(self.len()) {
            if self.kind_inline(n) != NodeKind::Element {
                continue;
            }
            let (name, says) = match self.str(n) {
                "award" => ("credit", "0"),
                "case" | "conditionalContent" => ("condition", "false"),
                _ => continue,
            };
            if let Some(a) = self.attr_peek(n, name)
                && self.attr_is_blank(a)
                && let &[text] = self.attr_children(a)
            {
                let was = self.str_id(text);
                self.str_[text.index()] = self.intern_late(says);
                self.rare_mut().settled.push((text, was));
            }
        }
    }

    /// The attributes written empty that are read as a value of their own
    /// ([`Dast::settle_empty_values`]), each with its element.
    pub(crate) fn settled_empty(&self) -> Vec<(NodeId, AttrId)> {
        let settled = self.rare.as_ref().map_or(&[][..], |r| &r.settled);
        let empty: Vec<NodeId> = (settled.iter())
            .filter(|(_, was)| self.strings.get(*was).trim().is_empty())
            .map(|&(text, _)| text)
            .collect();
        if empty.is_empty() {
            return Vec::new();
        }
        (NodeId::below(self.len()))
            .filter(|&n| self.kind_inline(n) == NodeKind::Element)
            .flat_map(|n| self.attrs(n).map(move |a| (n, a)))
            .filter(|&(_, a)| matches!(self.attr_children(a), [k] if empty.contains(k)))
            .collect()
    }

    /// The text of text node `n` as written, before loading settled or
    /// rounded it.
    pub(crate) fn written_text(&self, n: NodeId) -> &str {
        self.strings.get(self.written_id(n))
    }

    /// The text node `n` as written, where loading settled it
    /// ([`Dast::settle_conditions`]) or rounded it ([`Dast::round_counts`]).
    fn written_id(&self, n: NodeId) -> StrId {
        let settled = self.rare.iter().flat_map(|r| &r.settled);
        (settled.copied().find(|&(m, _)| m == n)).map_or_else(|| self.str_id(n), |(_, was)| was)
    }

    /// The `<row>`s written directly in a `<table>` become the children of
    /// one `<tabular>`, where the first of them is (`table.rows`, #1335).
    /// Its node comes after the document's, so no node written moves.
    fn gather_table_rows(&mut self) {
        let is = |d: &Dast, n: NodeId, tag: &str| d.kind(n) == NodeKind::Element && d.str(n) == tag;
        let tables: Vec<NodeId> = NodeId::below(self.len())
            .filter(|&n| {
                is(self, n, "table") && self.children(n).iter().any(|&c| is(self, c, "row"))
            })
            .collect();
        if tables.is_empty() {
            return;
        }
        let mut w = DastWriter::resume(std::mem::take(self));
        let tag = w.intern("tabular");
        for table in tables {
            let kids = w.dast.children(table).to_vec();
            let (rows, mut rest): (Vec<_>, Vec<_>) =
                kids.iter().partition(|&&c| is(&w.dast, c, "row"));
            let at = kids.iter().position(|c| *c == rows[0]).unwrap_or(0);
            let tabular = w.element(tag, Vec::new(), &rows);
            let doc = w.dast.source_doc(table);
            w.set_source_doc(tabular, doc);
            rest.insert(at, tabular);
            w.set_children(table, &rest);
        }
        *self = w.dast;
    }

    /// Whether node `n` is the `<boolean>` a boolean attribute written as an
    /// expression holds ([`Dast::write_conditions`]).
    pub(crate) fn is_condition(&self, n: NodeId) -> bool {
        self.condition_owner(self.original(n)).is_some()
    }

    /// The element whose attribute holds condition `n`.
    pub(crate) fn condition_owner(&self, n: NodeId) -> Option<NodeId> {
        let made = &self.rare.as_ref()?.conditions;
        let i = made.binary_search_by_key(&n, |&(c, _)| c).ok()?;
        Some(made[i].1)
    }

    /// The attributes the parser's external expansion writes for its own
    /// bookkeeping, each with its element ([`Dast::hide_empty_values`]).
    pub fn bookkeeping(&self) -> &[(NodeId, AttrId)] {
        self.rare.as_ref().map_or(&[], |r| &r.bookkeeping)
    }

    /// Whether attribute `a` is written empty: nothing, or text that is
    /// only white space.
    pub fn attr_is_blank(&self, a: AttrId) -> bool {
        self.attr_children(a)
            .iter()
            .all(|&k| self.kind(k) == NodeKind::Text && self.str(k).trim().is_empty())
    }

    /// Takes each attribute written empty that `one_value` says takes one
    /// value, by its element's tag, its name and whether it is written
    /// with quotes (`hide=""`, not `hide`), out of what its element writes (DIAGNOSTICS-2.8: read as not written, with a warning at it,
    /// #3250): it moves past the element's attributes, the rest keeping
    /// their order, and is listed in [`Dast::emptied`]. The attributes the
    /// parser's external expansion writes for its own bookkeeping
    /// (`source-1:name`, the name the loaded document gave the element;
    /// `source:sequence`, NAMES-1.6) are taken out the same way, listed in
    /// [`Dast::bookkeeping`], with no warning. Run once, at load.
    pub(crate) fn hide_empty_values(&mut self, one_value: impl Fn(&str, &str, bool) -> bool) {
        for n in NodeId::below(self.len()) {
            if self.kind_inline(n) != NodeKind::Element || self.a_count[n.index()] == 0 {
                continue;
            }
            let start = self.a_start[n.index()] as usize;
            let mut count = self.a_count[n.index()] as usize;
            let mut i = 0;
            while i < count {
                let a = AttrId::from_index(start + i);
                let bookkeeping = is_bookkeeping(self.attr_name(a));
                if !bookkeeping
                    && !(self.attr_is_blank(a)
                        && one_value(
                            self.str(n),
                            self.attr_name(a),
                            !self.attr_children(a).is_empty(),
                        ))
                {
                    i += 1;
                    continue;
                }
                let at = (n, self.move_past(n, a));
                count -= 1;
                let rare = self.rare_mut();
                if bookkeeping {
                    rare.bookkeeping.push(at);
                } else {
                    rare.emptied.push(at);
                }
            }
        }
    }

    /// Takes out each `extend` or `copy` that is a function evaluated at
    /// nothing (`copy="$$s"`): the error is the reference's, and the element
    /// is as if it were not written (NAMES-1.3, #5118).
    fn take_out_bare_calls(&mut self) {
        if self.rare.as_ref().is_none_or(|r| r.bare_calls.is_empty()) {
            return;
        }
        for n in NodeId::below(self.len()) {
            if self.kind_inline(n) != NodeKind::Element {
                continue;
            }
            let found = self.attrs(n).find(|&a| {
                CopyKind::of_attr(self.attr_name(a)).is_some()
                    && matches!(self.attr_children(a), &[e] if self.is_bare_call(e))
            });
            if let Some(a) = found {
                self.take_out(n, a, Rejected::NoInputs);
            }
        }
    }

    /// Takes each attribute that `one_value` says takes one value, by its
    /// element's tag and its name, out of what its element writes where the
    /// whole of it is a reference to a `<group>` that holds nothing: it is as
    /// if it were written empty, listed in [`Dast::emptied`] (VALUES-1.7,
    /// #5716). Run once, at load.
    fn take_out_references_to_nothing(&mut self, one_value: impl Fn(&str, &str) -> bool) {
        // Cheap first: few documents hold an empty group.
        let empty = |d: &Dast, n: NodeId| {
            d.kind(n) == NodeKind::Element
                && d.str(n) == "group"
                && d.copy_kind(n).is_none()
                && (d.children(n).iter())
                    .all(|&k| d.kind(k) == NodeKind::Text && d.str(k).trim().is_empty())
        };
        if !NodeId::below(self.len()).any(|n| empty(self, n)) {
            return;
        }
        let names = crate::compile::Names::default();
        let mut found = Vec::new();
        let mut inputs = Vec::new();
        for n in NodeId::below(self.len()) {
            if self.kind_inline(n) != NodeKind::Element {
                continue;
            }
            if matches!(self.str(n), "mathInput" | "textInput" | "booleanInput") {
                inputs.push(n);
            }
            for a in self.attrs(n) {
                if let &[m] = self.attr_children(a)
                    && let &[to] = self.macro_path(m)
                    && !self.macro_has_index(m)
                    && (one_value(self.str(n), self.attr_name(a))
                        || self.attr_name(a).eq_ignore_ascii_case("bindValueTo"))
                    && (names.only(self, self.strings.get(to))).is_some_and(|g| empty(self, g))
                {
                    found.push((n, a));
                }
            }
        }
        // An input whose content is one is bound to nothing, as with none
        // written, with no diagnostic (INTERACTION-1.1, #5970).
        for n in inputs {
            let is_one = |d: &Dast, m: NodeId| {
                d.kind(m) == NodeKind::Macro
                    && !d.macro_has_index(m)
                    && matches!(d.macro_path(m), &[to]
                        if names.only(d, d.strings.get(to)).is_some_and(|g| empty(d, g)))
            };
            let held = self.children(n);
            if held.iter().any(|&m| is_one(self, m)) {
                let kept = (held.iter().copied())
                    .filter(|&m| !is_one(self, m))
                    .collect();
                self.write_children(n, kept);
            }
        }
        // Last first, so each one's id stays where it is.
        for (n, a) in found.into_iter().rev() {
            self.take_out(n, a, Rejected::Blank);
        }
    }

    /// Takes out the zero-width space the parser writes after a literal
    /// dollar sign before what would read as a reference (`&dollar;$x`,
    /// `&#36;(x)`), so that the `$` stays text: what an author wrote is the
    /// `$` alone (`text.content`), as the current core's
    /// `decodeXMLEntities` reads it. In an attribute the `$` and the space
    /// may be two pieces of text. Run once, at load.
    pub(crate) fn take_out_dollar_spaces(&mut self) {
        const SPACE: char = '\u{200B}';
        if !self.strings.bytes.contains(SPACE) {
            return;
        }
        for n in NodeId::below(self.len()) {
            if self.kind_inline(n) == NodeKind::Text && self.str(n).contains("$\u{200B}") {
                let text = self.str(n).replace("$\u{200B}", "$");
                self.str_[n.index()] = self.intern_late(&text);
            }
        }
        for i in 1..self.children.len() {
            let (before, n) = (self.children[i - 1], self.children[i]);
            if self.kind(before) != NodeKind::Text || self.kind(n) != NodeKind::Text {
                continue;
            }
            if self.str(before).ends_with('$')
                && let Some(text) = self.str(n).strip_prefix(SPACE)
                && self.are_siblings(i)
            {
                let text = text.to_string();
                self.str_[n.index()] = self.intern_late(&text);
            }
        }
    }

    /// Whether the entries `i - 1` and `i` of `children` are in one node
    /// list: no list starts at `i`.
    fn are_siblings(&self, i: usize) -> bool {
        let starts = |start: &[u32], count: &[u32]| {
            start
                .iter()
                .zip(count)
                .any(|(&s, &c)| c > 0 && s as usize == i)
        };
        !starts(&self.c_start, &self.c_count)
            && !starts(&self.attr_c_start, &self.attr_c_count)
            && !starts(&self.idx_c_start, &self.idx_c_count)
    }

    /// Writes each of `refs`, references to a `<tag>`, that stands directly
    /// in an element where it acts as one, as `takes` says, as the
    /// `<tag extend="$sd"/>` it acts as, at the reference's own node: a
    /// `<shortDescription>` in what takes one, or in what holds content and
    /// takes none (shortDescription.setup, shortDescription.stray, #4222),
    /// and a `<label>` in a shape. The version hash stays the document's.
    pub(crate) fn write_refs_as(
        &mut self,
        tag: &str,
        refs: &crate::fx::HashSet<NodeId>,
        takes: impl Fn(&Dast, NodeId) -> bool,
    ) {
        if refs.is_empty() {
            return;
        }
        let found: Vec<NodeId> = NodeId::below(self.len())
            .filter(|&p| self.kind(p) == NodeKind::Element && takes(self, p))
            .flat_map(|p| self.children(p).iter().copied())
            .filter(|c| refs.contains(c))
            .collect();
        if found.is_empty() {
            return;
        }
        if self.document.is_none() {
            self.document = Some(DocumentPart {
                nodes: self.len(),
                path: self.path.len(),
                hash: self.hash_all(),
            });
        }
        let (tag, extend) = (self.intern_late(tag), self.intern_late("extend"));
        for n in found {
            let i = n.index();
            let m = NodeId::from_index(self.len());
            self.kind.push(NodeKind::Macro as u8);
            self.str_.push(self.str_[i]);
            self.a_start.push(self.a_start[i]);
            self.a_count.push(self.a_count[i]);
            self.c_start.push(0);
            self.c_count.push(0);
            self.kind[i] = NodeKind::Element as u8;
            self.str_[i] = tag;
            self.a_start[i] = self.attr_name.len() as u32;
            self.a_count[i] = 1;
            self.attr_name.push(extend);
            self.attr_read.push();
            self.attr_c_start.push(self.children.len() as u32);
            self.attr_c_count.push(1);
            self.children.push(m);
        }
    }

    /// Keeps the version hash of the document as loaded, before nodes are
    /// written after its own.
    fn keep_hash(&mut self) {
        if self.document.is_none() {
            self.document = Some(DocumentPart {
                nodes: self.len(),
                path: self.path.len(),
                hash: self.hash_all(),
            });
        }
    }

    /// Writes the one reference a `<matrixInput>`, a `<subsetOfRealsInput>`
    /// or an `<orbitalDiagramInput>` holds as its child, with
    /// no `bindValueTo` written, as its `bindValueTo`: a child binds the
    /// input as that attribute does (INTERACTION-1.1, #4937). One element
    /// with a value (a `<math>`, a `<number>`)
    /// is written in a `<setup>` before the input, which is bound to it by
    /// its name, or by one no author can write. So is the function whose
    /// formula is written as an evaluation's `function` (`function="2x"`,
    /// evaluate.value, #6018). The version hash stays the document's.
    pub(crate) fn write_into_setups(&mut self) {
        let formulas = self.function_formulas();
        let found = self.matrix_input_children();
        if found.is_empty() && formulas.is_empty() {
            return;
        }
        self.keep_hash();
        for (place, a) in formulas {
            let held = self.attr_children(a).to_vec();
            let mut b = DastWriter::resume(std::mem::take(self));
            let function = b.intern("function");
            let function = b.element(function, Vec::new(), &held);
            *self = b.dast;
            let reference = self.write_before_in_setup(place, function);
            self.hold_in_attr(a, reference);
        }
        let bind = self.intern_late("bindValueTo");
        for (n, m) in found {
            let reference = match self.kind(m) {
                NodeKind::Macro => m,
                _ => self.write_before_in_setup(n, m),
            };
            self.add_attr(n, bind, reference);
            // Its other children, what binds it left out.
            let kept: Vec<NodeId> = self
                .children(n)
                .iter()
                .copied()
                .filter(|&c| c != m)
                .collect();
            self.write_children(n, kept);
        }
    }

    /// The `function` of each `<evaluate>` and `<functionIterates>` that is
    /// written as a formula, no reference alone, with what its `<setup>` goes
    /// before: the element, or the one around it that is written among
    /// content ([`Self::setup_place`]).
    fn function_formulas(&self) -> Vec<(NodeId, AttrId)> {
        (self.elements())
            .filter(|&n| matches!(self.str(n), "evaluate" | "functionIterates"))
            .filter_map(|n| {
                let a = self.attr_peek(n, "function")?;
                let mut held = (self.attr_children(a).iter()).filter(|&&k| !self.is_layout(k));
                let first = *held.next()?;
                if self.kind(first) == NodeKind::Macro && held.next().is_none()
                    || self.is_bare_true(first)
                {
                    return None;
                }
                let mut place = n;
                while self.setup_place(place).is_none() {
                    place = (self.elements()).find(|&p| self.children(p).contains(&place))?;
                }
                Some((place, a))
            })
            .collect()
    }

    /// Writes `child` as what attribute `a` holds, in place of its own.
    fn hold_in_attr(&mut self, a: AttrId, child: NodeId) {
        self.attr_c_start[a.index()] = self.children.len() as u32;
        self.attr_c_count[a.index()] = 1;
        self.children.push(child);
    }

    /// Whether element `m` has one value a matrix input can be bound to (a
    /// `<math>`, a `<number>`, a `<matrix>`, a `<text>`), no list and no
    /// input.
    fn holds_one_value(&self, m: NodeId) -> bool {
        use crate::compile::api::ValueKind;
        crate::components::ComponentType::from_tag(self.str(m)).is_some_and(|ty| {
            !ty.is_input()
                && crate::components::PropType::Is(ty)
                    .value_kind()
                    .is_some_and(|kind| !matches!(kind, ValueKind::List | ValueKind::Boolean))
        })
    }

    /// Each `<matrixInput>`, `<subsetOfRealsInput>` (#5756) or
    /// `<orbitalDiagramInput>` (#5984) with no
    /// `bindValueTo`, and no `extend`, which takes no content
    /// (REFERENCES-1.9), whose one child is a reference, or in a
    /// `<matrixInput>` an element with a value, or in an
    /// `<orbitalDiagramInput>` a diagram, where the input is written among content
    /// (`write_before_in_setup`), with that child.
    pub(crate) fn matrix_input_children(&self) -> Vec<(NodeId, NodeId)> {
        NodeId::below(self.len())
            .filter(|&n| {
                self.kind_inline(n) == NodeKind::Element
                    && matches!(
                        self.str(n),
                        "matrixInput" | "subsetOfRealsInput" | "orbitalDiagramInput"
                    )
                    && self.attr(n, "bindValueTo").is_none()
                    && self.attr_peek(n, "extend").is_none()
            })
            .filter_map(|n| {
                // Its label and descriptions aside, and text, which it
                // doesn't take.
                let mut held = self.children(n).iter().copied().filter(|&c| {
                    self.kind(c) != NodeKind::Text
                        && !(self.kind(c) == NodeKind::Element
                            && matches!(self.str(c), "label" | "shortDescription" | "description"))
                });
                let m = held.next()?;
                let binds = self.kind(m) == NodeKind::Macro
                    || self.kind(m) == NodeKind::Element
                        && match self.str(n) {
                            "matrixInput" => self.holds_one_value(m),
                            "orbitalDiagramInput" => self.str(m) == "orbitalDiagram",
                            _ => false,
                        }
                        && self.setup_place(n).is_some();
                (held.next().is_none() && binds).then_some((n, m))
            })
            .collect()
    }

    /// Where a `<setup>` for what input `n` holds is written: the element
    /// that holds content, of what is around it, and the child of that
    /// element it goes before, the input or the answer it is in. None where
    /// the input is written among other things (a cell of a row).
    fn setup_place(&self, n: NodeId) -> Option<(NodeId, NodeId)> {
        let p = NodeId::below(self.len()).find(|&p| self.children(p).contains(&n))?;
        let tag = self.str(p);
        if p != Self::ROOT && tag == "answer" {
            return self.setup_place(p);
        }
        (p == Self::ROOT
            || matches!(
                tag,
                "document" | "repeat" | "repeatForSequence" | "case" | "else" | "option"
            )
            || crate::components::ComponentType::from_tag(tag).is_some_and(|ty| ty.container()))
        .then_some((p, n))
    }

    /// Moves element `m` of input `n` into a `<setup>` written just before
    /// the input ([`Self::setup_place`]), and gives a reference to it, by its name, or by one given
    /// to it where it has none.
    fn write_before_in_setup(&mut self, n: NodeId, m: NodeId) -> NodeId {
        let own = self.written_name(m).map(str::to_owned);
        let name = own.clone().unwrap_or_else(|| format!("..={}", m.index()));
        let mut b = DastWriter::resume(std::mem::take(self));
        let name = b.intern(&name);
        let reference = b.macro_(vec![(name, Vec::new())]);
        let text = own.is_none().then(|| b.push_node(NodeKind::Text, name));
        let setup = b.intern("setup");
        let setup = b.element(setup, Vec::new(), &[m]);
        *self = b.dast;
        if let Some(text) = text {
            let named = self.intern_late("name");
            self.add_attr(m, named, text);
        }
        if let Some((p, before)) = self.setup_place(n) {
            let mut held = self.children(p).to_vec();
            let at = held.iter().position(|&c| c == before).unwrap_or(0);
            held.insert(at, setup);
            self.write_children(p, held);
        }
        reference
    }

    /// Whether element `n` was written for what an attribute holds, by a name
    /// no author can write ([`Self::write_before_in_setup`]).
    pub(crate) fn is_written_for_attribute(&self, n: NodeId) -> bool {
        n != NodeId::NONE
            && self
                .written_name(n)
                .is_some_and(|name| name.starts_with("..="))
    }

    /// Writes `held` as the children of `n`.
    fn write_children(&mut self, n: NodeId, held: Vec<NodeId>) {
        self.c_start[n.index()] = self.children.len() as u32;
        self.c_count[n.index()] = held.len() as u32;
        self.children.extend(held);
    }

    /// Writes one more attribute of `n`, `name`, holding `child`.
    fn add_attr(&mut self, n: NodeId, name: StrId, child: NodeId) {
        let i = n.index();
        let (s, c) = (self.a_start[i] as usize, self.a_count[i] as usize);
        self.a_start[i] = self.attr_name.len() as u32;
        self.a_count[i] = (c + 1) as u32;
        for a in s..s + c {
            self.attr_name.push(self.attr_name[a]);
            self.attr_c_start.push(self.attr_c_start[a]);
            self.attr_c_count.push(self.attr_c_count[a]);
            self.attr_read.push();
            if self.attr_read.get(a) {
                self.attr_read.mark(self.attr_name.len() - 1);
            }
        }
        self.attr_name.push(name);
        self.attr_read.push();
        self.attr_c_start.push(self.children.len() as u32);
        self.attr_c_count.push(1);
        self.children.push(child);
    }

    /// Writes each extend of a fraction input that holds nothing of its
    /// own (`<fractionInput extend="$fr"/>`) as one bound to it
    /// (`bindValueTo="$fr"`), with each attribute its source writes and it
    /// doesn't: the same input again (REFERENCES-1.3), with boxes of its
    /// own, each its source's box again ([`Self::extends_fraction_input`]),
    /// which typing in either writes (#4905). Outlining makes no boxes for an extend that writes
    /// nothing, which would be drawn with none.
    pub(crate) fn write_fraction_input_extends(&mut self) {
        let found = self.fraction_input_extends();
        if found.is_empty() {
            return;
        }
        self.keep_hash();
        self.rare_mut().fraction_extends = found.iter().map(|&(n, ..)| n).collect();
        // A copy of such an extend is a copy of the input it is (COPIES-1.5):
        // of its source, with what the extend writes, and not one bound to
        // its source's value.
        let copies = self.fraction_input_copies_of(&found);
        let bind = self.intern_late("bindValueTo");
        // The attribute naming the input the extend at place `at` is: of an
        // extend of an extend, the one its source names, so that what is
        // typed in it goes to that input's boxes once.
        let root = |mut at: usize| {
            for _ in 0..found.len() {
                match found.iter().position(|&(e, ..)| e == found[at].2) {
                    Some(next) => at = next,
                    None => break,
                }
            }
            found[at].1
        };
        for (at, &(n, extend, source)) in found.iter().enumerate() {
            let taken = self.attrs_not_written(source, n);
            let named = root(at);
            self.write_attrs(n, &taken, extend, |d| {
                (
                    bind,
                    d.attr_c_start[named.index()],
                    d.attr_c_count[named.index()],
                )
            });
        }
        for (n, copy, of) in copies {
            // `of`'s own attributes as written, each `extend` it stands on
            // written above as a binding, its source's among them.
            let extend = root(of);
            let taken = self.attrs_not_written(found[of].0, n);
            self.write_attrs(n, &taken, copy, |d| {
                (
                    d.attr_name[copy.index()],
                    d.attr_c_start[extend.index()],
                    d.attr_c_count[extend.index()],
                )
            });
        }
    }

    /// Whether `n` was written as an `extend` of a fraction input, not as
    /// one bound to it by its author
    /// ([`Self::write_fraction_input_extends`]).
    pub(crate) fn extends_fraction_input(&self, n: NodeId) -> bool {
        (self.rare.as_ref()).is_some_and(|r| r.fraction_extends.binary_search(&n).is_ok())
    }

    /// The attributes `from`, a fraction input, writes and `n`, one made of
    /// it, doesn't: all but its name, what it is made of and its value.
    fn attrs_not_written(&self, from: NodeId, n: NodeId) -> Vec<usize> {
        let own: Vec<StrId> = self.attrs(n).map(|a| self.attr_name[a.index()]).collect();
        self.attrs(from)
            .map(|a| a.index())
            .filter(|&a| {
                let name = self.strings.get(self.attr_name[a]);
                !own.contains(&self.attr_name[a])
                    && !crate::dast::is_extend_attr(name)
                    && !matches!(
                        name,
                        "name"
                            | "bindValueTo"
                            | "prefill"
                            | "prefillNumerator"
                            | "prefillDenominator"
                    )
            })
            .collect()
    }

    /// Writes the attributes of `n` again, with those of `taken` after
    /// them, and `replaced` one of its own as `with` gives it: its name, and
    /// where its children start and how many they are.
    fn write_attrs(
        &mut self,
        n: NodeId,
        taken: &[usize],
        replaced: AttrId,
        with: impl Fn(&Self) -> (StrId, u32, u32),
    ) {
        let i = n.index();
        let (s, c) = (self.a_start[i] as usize, self.a_count[i] as usize);
        let new = with(self);
        self.a_start[i] = self.attr_name.len() as u32;
        self.a_count[i] = (c + taken.len()) as u32;
        for a in (s..s + c).chain(taken.iter().copied()) {
            let (name, start, count) = if a == replaced.index() {
                new
            } else {
                (
                    self.attr_name[a],
                    self.attr_c_start[a],
                    self.attr_c_count[a],
                )
            };
            self.attr_name.push(name);
            self.attr_c_start.push(start);
            self.attr_c_count.push(count);
            self.attr_read.push();
            if a < s + c && self.attr_read.get(a) {
                self.attr_read.mark(self.attr_name.len() - 1);
            }
        }
    }

    /// Each `<fractionInput>` that is a `copy` or a `copyWithState`, by one
    /// bare reference, of an extend of `found`
    /// ([`Self::fraction_input_extends`]), with that attribute and the
    /// extend's place in `found`.
    fn fraction_input_copies_of(
        &self,
        found: &[(NodeId, AttrId, NodeId)],
    ) -> Vec<(NodeId, AttrId, usize)> {
        NodeId::below(self.len())
            .filter(|&n| self.kind_inline(n) == NodeKind::Element && self.str(n) == "fractionInput")
            .filter_map(|n| {
                let a = self
                    .attrs(n)
                    .find(|&a| matches!(self.attr_name(a), "copy" | "copyWithState"))?;
                let name = self.bare_reference(a)?;
                let of = found
                    .iter()
                    .position(|&(e, ..)| e != n && self.written_name(e) == Some(name))?;
                Some((n, a, of))
            })
            .collect()
    }

    /// Whether element `n` is made (`extend`, `copy`, `copyWithState`) of
    /// one of its own tag that writes attribute `attr`, or that is itself
    /// made of one: the source is the one element of that tag with the name
    /// the reference ends in (`$mi`, `$s.mi`).
    pub(crate) fn made_of_one_writing(&self, n: NodeId, attr: &str) -> bool {
        let mut at = n;
        for _ in 0..crate::limits::MAX_WRITTEN_DEPTH {
            let Some(source) = self.made_of(at) else {
                return false;
            };
            if self.attr_peek(source, attr).is_some() {
                return true;
            }
            at = source;
        }
        false
    }

    /// The element of `n`'s tag that `n` is made of, found by the last name
    /// its reference writes. None where none or several have that name.
    fn made_of(&self, n: NodeId) -> Option<NodeId> {
        let a = self.attr_peek(n, "extend")?;
        let &[m] = self.attr_children(a) else {
            return None;
        };
        if self.kind(m) != NodeKind::Macro || self.macro_ends_in_index(m) {
            return None;
        }
        let name = self.strings.get(*self.macro_path(m).last()?).trim();
        let mut named = NodeId::below(self.len()).filter(|&x| {
            x != n
                && self.kind(x) == NodeKind::Element
                && self.str(x) == self.str(n)
                && self.written_name(x) == Some(name)
        });
        named.next().filter(|_| named.next().is_none())
    }

    /// The name attribute `a` holds as one bare reference (`$fr`), if it
    /// does.
    fn bare_reference(&self, a: AttrId) -> Option<&str> {
        let &[m] = self.attr_children(a) else {
            return None;
        };
        if self.kind(m) != NodeKind::Macro || self.macro_has_index(m) {
            return None;
        }
        let [name] = self.macro_path(m) else {
            return None;
        };
        Some(self.strings.get(*name).trim())
    }

    /// Whether element `n` is written in one named `name`.
    fn held_in_one_named(&self, n: NodeId, name: &str) -> bool {
        let holds = |x: NodeId| {
            let mut inside = self.children(x).to_vec();
            while let Some(c) = inside.pop() {
                if c == n {
                    return true;
                }
                if self.kind(c) == NodeKind::Element {
                    inside.extend_from_slice(self.children(c));
                }
            }
            false
        };
        NodeId::below(self.len()).any(|x| {
            self.kind(x) == NodeKind::Element && self.written_name(x) == Some(name) && holds(x)
        })
    }

    /// Whether what `n` takes of `source`
    /// ([`Self::attrs_not_written`]) holds no reference: one written in
    /// what holds the source may name another thing where `n` is, or none.
    fn taken_reads_nothing(&self, source: NodeId, n: NodeId) -> bool {
        (self.attrs_not_written(source, n).into_iter()).all(|a| {
            let start = self.attr_c_start[a] as usize;
            (self.children[start..start + self.attr_c_count[a] as usize].iter())
                .all(|&c| self.kind(c) == NodeKind::Text)
        })
    }

    /// What [`Self::write_fraction_input_extends`] writes again: each
    /// `<fractionInput>` with no content (its label and descriptions
    /// aside) and no `bindValueTo` whose `extend` is one reference to the
    /// one `<fractionInput>` written with the name it gives, by that name
    /// alone or through what holds it, with that attribute and that input.
    pub(crate) fn fraction_input_extends(&self) -> Vec<(NodeId, AttrId, NodeId)> {
        let inputs = || {
            NodeId::below(self.len()).filter(|&n| {
                self.kind_inline(n) == NodeKind::Element && self.str(n) == "fractionInput"
            })
        };
        let mut names: crate::fx::HashMap<&str, (usize, NodeId)> = Default::default();
        for n in inputs() {
            if let Some(name) = self.written_name(n) {
                let e = names.entry(name).or_insert((0, n));
                e.0 += 1;
            }
        }
        if names.is_empty() {
            return Vec::new();
        }
        inputs()
            .filter(|&n| {
                self.attr(n, "bindValueTo").is_none()
                    && self.children(n).iter().all(|&c| {
                        self.kind(c) == NodeKind::Text && self.str(c).trim().is_empty()
                            || self.kind(c) == NodeKind::Element
                                && matches!(
                                    self.str(c),
                                    "label" | "shortDescription" | "description"
                                )
                    })
            })
            .filter_map(|n| {
                let a = self.attrs(n).find(|&a| self.attr_name(a) == "extend")?;
                if let Some(name) = self.bare_reference(a) {
                    return match names.get(name) {
                        Some(&(1, source)) if source != n => Some((n, a, source)),
                        _ => None,
                    };
                }
                // One reached in what holds it (`$r[2].fr`, `$s.fr`).
                let &[m] = self.attr_children(a) else {
                    return None;
                };
                let [first, .., last] = self.macro_path(m) else {
                    return None;
                };
                let [first, last] = [first, last].map(|&s| self.strings.get(s).trim());
                match names.get(last) {
                    Some(&(1, source))
                        if source != n
                            && !self.macro_ends_in_index(m)
                            && self.held_in_one_named(source, first)
                            && self.taken_reads_nothing(source, n) =>
                    {
                        Some((n, a, source))
                    }
                    _ => None,
                }
            })
            .collect()
    }

    /// The id of `s` in the string table, written there if it is new: a
    /// walk of the table, for the few strings loading changes.
    fn intern_late(&mut self, s: &str) -> StrId {
        (0..self.strings.len())
            .map(StrId::from_index)
            .find(|&id| self.strings.get(id) == s)
            .unwrap_or_else(|| self.strings.push(s))
    }

    /// What few documents have, made on first write.
    fn rare_mut(&mut self) -> &mut Rare {
        self.rare.get_or_insert_with(Box::default)
    }
}

/// Whether an attribute named `name` is one the parser's external
/// expansion writes for its own bookkeeping: `source:sequence`, or
/// `source-N:name` (`expand-external-references.ts`).
fn is_bookkeeping(name: &str) -> bool {
    name == "source:sequence"
        || name
            .strip_prefix("source-")
            .and_then(|r| r.strip_suffix(":name"))
            .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

/// One flag per attribute, set when the core reads the attribute. Set through a
/// shared reference, and never cleared.
#[derive(Default)]
pub struct ReadFlags(Vec<std::sync::atomic::AtomicBool>);

impl ReadFlags {
    pub(crate) fn with_len(n: usize) -> ReadFlags {
        ReadFlags(
            (0..n)
                .map(|_| std::sync::atomic::AtomicBool::new(false))
                .collect(),
        )
    }

    fn push(&mut self) {
        self.0.push(std::sync::atomic::AtomicBool::new(false));
    }

    fn mark(&self, i: usize) {
        self.0[i].store(true, std::sync::atomic::Ordering::Relaxed);
    }

    fn get(&self, i: usize) -> bool {
        self.0[i].load(std::sync::atomic::Ordering::Relaxed)
    }

    fn heap_bytes(&self) -> usize {
        self.0.capacity()
    }
}

/// Per tag that has another's attributes too, that other
/// ([`Dast::has_attrs_of`]), in the order settled. Asked for each attribute
/// a tag doesn't write, so whether there are any is apart.
#[derive(Debug, Default)]
struct AttrsOf {
    any: std::sync::atomic::AtomicBool,
    of: std::sync::Mutex<Vec<(NodeId, NodeId)>>,
}

impl AttrsOf {
    fn held(&self) -> std::sync::MutexGuard<'_, Vec<(NodeId, NodeId)>> {
        (self.of.lock()).unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn get(&self, n: NodeId) -> Option<NodeId> {
        if !self.any.load(std::sync::atomic::Ordering::Relaxed) {
            return None;
        }
        self.held().iter().find(|x| x.0 == n).map(|x| x.1)
    }

    fn set(&self, n: NodeId, of: NodeId) {
        let mut held = self.held();
        held.retain(|x| x.0 != n);
        held.push((n, of));
        self.any.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

impl Clone for AttrsOf {
    fn clone(&self) -> Self {
        let any = self.any.load(std::sync::atomic::Ordering::Relaxed);
        AttrsOf {
            any: any.into(),
            of: std::sync::Mutex::new(self.held().clone()),
        }
    }
}

impl Clone for ReadFlags {
    fn clone(&self) -> Self {
        ReadFlags(
            self.0
                .iter()
                .map(|f| {
                    std::sync::atomic::AtomicBool::new(f.load(std::sync::atomic::Ordering::Relaxed))
                })
                .collect(),
        )
    }
}

impl std::fmt::Debug for ReadFlags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let read = self
            .0
            .iter()
            .filter(|b| b.load(std::sync::atomic::Ordering::Relaxed))
            .count();
        write!(f, "ReadFlags({read} of {} read)", self.0.len())
    }
}

// ---- construction ------------------------------------------------------------

/// Builds a [`Dast`] node by node: a node is numbered after its contents
/// (post-order), with node 0 the root; strings are interned in the order they
/// are first written. The order is part of behaviour: node ids feed
/// `<select>`'s choice.
pub(crate) struct DastWriter {
    dast: Dast,
    intern: HashMap<String, StrId>,
    /// Where each node with a position stands in its source, in node
    /// order: read from JSON alone, to slice an element's content from
    /// ([`DastWriter::slice_contents`]).
    spans: Vec<(NodeId, Span)>,
    /// How many references' indices the reader is inside: a function
    /// macro written there with no parentheses, `$hex[$$k]`, is the value
    /// of `k`, not a bare call ([`DastWriter::bare_call`]).
    pub(crate) in_index: u32,
    /// How many nodes deep the JSON reader is.
    depth: u32,
}

/// A node's place in the source document it came from: its start and end
/// in UTF-16 units, as the parser counts them.
#[derive(Clone, Copy)]
struct Span {
    doc: u32,
    start: usize,
    end: usize,
}

/// `s` from UTF-16 unit `start` to unit `end`; None when it holds no such
/// range.
fn slice_utf16(s: &str, start: usize, end: usize) -> Option<&str> {
    let mut unit = 0;
    let mut from = None;
    for (at, c) in s.char_indices().chain([(s.len(), '\0')]) {
        if unit == start {
            from = from.or(Some(at));
        }
        if unit == end {
            return s.get(from?..at);
        }
        unit += c.len_utf16();
    }
    None
}

impl DastWriter {
    /// A writer holding only the root, whose children `finish` sets.
    pub(crate) fn new() -> Self {
        let mut w = DastWriter {
            dast: Dast {
                strings: StringTable::new(),
                ..Default::default()
            },
            intern: HashMap::default(),
            spans: Vec::new(),
            in_index: 0,
            depth: 0,
        };
        let empty = w.intern("");
        w.push_node(NodeKind::Element, empty);
        w
    }

    pub(crate) fn intern(&mut self, s: &str) -> StrId {
        if let Some(&id) = self.intern.get(s) {
            return id;
        }
        let id = self.dast.strings.push(s);
        self.intern.insert(s.to_string(), id);
        id
    }

    /// A text node, or a node of another kind than element and macro (whose
    /// string is unused).
    pub(crate) fn leaf(&mut self, kind: NodeKind, s: StrId) -> NodeId {
        self.push_node(kind, s)
    }

    /// An element of the tag `tag`, written after its attributes' children
    /// and its children.
    pub(crate) fn element(
        &mut self,
        tag: StrId,
        attrs: Vec<(StrId, Vec<NodeId>)>,
        kids: &[NodeId],
    ) -> NodeId {
        let id = self.push_node(NodeKind::Element, tag);
        self.set_attrs(id, attrs);
        self.set_children(id, kids);
        id
    }

    /// Gives element `id` the attributes `attrs`, in place of its own.
    pub(crate) fn set_attrs(&mut self, id: NodeId, attrs: Vec<(StrId, Vec<NodeId>)>) {
        let d = &mut self.dast;
        d.a_start[id.index()] = d.attr_name.len() as u32;
        d.a_count[id.index()] = attrs.len() as u32;
        for (n, c) in attrs {
            d.attr_name.push(n);
            d.attr_read.push();
            d.attr_c_start.push(d.children.len() as u32);
            d.attr_c_count.push(c.len() as u32);
            d.children.extend_from_slice(&c);
        }
    }

    /// A macro of the path `path`: each part's name and its `[index]`
    /// expressions, each as its value nodes, written before the macro.
    pub(crate) fn macro_(&mut self, path: Vec<(StrId, Vec<Vec<NodeId>>)>) -> NodeId {
        let id = self.push_node(NodeKind::Macro, StrId::new(0));
        let d = &mut self.dast;
        d.a_start[id.index()] = d.path.len() as u32;
        d.a_count[id.index()] = path.len() as u32;
        for (name, indices) in path {
            d.path.push(name);
            d.path_i_start.push(d.idx_c_start.len() as u32);
            d.path_i_count.push(indices.len() as u32);
            for nodes in indices {
                d.idx_c_start.push(d.children.len() as u32);
                d.idx_c_count.push(nodes.len() as u32);
                d.children.extend_from_slice(&nodes);
            }
        }
        id
    }

    /// Writes `name` after the names of macro `n`'s path, each of which
    /// keeps its indices.
    pub(crate) fn lengthen_path(&mut self, n: NodeId, name: StrId) {
        let d = &mut self.dast;
        let (s, c) = (d.a_start[n.index()] as usize, d.a_count[n.index()] as usize);
        d.a_start[n.index()] = d.path.len() as u32;
        d.a_count[n.index()] = c as u32 + 1;
        for k in s..s + c {
            d.path.push(d.path[k]);
            d.path_i_start.push(d.path_i_start[k]);
            d.path_i_count.push(d.path_i_count[k]);
        }
        d.path.push(name);
        d.path_i_start.push(d.idx_c_start.len() as u32);
        d.path_i_count.push(0);
    }

    /// A writer that goes on writing `dast`: its nodes and strings after
    /// those it has.
    pub(crate) fn resume(dast: Dast) -> Self {
        let intern = (0..dast.strings.len())
            .map(|i| {
                let id = StrId::from_index(i);
                (dast.strings.get(id).to_string(), id)
            })
            .collect();
        DastWriter {
            dast,
            intern,
            spans: Vec::new(),
            in_index: 0,
            depth: 0,
        }
    }

    /// Records that element `n`, the last written, came from source
    /// document `doc` (0, the document itself, is recorded as nothing).
    pub(crate) fn set_source_doc(&mut self, n: NodeId, doc: u32) {
        if doc != 0 {
            self.dast.rare_mut().source_docs.push((n, doc));
        }
    }

    /// Records the source each element whose content is source was written
    /// with ([`Dast::content_source`]), from the parser's `sources`: the
    /// same `scripts/cdast-encode.mjs` writes (`contentSource`).
    pub(crate) fn slice_contents(&mut self, sources: &[String]) {
        for n in NodeId::below(self.dast.len()) {
            if self.dast.kind(n) != NodeKind::Element
                || !crate::components::ComponentType::from_tag(self.dast.str(n)).is_some_and(|t| {
                    let flags = &t.def().flags;
                    flags.source_content || flags.shows_source
                })
            {
                continue;
            }
            let doc = self.dast.source_doc(n);
            let placed: Vec<Span> = (self.dast.children(n).iter())
                .filter_map(|c| {
                    let i = self.spans.binary_search_by_key(c, |&(m, _)| m).ok()?;
                    Some(self.spans[i].1)
                })
                .collect();
            let (Some(first), Some(last)) = (placed.first(), placed.last()) else {
                continue;
            };
            if placed.iter().any(|s| s.doc != doc) {
                continue;
            }
            let content = (sources.get(doc as usize))
                .and_then(|s| slice_utf16(s, first.start, last.end))
                .map(str::to_owned);
            if let Some(content) = content {
                let content = self.intern(&content);
                self.dast.rare_mut().contents.push((n, content));
            }
        }
    }

    /// The DAST, with `kids` as the root's children.
    pub(crate) fn finish(mut self, kids: &[NodeId]) -> Dast {
        self.set_children(Dast::ROOT, kids);
        self.dast
    }

    fn push_node(&mut self, kind: NodeKind, s: StrId) -> NodeId {
        let d = &mut self.dast;
        d.kind.push(kind as u8);
        d.str_.push(s);
        d.a_start.push(0);
        d.a_count.push(0);
        d.c_start.push(0);
        d.c_count.push(0);
        NodeId::from_index(d.kind.len() - 1)
    }

    fn set_children(&mut self, n: NodeId, kids: &[NodeId]) {
        let d = &mut self.dast;
        d.c_start[n.index()] = d.children.len() as u32;
        d.c_count[n.index()] = kids.len() as u32;
        d.children.extend_from_slice(kids);
    }
}

/// Load from either format, detected by the magic bytes: `CDST` is the
/// binary format and anything else must be JSON, which cannot start with
/// `C`, so no bytes are read as the wrong one. Each loader checks all it
/// reads ([`Dast::from_binary`]; serde_json, whose nesting limit bounds
/// the JSON tree), so bytes from outside the core are an error, never a
/// panic.
pub fn load(bytes: &[u8]) -> crate::Result<Dast> {
    if bytes.starts_with(b"CDST") {
        Dast::from_binary(bytes)
    } else {
        let s = std::str::from_utf8(bytes)
            .map_err(|_| crate::Error::WireFormat("not UTF-8 JSON".into()))?;
        Dast::from_json(s)
    }
}

/// Attributes the current core renamed, as (new name, old name): an
/// element writing the old name reads as writing the new one, with a
/// deprecation warning (`doenet-w0108`), and the old is ignored where
/// both are written (`doenet-w0109`). `displayWithCommas` was `asList`
/// (LISTS-1.1). The `<asList>` tag, and the `asList` prop a renderer
/// reads, change with the current core's rename (#2845).
pub const RENAMED_ATTRS: &[(&str, &str)] = &[("displayWithCommas", "asList")];

/// The lengths of the names [`Dast::attr_peek`] finds by another spelling
/// too, `extend` and [`RENAMED_ATTRS`]', a bit each.
const OTHER_SPELLINGS: u64 = {
    let mut lengths = 1 << "extend".len();
    let mut i = 0;
    while i < RENAMED_ATTRS.len() {
        // [`same_attr`] tells them apart by it.
        assert!(RENAMED_ATTRS[i].0.len() != RENAMED_ATTRS[i].1.len());
        lengths |= 1 << RENAMED_ATTRS[i].0.len() | 1 << RENAMED_ATTRS[i].1.len();
        i += 1;
    }
    lengths
};

/// The rename attribute name `name` is either spelling of, if any.
pub fn renamed(name: &str) -> Option<&'static (&'static str, &'static str)> {
    // Few names have another spelling, and their lengths say which can.
    if OTHER_SPELLINGS >> name.len().min(63) & 1 == 0 {
        return None;
    }
    RENAMED_ATTRS
        .iter()
        .find(|(new, old)| name.eq_ignore_ascii_case(new) || name.eq_ignore_ascii_case(old))
}

/// Whether attribute names `a` and `b` name the same attribute: equal,
/// ignoring case, or the two spellings of a rename.
#[inline]
pub fn same_attr(a: &str, b: &str) -> bool {
    // Two spellings of one differ in length, and few lengths are of one.
    if a.len() == b.len() {
        return a.eq_ignore_ascii_case(b);
    }
    OTHER_SPELLINGS >> a.len().min(63) & 1 != 0 && renamed(a).is_some_and(|r| renamed(b) == Some(r))
}
