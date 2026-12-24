//! A property after a choice whose branches each give it in their own way
//! (`$cc.x` of a point in one case and a text in another, LISTS-2.4,
//! #4514): an element made in each branch for it, under a name no author
//! can write, which a reference reads as an interface name.

use super::*;
use crate::compile::BranchProp;
use crate::compile::read::Typed;
use crate::components::PropType;

/// What a branch gives for a property of its one component.
enum Given {
    /// The property, of a type.
    Is(RefId, ComponentType),
    /// A blank: its component has the property, a coordinate, which its
    /// value has none of.
    Blank,
    /// The branch holds nothing, or an element in error.
    Nothing,
    /// Its component, of the tag, has no such property.
    Lacks(Box<str>),
    /// One this core does not read this way yet.
    Unread,
}

impl Outlining<'_> {
    /// Make what each property read after a choice needs, for the choices
    /// from `from` on. A property every branch's component has in one type
    /// is read through the choice as it is; one no branch's has stays the
    /// error of a name that names nothing.
    pub(super) fn make_branch_props(&mut self, from: usize) {
        if self.settled.choices.len() <= from {
            return;
        }
        // Each name written after another in a reference, with the first
        // place it is written after a name that may stand for a choice.
        let d = self.dast;
        let wrappers = self.wrapper_names();
        let mut read: Vec<(Box<str>, NodeId, usize)> = Vec::new();
        for k in 0..d.len() {
            let m = NodeId::from_index(k);
            if d.kind(m) != NodeKind::Macro {
                continue;
            }
            let names = d.macro_path(m);
            for i in 1..names.len() {
                let name = d.strings.get(names[i]).trim();
                let after = self.settled.names.id_of(d, names[i - 1]);
                if after.is_some_and(|id| wrappers.contains(&id))
                    && !read.iter().any(|(n, ..)| **n == *name)
                {
                    read.push((name.into(), m, i));
                }
            }
        }
        if read.is_empty() {
            return;
        }
        for c in from..self.settled.choices.len() {
            for (name, m, i) in &read {
                self.make_branch_prop(ChoiceId::from_index(c), name, *m, *i);
            }
        }
    }

    /// The names of the elements that may stand for a choice, or hold one a
    /// reference reads through: choices, groups, repeats, and copies of
    /// them.
    fn wrapper_names(&self) -> HashSet<NameId> {
        let mut out = HashSet::default();
        for tpl in &self.settled.templates {
            for el in &tpl.elems {
                if el.name != StrId::NONE
                    && (el.component_type.plays(Role::Group)
                        || !matches!(el.body, Body::Plain)
                        || el.component_type.structure_kind().is_some())
                    && let Some(id) = self.settled.names.id_of(self.dast, el.name)
                {
                    out.insert(id);
                }
            }
        }
        out
    }

    /// Make property `name`, written at place `i` of reference `m`, of what
    /// each branch of choice `cid` holds, where they give it differently.
    fn make_branch_prop(&mut self, cid: ChoiceId, name: &str, m: NodeId, i: usize) {
        let key = (cid, Box::from(name));
        if self.settled.branch_props.contains_key(&key) {
            return;
        }
        let def = &self.settled.choices[cid.index()];
        let branches = def.branches.clone();
        let (at, el) = (
            def.at,
            &self.settled.templates[def.at.0.index()].elems[def.at.1.index()],
        );
        if branches.is_empty()
            || self.tables[at.0.index()].is_box(at.1)
            || el.component_type.prop_index(name).is_some()
            || crate::components::derived::of_every_type(name)
            || self.rd().iface_step(cid, name, name).is_ok()
        {
            return;
        }
        let warned = self.ar.warnings.len();
        let given: Vec<Given> = branches
            .iter()
            .map(|&b| self.given_by(b, name, m, i))
            .collect();
        // Planned again, for a reference that reads it, with its warnings.
        self.ar.warnings.truncate(warned);
        let types: Vec<ComponentType> = given
            .iter()
            .filter_map(|g| match g {
                Given::Is(_, ty) => Some(*ty),
                Given::Blank => ComponentType::from_tag("math"),
                _ => None,
            })
            .collect();
        if types.is_empty() || given.iter().any(|g| matches!(g, Given::Unread)) {
            for g in &given {
                if let Given::Is(p, _) = *g {
                    self.unplan(p);
                }
            }
            return;
        }
        let joined = crate::components::types::join(&types);
        let text: Box<str> = format!(".{name}").into();
        let names = &mut self.settled.names;
        let id = match names.ids.get(&text) {
            Some(&id) => id,
            None => {
                let id = NameId::from_index(names.texts.len());
                names.ids.insert(text.clone(), id);
                names.texts.push(text);
                id
            }
        };
        let lacked = given.iter().find_map(|g| match g {
            Given::Lacks(tag) => Some(tag.clone()),
            _ => None,
        });
        for (&b, g) in branches.iter().zip(&given) {
            let (p, ty) = match *g {
                Given::Is(p, ty) => (p, ty),
                _ => (
                    self.ar.push_ref(RefPlan {
                        then: None,
                        hops: 0,
                        steps: vec![Step::Nothing],
                        prop: None,
                        entries: Vec::new(),
                        display: RefDisplay::Written,
                        node: m,
                    }),
                    joined.unwrap_or(types[0]),
                ),
            };
            let x = self.add_synthetic(b, ty, StrId::NONE);
            self.outlined_mut(b).elems[x.index()].extend = Some(p);
            self.work.to_plan.push((b, x));
            self.settled.branch_prop_elems.insert((b, x));
            self.settled.names.by_scope.insert((b, ROOT_SCOPE, id), x);
        }
        self.settled
            .branch_props
            .insert(key, BranchProp { id, lacked });
    }

    /// Make reference `p`, planned to see what it reads and read by nothing,
    /// name nothing, so no later stage reports it. It keeps its place: a
    /// clone made as it was planned may hold a reference planned before it.
    fn unplan(&mut self, p: RefId) {
        let plan = &mut self.ar.refs[p.index()];
        plan.steps = vec![Step::Nothing];
        plan.prop = None;
        plan.entries.clear();
        plan.then = None;
        plan.node = NodeId::NONE;
    }

    /// Whether `p` ends at an interface name that is an input.
    fn names_an_input(&self, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        let Some(Step::Iface(cid, path)) = plan.steps.last() else {
            return false;
        };
        plan.prop.is_none()
            && plan.entries.is_empty()
            && self.settled.choices[cid.index()].branches.iter().any(|&b| {
                matches!(self.rd().iface_hit(b, path), NameHit::One(x)
                    if self.outlined(b).elems[x.index()].component_type.is_input())
            })
    }

    /// What branch `b` gives for property `name`, written at place `i` of
    /// reference `m`.
    fn given_by(&mut self, b: TemplateId, name: &str, m: NodeId, i: usize) -> Given {
        let blank =
            |c: &Child| matches!(c, Child::Text(s) if self.dast.strings.get(*s).trim().is_empty());
        if self.outlined(b).children.iter().all(blank) {
            return Given::Nothing;
        }
        let Some(x) = self.rd().one_elem(b) else {
            return Given::Unread;
        };
        // Beside text, it is one of several (LISTS-2.4).
        if self
            .outlined(b)
            .children
            .iter()
            .filter(|c| !blank(c))
            .count()
            != 1
        {
            return Given::Unread;
        }
        let ty = self.outlined(b).elems[x.index()].component_type;
        if ty.plays(Role::Refused) {
            return Given::Nothing;
        }
        let planned = self.with_clones(|cp| {
            Reader::new(cp.dast, &cp.settled).plan_prop_of(&mut cp.ar, b, x, m, i)
        });
        match planned {
            // An input a nested choice names (`$dd.mi`, of `$dd.ee.mi`):
            // the component, not its value, which is what is read here.
            Ok(p) if self.names_an_input(p) => {
                self.unplan(p);
                Given::Unread
            }
            Ok(p) => {
                let given = match self.rd().ref_type(&self.ar, b, p) {
                    Typed::Is(PropType::Is(ty)) if ty.copyable() && !ty.symbolic() => {
                        return Given::Is(p, ty);
                    }
                    Typed::Missing => Given::Nothing,
                    _ => Given::Unread,
                };
                self.unplan(p);
                given
            }
            // A coordinate of a math written with none: a property maths
            // have, blank here.
            Err(Error::UnknownProp { .. })
                if ty.resolve_prop("entries").is_some()
                    && crate::compile::read::names_an_entry(name) =>
            {
                Given::Blank
            }
            // A value's own text, read of the type by another way. A text
            // has no LaTeX (#4378).
            Err(Error::UnknownProp { .. } | Error::PathTooDeep(_))
                if matches!(name, "latex" | "text" | "value" | "number")
                    && PropType::Is(ty)
                        .value_kind()
                        .is_some_and(|k| k != ValueKind::Text) =>
            {
                Given::Unread
            }
            Err(Error::UnknownProp { .. } | Error::CollectionHasNoProp { .. }) => {
                // The tag as written (`<list>`), where an author wrote it.
                let node = self.outlined(b).elems[x.index()].node;
                let written =
                    node != NodeId::NONE && self.dast.kind(node) == crate::dast::NodeKind::Element;
                Given::Lacks(if written {
                    self.dast.str(node).into()
                } else {
                    ty.tag().into()
                })
            }
            Err(_) => Given::Unread,
        }
    }
}
