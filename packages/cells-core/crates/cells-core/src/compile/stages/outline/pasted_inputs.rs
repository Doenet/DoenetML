//! A `copy` pastes its source's DoenetML (COPIES-1.1), so an input the source
//! holds is a new input written where the copy is. Where a tag reads the copy
//! as a value rather than showing it, that is an error at the copy
//! (REFERENCES-1.11, #5340).

use super::*;

/// An element that reads its children as values.
struct ReadBy {
    /// Its tag, as written.
    tag: String,
    /// Whether it reads only an item that is one component (a list, a sort or
    /// a shuffle, whose other items are content).
    item: bool,
    /// The element, when what it holds is one value.
    value: Option<(TemplateId, ElemId)>,
}

impl Outlining<'_> {
    /// Box each `<group copy="$g"/>` (or `<p>`, `<repeat>`, …) in a tag that
    /// reads its children, whose source holds an input. Run once every name
    /// written is in the table, before any copy is made.
    pub(super) fn refuse_pasted_inputs(&mut self) {
        let mut found = Vec::new();
        for t in TemplateId::below(self.settled.templates.len()) {
            for e in ElemId::below(self.outlined(t).elems.len()) {
                let ty = self.outlined(t).elems[e.index()].component_type;
                if !(ty.container() || ty.structure_kind().is_some()) {
                    continue;
                }
                let Some((attribute, m)) = self.pasting(t, e) else {
                    continue;
                };
                let Some(ReadBy { tag, item, value }) = self.read_by(t, e) else {
                    continue;
                };
                let Some(input) = self.input_pasted(t, e, m, item, 0) else {
                    continue;
                };
                let node = self.outlined(t).elems[e.index()].node;
                let error = Error::PastedInputNotShown {
                    input: input.into(),
                    tag,
                    copy_tag: self.dast.str(node).into(),
                    attribute,
                };
                // One value read from what it holds has none, as with an
                // input written in it: it is the box, its error at the copy.
                found.push(match value {
                    Some((vt, v)) => {
                        let error = Box::new(error);
                        (vt, v, Error::AtNode { mark: node, error })
                    }
                    None => (t, e, error),
                });
            }
        }
        self.pasted_in_maths(&mut found);
        for (t, e, error) in found {
            self.boxes
                .box_in_place(&self.settled.templates, &mut self.tables, t, e, error);
        }
    }

    /// The same of a copy no element is made for: a `<p copy="$p"/>` in a
    /// `<math>`, which reads the DoenetML it holds.
    fn pasted_in_maths(&mut self, found: &mut Vec<(TemplateId, ElemId, Error)>) {
        use crate::components::ChildrenKind::{Math, Value};
        let d = self.dast;
        for t in TemplateId::below(self.settled.templates.len()) {
            for e in ElemId::below(self.outlined(t).elems.len()) {
                let el = &self.outlined(t).elems[e.index()];
                if el.node == NodeId::NONE
                    || d.kind(el.node) != NodeKind::Element
                    || !matches!(el.component_type.def().children.kind, Math | Value)
                {
                    continue;
                }
                let made = |n: NodeId| {
                    el.children.iter().any(|c| {
                        matches!(c, Child::Elem(x) if self.outlined(t).elems[x.index()].node == n)
                    })
                };
                let copy = d.children(el.node).iter().find_map(|&n| {
                    let ty = (d.kind(n) == NodeKind::Element)
                        .then(|| ComponentType::from_tag(d.str(n)))
                        .flatten()?;
                    let (k, m) = self.pasting_node(n)?;
                    (ty.container() && !ty.is_aside() && !made(n)).then_some((n, k, m))
                });
                let Some((mark, attribute, m)) = copy else {
                    continue;
                };
                let tag = d.str(el.node).to_string();
                let Some(input) = self.input_pasted(t, e, m, false, 0) else {
                    continue;
                };
                let error = Box::new(Error::PastedInputNotShown {
                    input: input.into(),
                    tag,
                    copy_tag: d.str(mark).into(),
                    attribute,
                });
                found.push((t, e, Error::AtNode { mark, error }));
            }
        }
    }

    /// The `copy` or `copyWithState` element `e` of template `t` is written
    /// with, and its one reference.
    fn pasting(&self, t: TemplateId, e: ElemId) -> Option<(&'static str, NodeId)> {
        self.pasting_node(self.outlined(t).elems[e.index()].node)
    }

    fn pasting_node(&self, node: NodeId) -> Option<(&'static str, NodeId)> {
        let d = self.dast;
        if node == NodeId::NONE || d.kind(node) != NodeKind::Element {
            return None;
        }
        ["copy", "copyWithState"].into_iter().find_map(|k| {
            let m = self.rd().single_macro(d.attr_peek(node, k)?)?;
            Some((k, m))
        })
    }

    /// What reads `e` of template `t` as a value, around it at any depth.
    /// None where `e` is shown.
    fn read_by(&self, mut t: TemplateId, e: ElemId) -> Option<ReadBy> {
        let mut at = self.outlined(t).elems[e.index()].name_scope;
        // Whether only wrappers of one component are between.
        let mut an_item = true;
        loop {
            if at == ROOT_SCOPE {
                (t, at) = self.outlined(t).parent?;
            }
            let el = &self.outlined(t).elems[at.index()];
            let ty = el.component_type;
            let tag = match el.node {
                NodeId::NONE => ty.tag(),
                n => self.dast.str(n),
            };
            match tag {
                "label" | "title" | "shortDescription" | "ref" | "award" | "when" => {
                    return Some(ReadBy {
                        tag: tag.into(),
                        item: false,
                        value: None,
                    });
                }
                // What these hold is shown, or added.
                "setup" | "description" | "caption" | "choice" | "callAction" => return None,
                "list" | "sort" | "shuffle"
                    if el.node == NodeId::NONE
                        || self.dast.attr_peek(el.node, "type").is_none() =>
                {
                    return an_item.then(|| ReadBy {
                        tag: tag.into(),
                        item: true,
                        value: None,
                    });
                }
                _ => {}
            }
            if ty.def().machinery == Some(Machinery::Answer) {
                return None;
            }
            let shows = ty.container() || ty.structure_kind().is_some();
            if !shows {
                use crate::components::ChildrenKind::{List, Math, Value};
                return matches!(ty.def().children.kind, Math | Value | List).then(|| ReadBy {
                    tag: tag.into(),
                    item: false,
                    value: matches!(ty.def().children.kind, Math | Value).then_some((t, at)),
                });
            }
            an_item &= ty.structure_kind().is_some() && self.one_kid(t, at).is_some();
            at = el.name_scope;
        }
    }

    /// The children of element `e` of template `t`, or of its iteration or
    /// its cases and options, each with its template.
    fn held(&self, t: TemplateId, e: ElemId) -> Vec<(TemplateId, &[Child])> {
        let el = &self.outlined(t).elems[e.index()];
        match &el.body {
            Body::Repeat { template } => vec![(*template, &self.outlined(*template).children[..])],
            Body::Choice(c) => (self.settled.choices[c.index()].branches.iter())
                .map(|&b| (b, &self.outlined(b).children[..]))
                .collect(),
            _ => vec![(t, &el.children[..])],
        }
    }

    /// The one component of each of what element `e` of template `t` holds
    /// ([`Self::held`]), when one of those holds one alone.
    fn one_kid(&self, t: TemplateId, e: ElemId) -> Option<Vec<(TemplateId, ElemId)>> {
        let ones: Vec<_> = (self.held(t, e).into_iter())
            .filter_map(|(b, kids)| {
                let mut kept = kids.iter().filter(|c| match c {
                    Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
                    Child::Elem(x) => !self.outlined(b).elems[x.index()].component_type.is_aside(),
                    Child::Macro(_) => true,
                });
                match (kept.next(), kept.next()) {
                    (Some(&Child::Elem(x)), None) => Some((b, x)),
                    _ => None,
                }
            })
            .collect();
        (!ones.is_empty()).then_some(ones)
    }

    /// The tag of an input the copy `e` of template `t` pastes from what its
    /// reference `m` names: with `item`, only one that is all it holds.
    fn input_pasted(
        &mut self,
        t: TemplateId,
        e: ElemId,
        m: NodeId,
        item: bool,
        depth: u32,
    ) -> Option<&'static str> {
        if depth > 16 {
            return None;
        }
        let scope = self.outlined(t).elems[e.index()].name_scope;
        self.ar.whole_select = true;
        let of = (self.whole_target(t, scope, m)).or_else(|| self.made_in_iteration(t, scope, m));
        self.ar.whole_select = false;
        let (rt, r) = of.filter(|&at| at != (t, e))?;
        self.input_held(rt, r, item, depth + 1)
    }

    /// The element of an iteration reference `m` names whole (`$r[1].g`).
    fn made_in_iteration(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<(TemplateId, ElemId)> {
        let n = self.ar.refs.len();
        let of = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, t, scope, m)
            .ok()
            .filter(|p| self.ar.refs[p.index()].prop.is_none())
            .and_then(|p| self.rd().made_from(&self.ar, t, p));
        self.ar.truncate_refs(n);
        of
    }

    /// The tag of an input written in element `e` of template `t`, or pasted
    /// there by a copy: none in a tag that reads it, where it has an error of
    /// its own, or in what `e` extends, which is linked.
    fn input_held(
        &mut self,
        t: TemplateId,
        e: ElemId,
        item: bool,
        depth: u32,
    ) -> Option<&'static str> {
        if depth > 16 {
            return None;
        }
        let ty = self.outlined(t).elems[e.index()].component_type;
        if ty.is_input() {
            return Some(ty.tag());
        }
        if ty.is_aside()
            || !(ty.container() || ty.structure_kind().is_some())
            || ty.def().machinery == Some(Machinery::Answer)
            || item && ty.structure_kind().is_none()
        {
            return None;
        }
        if let Some((_, m)) = self.pasting(t, e)
            && let Some(input) = self.input_pasted(t, e, m, item, depth)
        {
            return Some(input);
        }
        let kids: Vec<_> = if item {
            self.one_kid(t, e)?
        } else {
            (self.held(t, e).into_iter())
                .flat_map(|(b, kids)| {
                    kids.iter().filter_map(move |c| match c {
                        Child::Elem(x) => Some((b, *x)),
                        _ => None,
                    })
                })
                .collect()
        };
        (kids.into_iter()).find_map(|(b, x)| self.input_held(b, x, item, depth + 1))
    }
}
