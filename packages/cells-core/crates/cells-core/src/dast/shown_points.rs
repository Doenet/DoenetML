//! A point that a `<conditionalContent>` shows at times, among the points a
//! shape is given (`vertices="(2,4) (3,9) $k"`): no point while it isn't
//! shown (CHOICES-1.8), so the reference is written as one to a repeat over
//! the list of it, whose count shapes read.

use super::choice_repeats::Copier;
use super::{AttrId, Dast, NodeId, NodeKind};
use crate::components::{AttrKind, ComponentType};

/// Such a reference.
pub(super) struct ShownPoint {
    attr: AttrId,
    reference: NodeId,
    conditional: NodeId,
    /// What holds the conditional, where the repeat is written.
    parent: NodeId,
}

/// What may hold one more component, not drawn, and be as it was.
const HOLDERS: &[&str] = &["document", "setup", "graph", "section", "problem", "p"];

impl Dast {
    /// Whether the document has one.
    pub(crate) fn has_shown_points(&self) -> bool {
        !self.shown_points().is_empty()
    }

    /// The references written so.
    pub(super) fn shown_points(&self) -> Vec<ShownPoint> {
        let mut out = Vec::new();
        if !self.elements().any(|n| self.str(n) == "conditionalContent") {
            return out;
        }
        let named = self.named_elements();
        for shape in self.elements() {
            let Some(ty) = ComponentType::from_tag(self.str(shape)) else {
                continue;
            };
            for decl in ty.def().attributes {
                let AttrKind::Points { live, first, .. } = decl.kind else {
                    continue;
                };
                let Some(attr) = self.attr_peek(shape, decl.name) else {
                    continue;
                };
                let kids = self.attr_children(attr);
                let mut found = (kids.iter().enumerate())
                    .filter_map(|(i, &k)| Some((i, k, self.shows_a_point(k, &named)?)));
                // A shape reads one of a live count, the last but for one
                // over a repeat's points.
                let (Some((i, reference, conditional)), None) = (found.next(), found.next()) else {
                    continue;
                };
                let last = kids[i + 1..]
                    .iter()
                    .all(|&k| self.kind(k) == NodeKind::Text && self.str(k).trim().is_empty());
                // Not one in a tuple's coordinates.
                let open = (kids[..i].iter())
                    .filter(|&&k| self.kind(k) == NodeKind::Text)
                    .flat_map(|&k| self.str(k).chars())
                    .fold(0, |d, c| d + i32::from(c == '(') - i32::from(c == ')'));
                let reads = ty.over_iterations().is_some() || last && (live || first.is_some());
                if open != 0 || !reads {
                    continue;
                }
                let parent = self.elements().chain([Dast::ROOT]).find(|&n| {
                    (n == Dast::ROOT || HOLDERS.contains(&self.str(n)))
                        && self.children(n).contains(&conditional)
                });
                if let Some(parent) = parent {
                    out.push(ShownPoint {
                        attr,
                        reference,
                        conditional,
                        parent,
                    });
                }
            }
        }
        out
    }

    /// The conditional reference `m` names, each case of which holds a point
    /// or nothing, and one at times none.
    fn shows_a_point(&self, m: NodeId, named: &[(&str, NodeId)]) -> Option<NodeId> {
        if self.kind(m) != NodeKind::Macro || self.is_function_macro(m) {
            return None;
        }
        let n = self.one_named(m, named)?;
        let point = |k: NodeId| {
            let k = match self.kind(k) {
                NodeKind::Macro => self.one_named(k, named),
                _ => Some(k),
            };
            k.is_some_and(|k| self.str(k) == "point")
        };
        let held =
            (self.str(n) == "conditionalContent" && !self.always(n)).then(|| self.cases_hold(n))?;
        (held.iter().any(|(_, kids)| !kids.is_empty())
            && (held.iter()).all(|(_, kids)| match kids[..] {
                [] => true,
                [k] => point(k),
                _ => false,
            }))
        .then_some(n)
    }
}

impl Copier<'_> {
    /// Writes the list and the repeat beside the conditional, and has the
    /// shape read the repeat.
    pub(super) fn point_as_repeat(&mut self, s: &ShownPoint, k: usize) {
        let m = s.reference;
        let d = self.d;
        let [list, repeat, value] =
            ["List", "Repeat", "Value"].map(|x| self.b.intern(&format!("_shownPoint{x}{k}")));
        let conditional = self
            .b
            .intern(d.written_name(s.conditional).unwrap_or_default());
        let reference = |w: &mut Self, name| {
            let r = w.b.macro_(vec![(name, Vec::new())]);
            w.wrote(r, m)
        };
        let (shown, over, of) = (
            reference(self, conditional),
            reference(self, list),
            reference(self, value),
        );
        let element = |w: &mut Self, tag: &str, attrs: Vec<(&str, NodeId)>, kids: &[NodeId]| {
            let attrs = (attrs.into_iter())
                .map(|(name, v)| (w.b.intern(name), vec![v]))
                .collect();
            let tag = w.b.intern(tag);
            let e = w.b.element(tag, attrs, kids);
            w.wrote(e, m)
        };
        let word = |w: &mut Self, s| {
            let t = w.b.leaf(NodeKind::Text, s);
            w.wrote(t, m)
        };
        let point = self.b.intern("point");
        let (list, name, value) = (word(self, list), word(self, repeat), word(self, value));
        let ty = word(self, point);
        let list = element(self, "list", vec![("name", list), ("type", ty)], &[shown]);
        let point = element(self, "point", vec![("extend", of)], &[]);
        let attrs = vec![("name", name), ("for", over), ("valueName", value)];
        let made = element(self, "repeat", attrs, &[point]);
        let setup = element(self, "setup", Vec::new(), &[list, made]);
        let kids = [self.b.dast.children(s.parent), &[setup]].concat();
        self.b.set_children(s.parent, &kids);
        let read = reference(self, repeat);
        let made = &mut self.b.dast;
        let at = made.attr_c_start[s.attr.index()] as usize;
        let kids = &mut made.children[at..at + made.attr_c_count[s.attr.index()] as usize];
        if let Some(k) = kids.iter_mut().find(|k| **k == m) {
            *k = read;
        }
    }
}
