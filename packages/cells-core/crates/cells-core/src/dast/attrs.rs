//! The literal attributes of a DAST, kept after load in place of the DAST:
//! the presentation a renderer reads by a component's node (a style number,
//! decimals to display, a width). Names and values are ids in the DAST's
//! string table, except a value made of several text nodes, which the table
//! keeps.

use super::{Dast, NodeId, NodeKind, StrId};

/// A value id with this bit is an index into [`LiteralAttrs::texts`].
const OWN: u32 = 1 << 31;

/// An attribute's value: a string in the document's table, text of several
/// nodes the attributes keep themselves (`OWN` set), or none (`EMPTY`, an
/// attribute with no children).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttrValue(u32);

impl AttrValue {
    const EMPTY: AttrValue = AttrValue(u32::MAX);
}

/// Every attribute of every element whose value is text alone (no
/// reference), by node.
#[derive(Debug, Default)]
pub struct LiteralAttrs {
    /// Per element with a literal attribute, in node order: its node and
    /// where its attributes start in `attrs`.
    nodes: Vec<(NodeId, u32)>,
    /// (name, value) per attribute, grouped by node.
    attrs: Vec<(StrId, AttrValue)>,
    /// Values of several text nodes, which have no id of their own.
    texts: Vec<Box<str>>,
    /// The elements whose `styleNumber` is no literal (`styleNumber="$sn"`),
    /// in node order: they write one all the same, which decides whether
    /// what they draw is in a style's text colors (#4227).
    referenced_style: Vec<NodeId>,
    /// The elements whose `ref` is no literal (`ref="$P"`), in node
    /// order: what an annotation's renderer reads to tell one whose
    /// reference names nothing from one with none (CORE-REQUESTS row 188).
    referenced_ref: Vec<NodeId>,
    /// The elements that write a `prefillLatex` they do not start as, in
    /// node order: they are bound, or have content or a `prefill`.
    overruled_latex: Vec<NodeId>,
    /// Whether the source names a `styleNumber` as a part
    /// (`$P.styleNumber`): a component's cell of it is then a value of its
    /// own, which a write may set, whether or not it writes one.
    names_style_number: bool,
}

impl LiteralAttrs {
    /// Gather `dast`'s literal attributes.
    pub fn new(dast: &Dast) -> LiteralAttrs {
        // A function called (`$$f(2)`) is an element there.
        let literal = |a| {
            !dast
                .attr_children(a)
                .iter()
                .any(|&c| matches!(dast.kind(c), NodeKind::Macro | NodeKind::Element))
        };
        let elements = || NodeId::below(dast.len()).filter(|&n| dast.kind(n) == NodeKind::Element);
        // Counted first, so the table is reserved at the size it keeps: it
        // is made while the load is at its peak.
        let (mut n_nodes, mut n_attrs) = (0, 0);
        for n in elements() {
            let k = (dast.attrs(n).chain(dast.attrs_had(n)))
                .filter(|&a| literal(a))
                .count();
            n_nodes += (k > 0) as usize;
            n_attrs += k;
        }
        let mut out = LiteralAttrs {
            nodes: Vec::with_capacity(n_nodes),
            attrs: Vec::with_capacity(n_attrs),
            texts: Vec::new(),
            referenced_style: Vec::new(),
            referenced_ref: Vec::new(),
            overruled_latex: Vec::new(),
            names_style_number: dast.mentions_part("styleNumber"),
        };
        for n in elements() {
            if dast
                .attrs(n)
                .any(|a| !literal(a) && dast.attr_name(a).eq_ignore_ascii_case("styleNumber"))
            {
                out.referenced_style.push(n);
            }
            if dast
                .attrs(n)
                .any(|a| !literal(a) && dast.attr_name(a).eq_ignore_ascii_case("ref"))
            {
                out.referenced_ref.push(n);
            }
            let writes = |name: &str| {
                dast.attrs(n)
                    .any(|a| dast.attr_name(a).eq_ignore_ascii_case(name))
            };
            if writes("prefillLatex")
                && (writes("prefill")
                    || writes("bindValueTo")
                    || dast.children(n).iter().any(|&c| match dast.kind(c) {
                        NodeKind::Text => !dast.str(c).trim().is_empty(),
                        NodeKind::Element => !matches!(dast.str(c), "label" | "shortDescription"),
                        kind => kind == NodeKind::Macro,
                    }))
            {
                out.overruled_latex.push(n);
            }
            let start = out.attrs.len() as u32;
            for a in (dast.attrs(n).chain(dast.attrs_had(n))).filter(|&a| literal(a)) {
                let mut texts = dast
                    .attr_children(a)
                    .iter()
                    .copied()
                    .filter(|&c| dast.kind(c) == NodeKind::Text);
                let value = match (texts.next(), texts.next()) {
                    (None, _) => AttrValue::EMPTY,
                    (Some(t), None) => AttrValue(dast.str_id(t).get()),
                    (Some(t), Some(u)) => {
                        let mut s = format!("{}{}", dast.str(t), dast.str(u));
                        texts.for_each(|t| s.push_str(dast.str(t)));
                        out.texts.push(s.into());
                        AttrValue(OWN | (out.texts.len() - 1) as u32)
                    }
                };
                out.attrs.push((dast.attr_name_id(a), value));
            }
            if out.attrs.len() as u32 > start {
                out.nodes.push((n, start));
            }
        }
        out
    }

    /// The (name, value) ids of `node`'s literal attributes.
    pub fn of(&self, node: NodeId) -> &[(StrId, AttrValue)] {
        match self.nodes.binary_search_by_key(&node, |&(n, _)| n) {
            Ok(i) => &self.attrs[self.range(i)],
            Err(_) => &[],
        }
    }

    /// Whether `node` writes a `styleNumber` that is no literal.
    pub fn references_style(&self, node: NodeId) -> bool {
        self.referenced_style.binary_search(&node).is_ok()
    }

    /// Whether the source names a `styleNumber` as a part.
    pub fn names_style_number(&self) -> bool {
        self.names_style_number
    }

    /// Whether `node` writes a `ref` that is no literal.
    pub fn references_ref(&self, node: NodeId) -> bool {
        self.referenced_ref.binary_search(&node).is_ok()
    }

    /// Whether `node` starts as what it writes other than its
    /// `prefillLatex`.
    pub fn overrules_latex(&self, node: NodeId) -> bool {
        self.overruled_latex.binary_search(&node).is_ok()
    }

    /// Every node with a literal attribute, with its attributes.
    pub fn iter(&self) -> impl Iterator<Item = (NodeId, &[(StrId, AttrValue)])> {
        (0..self.nodes.len()).map(|i| (self.nodes[i].0, &self.attrs[self.range(i)]))
    }

    fn range(&self, i: usize) -> std::ops::Range<usize> {
        let start = self.nodes[i].1 as usize;
        let end = self
            .nodes
            .get(i + 1)
            .map_or(self.attrs.len(), |&(_, s)| s as usize);
        start..end
    }

    /// The text of a value id from `of` or `iter`; `strings` is the
    /// document's string table.
    pub fn text<'a>(&'a self, strings: &'a super::StringTable, value: AttrValue) -> &'a str {
        if value == AttrValue::EMPTY {
            ""
        } else if value.0 & OWN != 0 {
            &self.texts[(value.0 & !OWN) as usize]
        } else {
            strings.get(StrId::new(value.0))
        }
    }

    /// The heap memory the literal attributes hold, in bytes.
    pub fn heap_bytes(&self) -> usize {
        self.nodes.capacity() * 8
            + self.attrs.capacity() * 8
            + self.texts.iter().map(|t| t.len() + 16).sum::<usize>()
            + self.referenced_style.capacity() * 4
            + self.referenced_ref.capacity() * 4
            + self.overruled_latex.capacity() * 4
    }
}
