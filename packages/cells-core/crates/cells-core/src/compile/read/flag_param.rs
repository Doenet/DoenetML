//! A boolean parameter of a selection (`withReplacement`, `coprime`), as the
//! DoenetML tells it at load (CHOICES-2.6): any constant, or one reference
//! to another selection of booleans.

use crate::compile::*;

/// What a boolean parameter of a selection says.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::compile) enum FlagParam {
    /// A constant, or a selection whose every option says the same.
    Known(bool),
    /// The select, by its place, whose one pick says it, and what each of
    /// its options does.
    Picked((TemplateId, ElemId), Vec<bool>),
    /// A value that isn't true or false (VALUES-1.4), its reference and
    /// the kind it is.
    Mixed(NodeId, ValueKind),
    /// A reference that names nothing.
    Nameless(NodeId),
    /// An expression of what is no constant, or a boolean that reads
    /// another selection by one, which the load can't analyse.
    NotAnalysable,
    /// One the load can't tell: a value a reader can change.
    Unknown,
}

/// A value the DoenetML tells.
#[derive(Debug, Clone, PartialEq)]
enum Told {
    Truth(bool),
    /// A number, by its text where that is known.
    Number(Option<String>),
    Text,
    /// A select's pick, by the select's place: what each option holds.
    Pick((TemplateId, ElemId), Vec<Told>),
    Unknown,
}

/// How far a value is followed through references.
const DEPTH: u8 = 32;

impl Reader<'_> {
    /// Boolean parameter `nodes`, an attribute's content written where names
    /// are read from `scope` of template `t`.
    pub(in crate::compile) fn flag_param(
        &self,
        ar: &Arenas,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> FlagParam {
        let d = self.dast;
        let nodes = self.condition_written(nodes);
        // A name nothing has is the mistake (DIAGNOSTICS-2.7).
        let nameless = |&&m: &&NodeId| {
            d.kind(m) == NodeKind::Macro
                && (d.macro_path(m).first())
                    .is_some_and(|&name| matches!(self.lookup(t, scope, name), Ok(None)))
        };
        if let Some(&m) = nodes.iter().find(nameless) {
            return FlagParam::Nameless(m);
        }
        let told = match self.lone_macro(nodes) {
            Some(m) => match self.told_by(ar, t, scope, m, DEPTH) {
                Told::Number(_) => return FlagParam::Mixed(m, ValueKind::Number),
                Told::Text => return FlagParam::Mixed(m, ValueKind::Text),
                told => told,
            },
            None if nodes
                .iter()
                .all(|&n| d.kind(n) == NodeKind::Text && d.str(n).trim().is_empty()) =>
            {
                Told::Truth(true)
            }
            None => self.told_condition(ar, t, scope, nodes, DEPTH),
        };
        match told {
            Told::Truth(b) => FlagParam::Known(b),
            Told::Pick(at, options) => {
                let says: Option<Vec<bool>> = (options.iter())
                    .map(|o| match o {
                        Told::Truth(b) => Some(*b),
                        _ => None,
                    })
                    .collect();
                match says.as_deref() {
                    Some(&[first, ref rest @ ..]) if rest.iter().all(|&b| b == first) => {
                        FlagParam::Known(first)
                    }
                    Some([_, ..]) => FlagParam::Picked(at, says.unwrap_or_default()),
                    _ => match self.lone_macro(nodes) {
                        Some(m) if options.iter().all(|o| matches!(o, Told::Number(_))) => {
                            FlagParam::Mixed(m, ValueKind::Number)
                        }
                        Some(m) if options.iter().all(|o| matches!(o, Told::Text)) => {
                            FlagParam::Mixed(m, ValueKind::Text)
                        }
                        _ => FlagParam::NotAnalysable,
                    },
                }
            }
            _ if self.lone_macro(nodes).is_none()
                || self.reads_a_selection(t, scope, nodes, DEPTH) =>
            {
                FlagParam::NotAnalysable
            }
            _ => FlagParam::Unknown,
        }
    }

    /// Condition `nodes` of an attribute as the author wrote it: the content
    /// of the `<boolean>` the load wrote of an expression
    /// (`Dast::write_conditions`).
    pub(in crate::compile) fn condition_written<'n>(&'n self, nodes: &'n [NodeId]) -> &'n [NodeId] {
        match nodes {
            &[n] if self.dast.kind(n) == NodeKind::Element && self.dast.str(n) == "boolean" => {
                self.dast.children(n)
            }
            _ => nodes,
        }
    }

    /// The one reference `nodes` are, beside blank text.
    fn lone_macro(&self, nodes: &[NodeId]) -> Option<NodeId> {
        let d = self.dast;
        let mut said = nodes
            .iter()
            .filter(|&&n| !(d.kind(n) == NodeKind::Text && d.str(n).trim().is_empty()));
        match (said.next(), said.next()) {
            (Some(&m), None) if d.kind(m) == NodeKind::Macro => Some(m),
            _ => None,
        }
    }

    /// Condition `nodes`, each reference in it the constant it names.
    fn told_condition(
        &self,
        ar: &Arenas,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
        depth: u8,
    ) -> Told {
        let d = self.dast;
        if let Some(m) = self.lone_macro(nodes) {
            return self.told_by(ar, t, scope, m, depth);
        }
        let mut text = String::new();
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Text => text.push_str(d.str(n)),
                NodeKind::Macro => match self.told_by(ar, t, scope, n, depth) {
                    Told::Truth(b) => text.push_str(if b { " true " } else { " false " }),
                    Told::Number(Some(v)) => {
                        text.push('(');
                        text.push_str(&v);
                        text.push(')');
                    }
                    _ => return Told::Unknown,
                },
                NodeKind::Element => return Told::Unknown,
                NodeKind::Other => {}
            }
        }
        match text.trim() {
            "" => Told::Truth(false),
            s if s.eq_ignore_ascii_case("true") => Told::Truth(true),
            s if s.eq_ignore_ascii_case("false") => Told::Truth(false),
            s => constant_condition(s).map_or(Told::Unknown, |v| Told::Truth(v.holds)),
        }
    }

    /// What reference `m`, read from `scope` of template `t`, names.
    fn told_by(&self, ar: &Arenas, t: TemplateId, scope: ElemId, m: NodeId, depth: u8) -> Told {
        if depth == 0 || self.dast.macro_has_index(m) {
            return Told::Unknown;
        }
        match self.literal_target(t, scope, m) {
            Some((at, x)) => self.told_of(ar, at, x, depth - 1),
            None => Told::Unknown,
        }
    }

    /// What element `x` of template `t` says.
    fn told_of(&self, ar: &Arenas, t: TemplateId, x: ElemId, depth: u8) -> Told {
        let d = self.dast;
        let row = &self.outlined(t).elems[x.index()];
        if let Body::Choice(cid) = row.body {
            let def = self.choice(cid);
            if def.reactive || def.num_to_select != Some(1) || def.follow_pick.is_some() {
                return Told::Unknown;
            }
            let options = (def.branches.iter())
                .map(|&b| {
                    self.one_shown(b)
                        .map_or(Told::Unknown, |y| self.told_of(ar, b, y, depth))
                })
                .collect();
            return Told::Pick((t, x), options);
        }
        // A clone writes nothing: what it was cloned from says it, read
        // among the clones.
        let mut node = match row.node {
            NodeId::NONE => row.source(),
            node => node,
        };
        let mut of = (t, x);
        for _ in 0..DEPTH {
            let from = &self.outlined(of.0).elems[of.1.index()];
            if node != NodeId::NONE || !from.cloned {
                break;
            }
            let Some(original) = from.extend.and_then(|p| self.static_target(ar, of.0, p)) else {
                break;
            };
            of = original;
            node = self.outlined(of.0).elems[of.1.index()].node;
        }
        let ty = row.component_type;
        // A number or a text of any kind is no boolean, whatever it says.
        let unread = || {
            // One value drawn: a letter or a number.
            if ty.tag().starts_with("select") && node != NodeId::NONE {
                let says = |name| d.attr_peek(node, name).map(|a| self.attr_text(a));
                let one = |s: Option<String>| s.is_some_and(|s| s.trim() == "1");
                if says("numToSelect").is_some_and(|s| !one(s)) {
                    return Told::Unknown;
                }
                return match says("type") {
                    Some(Some(s)) if s.trim().eq_ignore_ascii_case("letters") => Told::Text,
                    _ => Told::Number(None),
                };
            }
            match crate::components::PropType::Is(ty).value_kind() {
                Some(ValueKind::Number | ValueKind::Math) => Told::Number(None),
                Some(ValueKind::Text) => Told::Text,
                _ => Told::Unknown,
            }
        };
        let (scope, nodes) = match self.module_attr(ar, t, x) {
            Some((module, _))
                if self.outlined(t).elems[module.index()].copy == CopyKind::CopyWithState =>
            {
                return unread();
            }
            Some((_, a)) => (
                self.module_attr_scope(ar, t, x),
                d.attr_children(a).to_vec(),
            ),
            None if node == NodeId::NONE
                || d.kind(node) != NodeKind::Element
                || !matches!(d.str(node), "boolean" | "number" | "integer" | "text")
                || !d
                    .attrs(node)
                    .all(|a| matches!(d.attr_name(a), "name" | "hide" | "extend" | "copy")) =>
            {
                return unread();
            }
            None => {
                let nodes = d.children(node).to_vec();
                let blank = nodes
                    .iter()
                    .all(|&k| d.kind(k) == NodeKind::Text && d.str(k).trim().is_empty());
                match d.attr_peek(node, "extend").or(d.attr_peek(node, "copy")) {
                    Some(a) if blank => {
                        return self.single_macro(a).map_or(Told::Unknown, |m| {
                            self.told_by(ar, t, row.name_scope, m, depth)
                        });
                    }
                    Some(_) => return unread(),
                    None => (self.child_scope(t, x), nodes),
                }
            }
        };
        match ty.tag() {
            "boolean" => match self.told_condition(ar, t, scope, &nodes, depth) {
                // A number is none (VALUES-1.4): a blank, which is false.
                Told::Number(_) | Told::Text => Told::Truth(false),
                told => told,
            },
            "text" => Told::Text,
            "number" | "integer" => {
                let mut text = String::new();
                for &n in &nodes {
                    match d.kind(n) {
                        NodeKind::Text => text.push_str(d.str(n)),
                        NodeKind::Macro => match self.told_by(ar, t, scope, n, depth) {
                            Told::Number(Some(v)) => {
                                text.push('(');
                                text.push_str(&v);
                                text.push(')');
                            }
                            _ => return Told::Number(None),
                        },
                        _ => return Told::Number(None),
                    }
                }
                let v = constant_math(text.trim()).filter(|v| v.is_finite());
                Told::Number(v.map(|v| match ty.tag() {
                    "integer" => crate::program::js_round(v).to_string(),
                    _ => v.to_string(),
                }))
            }
            _ => unread(),
        }
    }

    /// The one component branch `b` shows, that of a `<group>` of one
    /// (CHOICES-1.5).
    fn one_shown(&self, b: TemplateId) -> Option<ElemId> {
        let mut x = self.one_elem(b)?;
        for _ in 0..DEPTH {
            let row = &self.outlined(b).elems[x.index()];
            if !row.component_type.plays(Role::Group)
                || row.extend.is_some()
                || !matches!(row.body, Body::Plain)
            {
                return Some(x);
            }
            let mut held = (row.children.iter())
                .filter(|c| !matches!(c, Child::Text(_)) && !self.never_shown(b, c));
            let (Some(Child::Elem(y)), None) = (held.next(), held.next()) else {
                return Some(x);
            };
            x = *y;
        }
        None
    }

    /// Whether `nodes`, or a value they name, read a selection.
    fn reads_a_selection(&self, t: TemplateId, scope: ElemId, nodes: &[NodeId], depth: u8) -> bool {
        let d = self.dast;
        depth > 0
            && nodes.iter().any(|&m| {
                if d.kind(m) != NodeKind::Macro {
                    return false;
                }
                let Some((at, x)) = self.literal_target(t, scope, m) else {
                    return false;
                };
                let row = &self.outlined(at).elems[x.index()];
                let ty = row.component_type;
                ty.chooses_at_load()
                    || ty.tag().starts_with("select")
                    || (row.node != NodeId::NONE
                        && d.kind(row.node) == NodeKind::Element
                        && self.reads_a_selection(
                            at,
                            self.child_scope(at, x),
                            d.children(row.node),
                            depth - 1,
                        ))
            })
    }
}
