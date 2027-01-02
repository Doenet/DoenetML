//! A property after a choice whose branches each give it in their own way
//! (`$cc.x` of a point in one case and a text in another, LISTS-2.4,
//! #4514): an element made in each branch for it, under a name no author
//! can write, which a reference reads as an interface name.

use super::*;
use crate::compile::read::{Description, Typed, Written, description_name, response_names};
use crate::compile::{BranchItem, BranchProp, OrderedList};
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
        let refused = self.refused_refs();
        let mut read: Vec<(Box<str>, NodeId, usize)> = Vec::new();
        for k in 0..d.len() {
            let m = NodeId::from_index(k);
            if d.kind(m) != NodeKind::Macro || refused.contains(&m) {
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

    /// The references that are an error already, or that the element holding
    /// them is: nothing is made for one, as nothing reads it.
    fn refused_refs(&self) -> HashSet<NodeId> {
        let d = self.dast;
        let mut out: HashSet<NodeId> = self
            .boxes
            .naming_nothing
            .iter()
            .flat_map(|refs| refs.iter().copied())
            .collect();
        #[allow(clippy::iter_over_hash_type, reason = "each adds to a set")]
        for &n in self.boxes.prior {
            out.insert(n);
            if d.kind(n) == NodeKind::Element {
                out.extend(d.children(n));
                out.extend(d.attrs(n).flat_map(|a| d.attr_children(a)));
            }
        }
        out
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
            || (el.component_type.prop_index(name).is_some()
                && !self.rd().counts_what_it_shows(at.0, at.1, name))
            || crate::components::derived::of_every_type(name)
            || !matches!(
                self.rd().iface_step(cid, name, name),
                Err(Error::UnknownName(_))
            )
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
        let id = self.made_name(format!(".{name}"));
        let lacked = given.iter().find_map(|g| match g {
            Given::Lacks(tag) => Some(tag.clone()),
            _ => None,
        });
        self.make_in_branches(&branches, &given, joined.unwrap_or(types[0]), id, m);
        self.settled
            .branch_props
            .insert(key, BranchProp { id, lacked });
    }

    /// Make, for the conditionals from `from` on whose cases each hold one
    /// math or text, not all one type, and which a math reads bare (`<math>$cc</math>`),
    /// a math in each case extending what it holds: the math reads the
    /// case shown through it, a text read as a math (CHOICES-1.8, #5017).
    pub(super) fn make_case_maths(&mut self, from: usize) {
        if self.settled.choices.len() <= from {
            return;
        }
        let d = self.dast;
        // The names read bare in a math or a number, with where each is first.
        let mut bare: Vec<(Box<str>, NodeId)> = Vec::new();
        for k in 0..d.len() {
            let n = NodeId::from_index(k);
            if d.kind(n) != NodeKind::Element || !matches!(d.str(n), "math" | "number") {
                continue;
            }
            for &c in d.children(n) {
                if d.kind(c) == NodeKind::Macro
                    && let [.., name] = d.macro_path(c)
                    && !d.macro_ends_in_index(c)
                {
                    let name = d.strings.get(*name).trim();
                    if !bare.iter().any(|(b, _)| **b == *name) {
                        bare.push((name.into(), c));
                    }
                }
            }
        }
        if bare.is_empty() && self.settled.word_cases.is_empty() {
            return;
        }
        let [Some(math), Some(text), Some(latex)] =
            ["math", "text", "latex"].map(ComponentType::from_tag)
        else {
            return;
        };
        for c in from..self.settled.choices.len() {
            let cid = ChoiceId::from_index(c);
            let def = &self.settled.choices[c];
            let (at, branches) = (def.at, def.branches.clone());
            if !def.reactive || branches.is_empty() || self.tables[at.0.index()].is_box(at.1) {
                continue;
            }
            let el = &self.settled.templates[at.0.index()].elems[at.1.index()];
            if el.name == StrId::NONE {
                continue;
            }
            let name = d.strings.get(el.name).trim();
            // One of words alone is a math only where a condition compares
            // it with one (#5628).
            let words = self.settled.word_cases.contains(&cid);
            let m = match words {
                true => self.in_a_condition(name),
                false => (bare.iter().find(|(b, _)| **b == *name)).map(|&(_, m)| m),
            };
            let Some(m) = m else {
                continue;
            };
            let xs: Option<Vec<ElemId>> = branches
                .iter()
                .map(|&b| {
                    let x = self.rd().one_elem(b)?;
                    let ty = self.outlined(b).elems[x.index()].component_type;
                    (ty == math || ty == text || ty == latex).then_some(x)
                })
                .collect();
            let Some(xs) = xs else { continue };
            // A latex and a text are one type, a text, which isn't read as
            // the math the latex is (#5615).
            let types: Vec<_> = (branches.iter().zip(&xs))
                .map(|(&b, x)| self.outlined(b).elems[x.index()].component_type)
                .collect();
            if !words
                && !crate::components::types::latex_among_texts(&types)
                && self.rd().branches_type(&branches).is_some()
            {
                continue;
            }
            let given: Vec<Given> = xs
                .iter()
                .zip(&branches)
                .map(|(&x, &b)| {
                    // A text's value, which a math reads as a math.
                    let ty = self.outlined(b).elems[x.index()].component_type;
                    let prop = (ty == text)
                        .then(|| ty.default_sel().map(|sel| RefProp::of(ty, sel)))
                        .flatten()
                        .or_else(|| (ty == latex).then(|| RefProp::named(ty, "math")).flatten());
                    let p = self.ar.push_ref(RefPlan {
                        then: None,
                        hops: 0,
                        steps: vec![Step::Elem(x)],
                        prop,
                        entries: Vec::new(),
                        display: RefDisplay::Written,
                        node: m,
                    });
                    Given::Is(p, math)
                })
                .collect();
            let id = self.made_name(".=math".into());
            self.make_in_branches(&branches, &given, math, id, m);
            self.settled.case_maths.insert(cid, id);
        }
    }

    /// Make, for the conditionals from `from` on that a tag is made from
    /// and that hold nothing in a case, or only what is in error, while the
    /// others each hold one component, of types that join: in each of those
    /// an element extending it, and in that one a blank, which the tag
    /// extends through the case shown (LISTS-2.4, #5009). An input is of
    /// its value's type beside another case's math, or a case in error, for
    /// a tag that is no input (REFERENCES-2.2).
    pub(super) fn make_case_ones(&mut self, from: usize) {
        let d = self.dast;
        for c in from..self.settled.choices.len() {
            let cid = ChoiceId::from_index(c);
            let at = self.settled.choices[c].at;
            if self.tables[at.0.index()].is_box(at.1) || self.case_ones_of(cid).is_none() {
                continue;
            }
            // Where a tag is made from it, the first such reference.
            let name = self.settled.templates[at.0.index()].elems[at.1.index()].name;
            let made_from = |m: &NodeId| {
                name != StrId::NONE
                    && d.kind(*m) == NodeKind::Macro
                    && !d.macro_has_index(*m)
                    && (d.macro_path(*m).last())
                        .is_some_and(|&n| d.strings.get(n).trim() == d.strings.get(name).trim())
            };
            let made: Vec<(NodeId, NodeId)> = (NodeId::below(d.len()))
                .filter(|&n| d.kind(n) == NodeKind::Element && d.copy_kind(n).is_some())
                .filter_map(|n| {
                    (d.attrs(n)
                        .filter(|&a| crate::dast::is_extend_attr(d.attr_name(a))))
                    .find_map(|a| d.attr_children(a).iter().copied().find(made_from))
                    .map(|m| (n, m))
                })
                .collect();
            let Some(&(_, m)) = made.first() else {
                continue;
            };
            let an_input = |&(n, _): &(NodeId, NodeId)| {
                ComponentType::from_tag(d.str(n)).is_some_and(ComponentType::is_input)
            };
            self.make_case_one(cid, m, !made.iter().any(an_input));
        }
    }

    /// The one component of each case of conditional `cid` and its type,
    /// None for a case that holds nothing or only what is in error; None
    /// where no case is either, and the cases' components are of types that
    /// join, or none is an input: what [`Self::make_case_ones`] makes
    /// nothing for.
    fn case_ones_of(&self, cid: ChoiceId) -> Option<Vec<Option<(ElemId, ComponentType)>>> {
        let (rd, def) = (self.rd(), &self.settled.choices[cid.index()]);
        if !def.reactive {
            return None;
        }
        let decides = |b: TemplateId| !rd.shows_nothing(b) && !rd.holds_only_an_error(b);
        let deciding: Vec<TemplateId> = (def.branches.iter().copied())
            .filter(|&b| decides(b))
            .collect();
        let joined = rd.branches_type(&deciding).is_some();
        let all = deciding.len() == def.branches.len();
        if deciding.is_empty() || all && joined {
            return None;
        }
        let ones: Vec<Option<(ElemId, ComponentType)>> = (def.branches.iter())
            .map(|b| {
                if !deciding.contains(b) {
                    return Some(None);
                }
                let x = rd.one_elem(*b)?;
                let x = rd.stands_in_element(*b, x).unwrap_or(x);
                Some(Some((x, rd.elem_author_type(*b, x)?)))
            })
            .collect::<Option<_>>()?;
        let an_input = ones.iter().flatten().any(|(_, ty)| ty.is_input());
        (an_input || joined && !all).then_some(ones)
    }

    /// Make the component a tag is made from in each case of conditional
    /// `cid`, for reference `m` ([`Self::make_case_ones`]), an input's its
    /// value where `by_value`.
    pub(super) fn make_case_one(&mut self, cid: ChoiceId, m: NodeId, by_value: bool) {
        let Some(ones) = self.case_ones_of(cid) else {
            return;
        };
        let read = |ty: ComponentType| -> Option<(ComponentType, Option<RefProp>)> {
            if !by_value || !ty.is_input() {
                return Some((ty, None));
            }
            let value = RefProp::named(ty, ty.default_prop()?)?;
            match ty.sel_type(value.sel)? {
                PropType::Is(of) => Some((of, Some(value))),
                _ => None,
            }
        };
        let types: Option<Vec<ComponentType>> = (ones.iter().flatten())
            .map(|&(_, ty)| Some(read(ty)?.0))
            .collect();
        let joined = types.and_then(|types| crate::components::types::join(&types));
        let Some(ty) = joined.filter(|ty| !ty.container()) else {
            return;
        };
        let given: Vec<Given> = (ones.into_iter())
            .map(|one| {
                let Some((x, (ty, prop))) = one.and_then(|(x, ty)| Some((x, read(ty)?))) else {
                    return Given::Nothing;
                };
                let p = self.ar.push_ref(RefPlan {
                    then: None,
                    hops: 0,
                    steps: vec![Step::Elem(x)],
                    prop,
                    entries: Vec::new(),
                    display: RefDisplay::Written,
                    node: m,
                });
                Given::Is(p, ty)
            })
            .collect();
        let branches = self.settled.choices[cid.index()].branches.clone();
        let id = self.made_name(".=one".into());
        self.make_in_branches(&branches, &given, ty, id, m);
        self.settled.case_ones.insert(cid, id);
    }

    /// Name, in each case or option of the choices from `from` on, the title,
    /// caption or short description it gives what holds the choice, where
    /// some give one: `$s.title` reads that of the one shown through it
    /// (REFERENCES-1.7, PLACEMENT-1.1), and in one that gives none what the
    /// holder's is without one (`Section 1`).
    pub(super) fn name_case_descriptions(&mut self, from: usize) {
        for c in from..self.settled.choices.len() {
            let at = self.settled.choices[c].at;
            let branches = self.settled.choices[c].branches.clone();
            for &ty in crate::components::DESCRIBED_THROUGH {
                let rd = self.rd();
                let found: Option<Vec<Option<ElemId>>> = (branches.iter())
                    .map(|&b| match rd.description(b, &rd.outlined(b).children, ty) {
                        Description::Written(x) => Some(Some(x)),
                        Description::Nothing => Some(None),
                        _ => None,
                    })
                    .collect();
                let Some(found) = found.filter(|f| f.iter().any(Option::is_some)) else {
                    continue;
                };
                let mut holder = None;
                if found.contains(&None) {
                    holder = rd.described_alone_by(at, ty);
                    if holder.is_none() || !self.dast.mentions_part(ty.tag()) {
                        continue;
                    }
                }
                let id = self.made_name(description_name(ty));
                for (&b, x) in branches.iter().zip(found) {
                    let x = match (x, holder) {
                        (Some(x), _) => x,
                        (None, Some(holder)) => self.make_undescribed(b, holder, ty),
                        (None, None) => continue,
                    };
                    let by_scope = &mut self.settled.names.by_scope;
                    by_scope.insert((b, ROOT_SCOPE, id), x);
                }
            }
        }
    }

    /// Make in branch `b`, shown nowhere, a `ty` (a title) that holds what
    /// `holder`'s is where nothing written gives it one: its own prop of
    /// that name, or nothing where it has none.
    fn make_undescribed(
        &mut self,
        b: TemplateId,
        (t, e): (TemplateId, ElemId),
        ty: ComponentType,
    ) -> ElemId {
        let of = self.outlined(t).elems[e.index()].component_type;
        let hops = self.rd().hops_to(b, t);
        let made = self.add_synthetic(b, ty, StrId::NONE);
        if let (Some(sel), Some(hops)) = (of.resolve_prop(ty.tag()), hops) {
            let p = self.ar.push_ref(RefPlan {
                then: None,
                hops,
                steps: vec![Step::Elem(e)],
                prop: Some(RefProp::of(of, sel)),
                entries: Vec::new(),
                display: RefDisplay::Written,
                node: NodeId::NONE,
            });
            let x = self
                .push_elem(b, NodeId::NONE, Role::TextValue.ty(), StrId::NONE, made)
                .expect("it has no name");
            self.outlined_mut(b).elems[x.index()].extend = Some(p);
            self.settled.branch_prop_elems.insert((b, x));
            self.outlined_mut(b).elems[made.index()].children = vec![Child::Elem(x)];
            self.work.to_plan.push((b, x));
        }
        self.work.to_plan.push((b, made));
        made
    }

    /// Make, for the choices from `from` on whose text what holds them reads
    /// (a `<p>`'s or an `<li>`'s where the document reads a `text`, a
    /// `<choice>`'s always), a text in each case or option: its content as
    /// it shows (CHOICES-1.3, INHERITANCE-1.12), planned there as the text
    /// of a `<p>` holding it would be. The text of a select's holder reads
    /// those of its picks, which only the build knows.
    pub(super) fn make_case_texts(&mut self, from: usize) {
        let mut text_read = None;
        for c in from..self.settled.choices.len() {
            let def = &self.settled.choices[c];
            let (mut at, branches) = (def.at, def.branches.clone());
            if branches.is_empty() || self.tables[at.0.index()].is_box(at.1) {
                continue;
            }
            // Cases of words and references are read where they stand.
            let plain = |&b: &TemplateId| {
                let tpl = self.outlined(b);
                tpl.children.iter().all(|ch| match *ch {
                    Child::Elem(x) => {
                        let el = &tpl.elems[x.index()];
                        let made = el.node == NodeId::NONE;
                        made && matches!(el.children[..], [Child::Text(_)])
                            || self.rd().is_words_alone(el)
                    }
                    Child::Text(_) | Child::Macro(_) => true,
                })
            };
            if def.reactive && branches.iter().all(plain) {
                continue;
            }
            let (mut in_text, mut in_choice) = (false, false);
            while let Some((t, e)) = self.rd().outlined_around(at) {
                let ty = self.outlined(t).elems[e.index()].component_type;
                in_choice |= ty.plays(Role::Choice);
                in_text |= ty.container() && ty.prop_index("text").is_some();
                at = (t, e);
            }
            let read = in_choice
                || in_text
                    && *text_read.get_or_insert_with(|| crate::compile::text_in_path(self.dast));
            if !read {
                continue;
            }
            let id = self.made_name(".=text".into());
            let (t, e) = self.settled.choices[c].at;
            let el = &self.outlined(t).elems[e.index()];
            let written = match el.node {
                NodeId::NONE => el.source(),
                node => node,
            };
            for b in branches {
                let x = self.add_synthetic(b, Role::TextValue.ty(), StrId::NONE);
                // Where what it leaves out is said.
                self.outlined_mut(b).elems[x.index()].set_source(written);
                self.work.to_plan.push((b, x));
                self.settled.case_text_elems.insert((b, x));
                self.settled.names.by_scope.insert((b, ROOT_SCOPE, id), x);
            }
            self.settled.case_texts.insert(ChoiceId::from_index(c), id);
        }
    }

    /// The first reference that names `name` whole in a condition: in a
    /// `<when>` or a `<boolean>`, or in an attribute.
    fn in_a_condition(&self, name: &str) -> Option<NodeId> {
        let d = self.dast;
        let names = |&m: &NodeId| {
            d.kind(m) == NodeKind::Macro
                && !d.macro_ends_in_index(m)
                && matches!(d.macro_path(m), [.., part] if d.strings.get(*part).trim() == name)
        };
        (0..d.len()).map(NodeId::from_index).find_map(|n| {
            if d.kind(n) != NodeKind::Element {
                return None;
            }
            let content = match d.str(n) {
                "when" | "boolean" => d.children(n),
                _ => &[],
            };
            (content.iter().copied().find(names)).or_else(|| {
                d.attrs(n)
                    .filter(|&a| !crate::dast::is_extend_attr(d.attr_name(a)))
                    .find_map(|a| d.attr_children(a).iter().copied().find(names))
            })
        })
    }

    /// The name-table id of `text`, a name no author can write.
    fn made_name(&mut self, text: String) -> NameId {
        let text: Box<str> = text.into();
        let names = &mut self.settled.names;
        if let Some(&id) = names.ids.get(&text) {
            return id;
        }
        let id = NameId::from_index(names.texts.len());
        names.ids.insert(text.clone(), id);
        names.texts.push(text);
        id
    }

    /// Make an element named `id` in each of `branches`, extending what
    /// `given` has for it, or nothing, of type `blank`, for reference `m`.
    fn make_in_branches(
        &mut self,
        branches: &[TemplateId],
        given: &[Given],
        blank: ComponentType,
        id: NameId,
        m: NodeId,
    ) {
        for (&b, g) in branches.iter().zip(given) {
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
                    blank,
                ),
            };
            let x = self.add_synthetic(b, ty, StrId::NONE);
            self.outlined_mut(b).elems[x.index()].extend = Some(p);
            self.work.to_plan.push((b, x));
            self.settled.branch_prop_elems.insert((b, x));
            self.settled.names.by_scope.insert((b, ROOT_SCOPE, id), x);
        }
    }

    /// Make what each path of names read through a choice in a branch of
    /// another names (`$cc.dd.w`, `$cc.w` or `$w` of a `w` inside `dd`,
    /// CHOICES-1.5), or in a list a branch's list extends (`$cc.Q.h`,
    /// #4437), for the choices from `from` on: in each branch an
    /// element extending the component, where the inner choice is no
    /// stand-in for it.
    pub(super) fn make_inner_names(&mut self, from: usize) {
        let d = self.dast;
        // The choices with a choice in a branch, inner ones first, as they
        // were outlined.
        let outer: Vec<ChoiceId> = (from..self.settled.choices.len())
            .map(ChoiceId::from_index)
            .filter(|cid| {
                let def = &self.settled.choices[cid.index()];
                !self.tables[def.at.0.index()].is_box(def.at.1)
                    && def.branches.iter().any(|&b| {
                        self.outlined(b).elems.iter().any(|el| {
                            matches!(el.body, Body::Choice(_)) || self.extends_a_value(el)
                        })
                    })
            })
            .collect();
        if outer.is_empty() {
            return;
        }
        let refused = self.refused_refs();
        for cid in outer {
            let (at, e) = self.settled.choices[cid.index()].at;
            let inside = self.written_inside(self.source_node(at, e));
            for k in 0..d.len() {
                let m = NodeId::from_index(k);
                if d.kind(m) != NodeKind::Macro || refused.contains(&m) {
                    continue;
                }
                let names = d.macro_path(m);
                let parts: Vec<_> = d.macro_parts(m).collect();
                // One written inside the choice finds a name of its own case
                // there, not through the choice.
                for i in usize::from(inside.contains(&m))..names.len() {
                    let mut path = Vec::new();
                    for j in i..names.len() {
                        if d.part_indices(parts[j]).next().is_some() {
                            break;
                        }
                        let Some(id) = self.settled.names.id_of(d, names[j]) else {
                            break;
                        };
                        path.push(id);
                        if self
                            .settled
                            .inner_names
                            .contains_key(&(cid, path.as_slice().into()))
                        {
                            break;
                        }
                        let branches = &self.settled.choices[cid.index()].branches;
                        if branches
                            .iter()
                            .any(|&b| self.rd().through_inner_choice(b, &path))
                            && self.make_inner_name(cid, &path, m, i)
                        {
                            break;
                        }
                        // A property after a choice in a branch that
                        // stands for the one component each of its
                        // branches has of the name (`$P.x`, #4598) is
                        // that component's, read in each.
                        if j + 1 < names.len()
                            && (self.settled.choices[cid.index()].branches.iter())
                                .any(|&b| self.rd().through_inner_stand_in(b, &path, names[j + 1]))
                            && self.make_inner_name(cid, &path, m, i)
                        {
                            break;
                        }
                        if self
                            .rd()
                            .names_in_what_is_extended(&self.ar, cid, &path, names[j])
                            && self.make_inner_parts(cid, &path, m, i)
                        {
                            break;
                        }
                    }
                }
            }
        }
    }

    /// Make the list of the collection each case or option of a choice
    /// names, where a list reads that name whole (`<list extend="$cc.x"/>`,
    /// LISTS-1.8, #3840): `<list extend="$x"/>` in each, not shown. Where
    /// each names a list of values, those are read as they are.
    pub(super) fn make_case_lists(&mut self, from: usize) {
        let d = self.dast;
        let Some(made) = d.case_lists() else {
            return;
        };
        self.make_whole_lists(&made.wholes, from);
        let single: Vec<StrId> = (made.lists.iter())
            .filter_map(|(path, _)| match path[..] {
                [name] => Some(name),
                _ => None,
            })
            .collect();
        for name in single {
            for cid in (from..self.settled.choices.len()).map(ChoiceId::from_index) {
                self.make_ordered_list(cid, name);
                self.make_named_value(cid, name);
            }
        }
        self.make_lists_of_copies(from);
        let refused = self.refused_refs();
        // Where each reference a list reads is written.
        let mut readers = Vec::new();
        for (t, tpl) in self.settled.templates.iter().enumerate() {
            for el in &tpl.elems {
                if el.node == NodeId::NONE || d.kind(el.node) != NodeKind::Element {
                    continue;
                }
                let extended = d
                    .attr_peek(el.node, "extend")
                    .map_or(&[][..], |a| d.attr_children(a));
                for &m in d.children(el.node).iter().chain(extended) {
                    if made.reads.contains(&m) && !refused.contains(&m) {
                        readers.push((TemplateId::from_index(t), el.name_scope, m));
                    }
                }
            }
        }
        for (t, scope, m) in readers {
            let n = self.ar.refs.len();
            let warned = self.ar.warnings.len();
            let planned =
                Reader::new(self.dast, &self.settled).plan_ref_naming(&mut self.ar, t, scope, m);
            let named = planned.ok().and_then(|p| {
                let plan = &self.ar.refs[p.index()];
                match plan.steps.last() {
                    Some(Step::Iface(cid, path))
                        if plan.prop.is_none() && plan.entries.is_empty() =>
                    {
                        Some((*cid, path.clone()))
                    }
                    _ => None,
                }
            });
            self.ar.warnings.truncate(warned);
            self.ar.truncate_refs(n);
            let Some((cid, path)) = named else { continue };
            if !self.settled.case_lists.contains_key(&(cid, path.clone())) {
                self.make_case_list(cid, path, false);
            }
        }
    }

    /// Make in each choice from `from` on, a copy of one before it (a module
    /// copy's), the lists made in that one's cases.
    fn make_lists_of_copies(&mut self, from: usize) {
        for k in from..self.settled.choices.len() {
            let node_of = |cid: usize| {
                let (t, e) = self.settled.choices[cid].at;
                let el = &self.outlined(t).elems[e.index()];
                match el.source() {
                    NodeId::NONE => el.node,
                    of => of,
                }
            };
            let node = node_of(k);
            let mut paths: Vec<Box<[NameId]>> = (self.settled.case_lists.keys())
                .filter(|(cid, path)| {
                    !path.is_empty() && cid.index() < from && node_of(cid.index()) == node
                })
                .map(|(_, path)| path.clone())
                .collect();
            paths.order();
            paths.dedup();
            for path in paths {
                self.make_case_list(ChoiceId::from_index(k), path, true);
            }
        }
    }

    /// Make in each case of the conditionals `wholes`, read whole as lists,
    /// the list of what it holds, under one name; in each choice made of one
    /// (a repeat's, a module copy's).
    fn make_whole_lists(&mut self, wholes: &[crate::dast::WholeCases], from: usize) {
        for whole in wholes {
            let mut choices = Vec::new();
            for tpl in &self.settled.templates {
                let made_of = |el: &&Elem| [el.node, el.source()].contains(&whole.choice);
                for el in tpl.elems.iter().filter(made_of) {
                    if let Body::Choice(cid) = el.body
                        && cid.index() >= from
                        && !choices.contains(&cid)
                    {
                        choices.push(cid);
                    }
                }
            }
            for cid in choices {
                let def = &self.settled.choices[cid.index()];
                if !def.reactive || def.branches.len() != whole.cases.len() {
                    continue;
                }
                let branches = def.branches.clone();
                let rd = self.rd();
                let held: Option<Vec<Option<ElemId>>> = (branches.iter().zip(&whole.cases))
                    .map(|(&b, &(_, by_name))| {
                        if !by_name {
                            return Some(None);
                        }
                        let mut x = rd.one_elem(b)?;
                        // The group the parser puts it in.
                        while let Some(k) = rd.one_held(b, x) {
                            x = k;
                        }
                        Some(Some(x))
                    })
                    .collect();
                let Some(held) = held else { continue };
                let name = self.made_name(whole.held.clone());
                let list = self.made_name(format!("..{}", whole.held));
                for ((&b, x), &(node, _)) in branches.iter().zip(held).zip(&whole.cases) {
                    if let Some(x) = x {
                        let by_scope = &mut self.settled.names.by_scope;
                        by_scope.insert((b, ROOT_SCOPE, name), x);
                    }
                    let l = self.add_elem(b, node, ROOT_SCOPE);
                    let by_scope = &mut self.settled.names.by_scope;
                    by_scope.insert((b, ROOT_SCOPE, list), l);
                }
                self.settled.case_lists.insert((cid, Box::new([])), list);
            }
        }
    }

    /// Once the lists are settled: where what the cases name is not of one
    /// type, the reference names those, an error, not the lists made.
    pub(super) fn drop_unlike_case_lists(&mut self) {
        let ordered = std::mem::take(&mut self.settled.ordered_lists);
        #[allow(clippy::iter_over_hash_type, reason = "each is kept or not")]
        for ((cid, name), made) in ordered {
            // Points of lists of different lengths aren't read alike yet.
            let item = self.rd().iface_collection(cid, &[made.list]);
            if made.value || item.is_some_and(|item| !super::lists::is_drawn(item)) {
                self.settled.ordered_lists.insert((cid, name), made);
            }
        }
        let made = std::mem::take(&mut self.settled.case_lists);
        #[allow(clippy::iter_over_hash_type, reason = "each is kept or not")]
        for ((cid, path), id) in made {
            // What the cases hold: lists of values of types that join, or of
            // points. A sort's item is no type until what it orders settles.
            let held = [id];
            let of = if path.is_empty() { &held[..] } else { &path };
            let kept = self.rd().iface_collection(cid, of).is_some()
                || self.rd().lists_of_one_type(cid, id);
            if kept {
                self.settled.case_lists.insert((cid, path), id);
            } else if path.is_empty() {
                // What was planned to those names the conditional.
                for plan in &mut self.ar.refs {
                    if matches!(plan.steps.last(), Some(Step::Iface(c, p)) if *c == cid && **p == [id])
                    {
                        plan.steps.pop();
                    }
                }
            }
        }
    }

    /// Make in each branch of choice `cid` a list of the values `name` names
    /// there, where each names a list, a sort or a shuffle, or a group of a
    /// reference to one, and not each one of the same tag: every reference
    /// reads those (ADR 0143, decision 3).
    fn make_ordered_list(&mut self, cid: ChoiceId, name: StrId) {
        let d = self.dast;
        let Some(id) = self.settled.names.id_of(d, name) else {
            return;
        };
        let Some(made) = d.case_lists() else {
            return;
        };
        let rd = self.rd();
        let branches = self.settled.choices[cid.index()].branches.clone();
        let (mut nodes, mut tags, mut group) = (Vec::new(), Vec::new(), false);
        for &b in &branches {
            let NameHit::One(x) = rd.iface_hit(b, &[id]) else {
                return;
            };
            let (rt, r, by) = rd.named_through_groups(b, x);
            // The list, or the ones a choice that a group names shows one of.
            let shown = match by {
                Some(_) => rd.one_shown_each(rt, r),
                None => None,
            };
            let shown = shown.unwrap_or_else(|| vec![(rt, r)]);
            let types = (shown.iter())
                .map(|&(t, x)| self.outlined(t).elems[x.index()].component_type)
                .collect::<Vec<_>>();
            // Components gathered other than values (inputs, answers, points)
            // are more than a list of values shows.
            let of_values = |&(t, x): &(TemplateId, ElemId)| {
                let el = &self.outlined(t).elems[x.index()];
                match el.body {
                    Body::Collect {
                        component_type: ty, ..
                    } => {
                        crate::components::PropType::Is(ty).value_kind().is_some()
                            && !ty.is_input()
                            && !super::lists::is_drawn(ty)
                    }
                    // A collect in error says so itself.
                    _ => !el.component_type.gathers_components(),
                }
            };
            if !shown.iter().all(of_values) {
                return;
            }
            let Some(&ty) = types.first() else { return };
            if types.iter().any(|&ty| {
                !crate::components::values::list::is_list(ty)
                    && !ty.reads_literals_as_math()
                    && !ty.gathers_components()
            }) {
                return;
            }
            // By a name that means the same in the branch.
            let by = by.unwrap_or(name);
            if !matches!(rd.lookup(b, ROOT_SCOPE, by), Ok(Some((hops, y)))
                if (rd.template_up(b, hops), y) == (rt, r))
            {
                return;
            }
            let written = d.strings.get(by).trim();
            let Some(&(_, node)) = (made.lists.iter())
                .find(|(path, _)| matches!(path[..], [s] if d.strings.get(s).trim() == written))
            else {
                return;
            };
            group |= (rt, r) != (b, x);
            tags.push(ty);
            nodes.push(node);
        }
        let ordered = tags.iter().any(|ty| ty.reads_literals_as_math());
        let collects = tags.iter().any(|ty| ty.gathers_components());
        if !(group || collects || ordered && tags.iter().any(|&ty| ty != tags[0])) {
            return;
        }
        let list = self.made_name(format!("...{}", d.strings.get(name).trim()));
        for (b, node) in branches.into_iter().zip(nodes) {
            let x = self.add_elem(b, node, ROOT_SCOPE);
            self.settled.names.by_scope.insert((b, ROOT_SCOPE, list), x);
        }
        self.settled.ordered_lists.insert(
            (cid, id),
            OrderedList {
                list,
                of_sorts: ordered || collects,
                value: false,
            },
        );
    }

    /// Make in each branch of choice `cid` the value `name` names there,
    /// where in some it is a group of a reference to one (`<group
    /// name="x">$m</group>`) and in the others one: every reference reads
    /// those, a group of one component standing for it (LISTS-2.4).
    fn make_named_value(&mut self, cid: ChoiceId, name: StrId) {
        let d = self.dast;
        let Some(id) = self.settled.names.id_of(d, name) else {
            return;
        };
        let branches = self.settled.choices[cid.index()].branches.clone();
        let (mut of, mut named) = (None, Vec::new());
        for &b in &branches {
            let NameHit::One(x) = self.rd().iface_hit(b, &[id]) else {
                return;
            };
            let (rt, r, by) = self.rd().named_through_groups(b, x);
            let el = &self.outlined(rt).elems[r.index()];
            // A group of the value itself stands for it already.
            let r = self.rd().stood_for(rt, r);
            let ty = self.outlined(rt).elems[r.index()].component_type;
            if crate::components::PropType::Is(ty).value_kind().is_none()
                || ty.entry_row().is_some()
                || crate::components::values::list::is_list(ty)
                || ty.is_input()
                || !matches!(el.body, Body::Plain)
            {
                return;
            }
            // How far up from the branch it is.
            let (mut hops, mut at) = (0, b);
            while at != rt {
                let Some((up, _)) = self.outlined(at).parent else {
                    return;
                };
                (hops, at) = (hops + 1, up);
            }
            named.push((hops, r, ty));
            if by.is_none() {
                continue;
            }
            // One with settings of its own (`hide`) is shown as it is.
            let group = self.outlined(b).elems[x.index()].node;
            if group == NodeId::NONE || d.attrs(group).count() > 1 {
                return;
            }
            of = of.or_else(|| {
                (d.children(group).iter().copied()).find(|&n| d.kind(n) == NodeKind::Macro)
            });
        }
        let Some(m) = of else { return };
        let types: Vec<ComponentType> = named.iter().map(|n| n.2).collect();
        let Some(joined) = crate::components::types::join(&types) else {
            return;
        };
        let given: Vec<Given> = (named.into_iter())
            .map(|(hops, r, ty)| {
                let p = self.ar.push_ref(RefPlan {
                    then: None,
                    hops,
                    steps: vec![Step::Elem(r)],
                    prop: None,
                    entries: Vec::new(),
                    display: RefDisplay::Written,
                    node: m,
                });
                Given::Is(p, ty)
            })
            .collect();
        let list = self.made_name(format!("..={}", d.strings.get(name).trim()));
        self.make_in_branches(&branches, &given, joined, list, m);
        self.settled.ordered_lists.insert(
            (cid, id),
            OrderedList {
                list,
                of_sorts: true,
                value: true,
            },
        );
    }

    /// [`Self::make_case_lists`] for interface path `path` of choice `cid`,
    /// `copied` from one they are made in.
    fn make_case_list(&mut self, cid: ChoiceId, path: Box<[NameId]>, copied: bool) {
        let d = self.dast;
        let branches = self.settled.choices[cid.index()].branches.clone();
        // A `<list>` is of a type only once the lists settle.
        let ty = |b: TemplateId, x: ElemId| self.outlined(b).elems[x.index()].component_type;
        let all = branches.iter().all(|&b| {
            matches!(self.rd().iface_hit(b, &path), NameHit::One(x)
                if self.rd().collection_item(b, x).is_some()
                    || crate::components::values::list::is_list(ty(b, x))
                    || ty(b, x).is_listed())
        });
        // Points a repeat makes beside a list of points: lists of two types.
        let of = |b: TemplateId| match self.rd().iface_hit(b, &path) {
            NameHit::One(x) => self.rd().collection_item(b, x),
            _ => None,
        };
        let unlike = branches.iter().any(|&b| of(b).is_none())
            && branches
                .iter()
                .any(|&b| of(b).is_some_and(super::lists::is_drawn));
        if !all || unlike {
            return;
        }
        let structural = copied
            || branches.iter().any(|&b| {
                matches!(self.rd().iface_hit(b, &path), NameHit::One(x)
                if ty(b, x).is_listed()
                    || !matches!(self.outlined(b).elems[x.index()].body, Body::Plain))
            });
        let list = d.case_lists().and_then(|made| {
            made.lists.iter().find(|(names, _)| {
                names.len() == path.len()
                    && names
                        .iter()
                        .zip(&path)
                        .all(|(&s, &id)| self.settled.names.id_of(d, s) == Some(id))
            })
        });
        let (true, Some(&(_, node))) = (structural, list) else {
            return;
        };
        let id = self.made_name(format!("...{}", self.settled.names.path_text(&path)));
        for b in branches {
            let x = self.add_elem(b, node, ROOT_SCOPE);
            self.settled.names.by_scope.insert((b, ROOT_SCOPE, id), x);
        }
        self.settled.case_lists.insert((cid, path), id);
    }

    /// The nodes written inside `node`, in its content and its attributes.
    fn written_inside(&self, node: NodeId) -> HashSet<NodeId> {
        let d = self.dast;
        let mut out = HashSet::default();
        let mut open = vec![node];
        while let Some(n) = open.pop() {
            if n == NodeId::NONE || !out.insert(n) {
                continue;
            }
            open.extend(d.children(n));
            if d.kind(n) == NodeKind::Element {
                open.extend(d.attrs(n).flat_map(|a| d.attr_children(a)));
            }
        }
        out
    }

    /// Make what each reference to a response of an answer in a choice's
    /// branches reads (`$cc.a.submittedResponse`, ANSWERS-1.2): in each
    /// branch an element extending that response there, once the answers
    /// have theirs.
    pub(super) fn make_branch_responses(&mut self) {
        let d = self.dast;
        if self.settled.choices.is_empty() {
            return;
        }
        for k in 0..d.len() {
            let m = NodeId::from_index(k);
            if d.kind(m) != NodeKind::Macro || d.macro_has_index(m) {
                continue;
            }
            let names = d.macro_path(m);
            if !(names.iter().skip(1)).any(|&n| response_names(d.strings.get(n)).is_some()) {
                continue;
            }
            for i in 0..names.len().saturating_sub(1) {
                for c in 0..self.settled.choices.len() {
                    let cid = ChoiceId::from_index(c);
                    let at = self.settled.choices[c].at;
                    if self.tables[at.0.index()].is_box(at.1) {
                        continue;
                    }
                    if !self.rd().response_in_branches(cid, &names[i..]) {
                        continue;
                    }
                    // `submittedResponse` is no component's name.
                    let path: Box<[NameId]> = (names[i..].iter())
                        .map(|&n| self.made_name(d.strings.get(n).trim().into()))
                        .collect();
                    if !(self.settled.inner_names).contains_key(&(cid, path.clone())) {
                        self.make_inner_parts(cid, &path, m, i);
                    }
                }
            }
        }
    }

    /// Whether `el` is named and extends another, holding no components of
    /// its own: a name after its own is of one in what it extends.
    fn extends_a_value(&self, el: &Elem) -> bool {
        el.name != StrId::NONE
            && el.children.is_empty()
            && (el.extend.is_some()
                || (el.node != NodeId::NONE && self.dast.attr_peek(el.node, "extend").is_some()))
    }

    /// Make the element for interface path `path` of choice `cid`, written
    /// from place `i` of reference `m`, in each branch: whether every
    /// branch has it, of types that join.
    fn make_inner_name(&mut self, cid: ChoiceId, path: &[NameId], m: NodeId, i: usize) -> bool {
        self.rd().inner_types_join(cid, path) && self.make_inner_parts(cid, path, m, i)
    }

    /// [`Self::make_inner_name`], for a path not known to be in each branch.
    fn make_inner_parts(&mut self, cid: ChoiceId, path: &[NameId], m: NodeId, i: usize) -> bool {
        let branches = self.settled.choices[cid.index()].branches.clone();
        let warned = self.ar.warnings.len();
        let mut given = Vec::new();
        for &b in &branches {
            let NameHit::One(x) = self.settled.names.at_path(b, &path[..1]) else {
                break;
            };
            self.ar.from_inside = self.rd().shows_from_inside(b, x, path[0]);
            let planned = self.with_clones(|cp| {
                Reader::new(cp.dast, &cp.settled).plan_part_from(
                    &mut cp.ar,
                    b,
                    x,
                    m,
                    i,
                    i + path.len(),
                )
            });
            self.ar.from_inside = false;
            let Ok(p) = planned else {
                break;
            };
            match self.component_given(b, p, false).0 {
                Given::Is(p, ty) => given.push((p, ty)),
                _ => break,
            }
        }
        self.ar.warnings.truncate(warned);
        let types: Vec<ComponentType> = given.iter().map(|g| g.1).collect();
        let joined =
            crate::components::types::join(&types).filter(|_| given.len() == branches.len());
        let Some(joined) = joined else {
            for (p, _) in given {
                self.unplan(p);
            }
            return false;
        };
        let given: Vec<Given> = given.into_iter().map(|(p, ty)| Given::Is(p, ty)).collect();
        let id = self.made_name(format!("..{}", self.settled.names.path_text(path)));
        self.make_in_branches(&branches, &given, joined, id, m);
        self.settled.inner_names.insert((cid, path.into()), id);
        true
    }

    /// Make what each index after a name every case of a conditional
    /// declares reads (`$cc.x[2]`, `$x[$k].y`, `$cc[1]`), for the choices
    /// from `from` on: in each case an element extending what the index
    /// reads in that case's collection (ADR 0143, decision 3, #4584). One
    /// of a type a reference can't read through a case keeps its refusal.
    pub(super) fn make_branch_items(&mut self, from: usize) {
        if self.settled.choices.len() <= from {
            return;
        }
        let d = self.dast;
        let refused = self.refused_refs();
        let mut groups = None;
        for k in 0..d.len() {
            let m = NodeId::from_index(k);
            if d.kind(m) != NodeKind::Macro || !d.macro_has_index(m) || refused.contains(&m) {
                continue;
            }
            for (i, (part, &name)) in d.macro_parts(m).zip(d.macro_path(m)).enumerate() {
                let mut indices = d.part_indices(part);
                let (Some(expr), second, None) = (indices.next(), indices.next(), indices.next())
                else {
                    continue;
                };
                let (Some(id), Some(rest)) = (
                    self.settled.names.id_of(d, name),
                    self.rd().names_after(m, i),
                ) else {
                    continue;
                };
                // Innermost first (a choice is numbered after those inside
                // it): a conditional in a case, showing the name from
                // inside it, gives the outer one what its own item reads
                // (#5142).
                for c in from..self.settled.choices.len() {
                    let cid = ChoiceId::from_index(c);
                    let at = self.settled.choices[c].at;
                    let el = &self.outlined(at.0).elems[at.1.index()];
                    if self.tables[at.0.index()].is_box(at.1) {
                        continue;
                    }
                    let scope = el.name_scope;
                    // An index into a pick (`$s[1][2]`), whose options hold
                    // unlike components (#3894).
                    if let Some(expr) = second {
                        if el.name != StrId::NONE
                            && self.settled.names.id_of(d, el.name) == Some(id)
                            && self.rd().unlike_options(cid)
                        {
                            self.make_branch_item(cid, Box::new([]), scope, m, i, expr, &rest);
                        }
                        // And one into an iteration that is a conditional
                        // showing lists of points (#4584).
                        if self.rd().shows_lists_of_points(cid) && self.is_an_iteration(at, id) {
                            self.make_branch_item(cid, Box::new([]), scope, m, i, expr, &rest);
                        }
                        continue;
                    }
                    let own = el.name != StrId::NONE
                        && self.settled.names.id_of(d, el.name) == Some(id)
                        || groups
                            .get_or_insert_with(|| self.groups_of_a_choice())
                            .contains(&(cid, id));
                    if own
                        && let read = self.choice_followed(cid)
                        && self.rd().nothing_in_some(read)
                    {
                        self.make_shown_item(read, m, i, expr, &rest);
                        continue;
                    }
                    if !self.settled.choices[c].reactive {
                        continue;
                    }
                    let path: Box<[NameId]> = if own { Box::new([]) } else { Box::new([id]) };
                    self.make_member_clones(cid, &path);
                    if self.rd().iface_indexable_by(cid, &path, !rest.is_empty()) {
                        self.make_branch_item(cid, path, scope, m, i, expr, &rest);
                    }
                }
            }
        }
    }

    /// The names of the plain groups that hold one choice and nothing else,
    /// each with that choice: a group of one stands for it (LISTS-2.4); and
    /// of the lists of components made from what a choice's cases name.
    fn groups_of_a_choice(&self) -> crate::fx::HashSet<(ChoiceId, NameId)> {
        let mut out = crate::fx::HashSet::default();
        for t in (0..self.settled.templates.len()).map(TemplateId::from_index) {
            for (i, el) in self.outlined(t).elems.iter().enumerate() {
                if el.name == StrId::NONE {
                    continue;
                }
                if let Some((_, cid)) = self.rd().cases_listed(t, ElemId::from_index(i))
                    && let Some(id) = self.settled.names.id_of(self.dast, el.name)
                {
                    out.insert((cid, id));
                }
                if !el.component_type.plays(Role::Group) {
                    continue;
                }
                let x = self.rd().stood_for(t, ElemId::from_index(i));
                if let Body::Choice(cid) = self.outlined(t).elems[x.index()].body
                    && let Some(id) = self.settled.names.id_of(self.dast, el.name)
                {
                    out.insert((cid, id));
                }
            }
        }
        out
    }

    /// Whether element `e` of template `t` is all that an iteration of the
    /// repeat named `id` holds.
    fn is_an_iteration(&self, (t, e): (TemplateId, ElemId), id: NameId) -> bool {
        self.rd().only_elem(t) == Some(e)
            && self.outlined(t).parent.is_some_and(|(rt, re)| {
                let repeat = &self.outlined(rt).elems[re.index()];
                matches!(repeat.body, Body::Repeat { .. })
                    && repeat.name != StrId::NONE
                    && self.settled.names.id_of(self.dast, repeat.name) == Some(id)
            })
    }

    /// Make the clones of each copied group interface path `path` names in
    /// the branches of `cid` (`<group name="x" extend="$r[1]"/>`), which say
    /// what it stands for.
    fn make_member_clones(&mut self, cid: ChoiceId, path: &[NameId]) {
        for k in 0..self.settled.choices[cid.index()].branches.len() {
            let b = self.settled.choices[cid.index()].branches[k];
            if let NameHit::One(x) = self.rd().iface_hit(b, path)
                && self.outlined(b).elems[x.index()]
                    .component_type
                    .plays(Role::Group)
                && self.is_container_copy(b, x)
            {
                // A failure boxes the copy; a cycle is told where it is read.
                let _ = self.expand_container_copy(b, x);
            }
        }
    }

    /// Make what index `expr`, at place `i` of reference `m` with names
    /// `rest` after it, reads after choice `cid`, a branch of which holds
    /// nothing ([`SourceReader::nothing_in_some`]), those of the choices its
    /// branches show first, which its own read (#5514).
    fn make_shown_item(&mut self, cid: ChoiceId, m: NodeId, i: usize, expr: &[NodeId], rest: &str) {
        for b in self.settled.choices[cid.index()].branches.clone() {
            if let Some(inner) = self.rd().choice_shown(b)
                && self.rd().nothing_in_some(inner)
            {
                self.make_shown_item(inner, m, i, expr, rest);
            }
        }
        let at = self.settled.choices[cid.index()].at;
        let scope = self.outlined(at.0).elems[at.1.index()].name_scope;
        self.make_branch_item(cid, Box::new([]), scope, m, i, expr, rest);
    }

    /// The conditional an index after the group holding `cid`, made for a
    /// reference to one (`<group>$cc</group>`), reads: the one named; else
    /// `cid`.
    fn choice_followed(&self, cid: ChoiceId) -> ChoiceId {
        let (t, e) = self.settled.choices[cid.index()].at;
        let named = self.outlined(t).elems[e.index()]
            .extend
            .and_then(|p| self.rd().static_target(&self.ar, t, p))
            .map(|(ot, oe)| self.outlined(ot).elems[oe.index()].body.clone());
        match named {
            Some(Body::Choice(c)) => c,
            _ => cid,
        }
    }

    /// Make what index `expr`, at place `i` of reference `m` with names
    /// `rest` after it, reads after interface path `path` of `cid`, whose
    /// conditional sees the names of scope `scope`.
    #[allow(clippy::too_many_arguments)]
    fn make_branch_item(
        &mut self,
        cid: ChoiceId,
        path: Box<[NameId]>,
        scope: ElemId,
        m: NodeId,
        i: usize,
        expr: &[NodeId],
        rest: &str,
    ) {
        // An index with nothing in it (`$x[]`) reads no item.
        if expr.is_empty() {
            return;
        }
        let (at, branches) = {
            let def = &self.settled.choices[cid.index()];
            (def.at.0, def.branches.clone())
        };
        let warned = self.ar.warnings.len();
        // The index as the conditional sees it: a reference elsewhere whose
        // index names another component doesn't read these.
        let index = Reader::new(self.dast, &self.settled).plan_index(
            &mut self.ar,
            at,
            scope,
            expr,
            Written(self.dast, m),
        );
        self.ar.warnings.truncate(warned);
        let Ok(index) = index else {
            return;
        };
        let index = self.ar.index_down(&index, 1);
        let same = |item: &BranchItem| {
            item.path == path
                && *item.rest == *rest
                && crate::compile::read::same_index(&self.ar, &index, 1, &item.index, 1)
        };
        if self
            .settled
            .branch_items
            .get(&cid)
            .is_some_and(|items| items.iter().any(same))
        {
            return;
        }
        let mut of_groups = true;
        let given: Vec<Given> = branches
            .iter()
            .map(|&b| {
                if path.is_empty() && self.rd().shows_nothing(b) {
                    return Given::Nothing;
                }
                let Some(x) = self.rd().iface_member(b, &path) else {
                    return Given::Unread;
                };
                let (given, group) = self.item_given_by(b, x, m, i, expr, &index);
                of_groups &= group || matches!(given, Given::Nothing);
                given
            })
            .collect();
        self.ar.warnings.truncate(warned);
        let types: Vec<ComponentType> = given
            .iter()
            .filter_map(|g| match g {
                Given::Is(_, ty) => Some(*ty),
                _ => None,
            })
            .collect();
        let joined = crate::components::types::join(&types)
            .filter(|_| !given.iter().any(|g| matches!(g, Given::Unread)));
        let Some(joined) = joined else {
            for g in &given {
                if let Given::Is(p, _) = *g {
                    self.unplan(p);
                }
            }
            return;
        };
        let items = self.settled.branch_items.entry(cid).or_default();
        let id = format!(".[{}]", items.len());
        let id = self.made_name(id);
        self.make_in_branches(&branches, &given, joined, id, m);
        self.settled
            .branch_items
            .entry(cid)
            .or_default()
            .push(BranchItem {
                path,
                index,
                of_groups,
                rest: rest.into(),
                id,
            });
    }

    /// What `index`, written as `expr` at place `i` of reference `m`, and
    /// the names after it read in collection `x` of branch `b`, and whether
    /// it is a group standing for its one component.
    fn item_given_by(
        &mut self,
        b: TemplateId,
        x: ElemId,
        m: NodeId,
        i: usize,
        expr: &[NodeId],
        index: &IndexPlan,
    ) -> (Given, bool) {
        self.ar.index_given = Some((expr[0], index.clone()));
        let planned = self
            .with_clones(|cp| Reader::new(cp.dast, &cp.settled).plan_from(&mut cp.ar, b, x, m, i));
        self.ar.index_given = None;
        let p = match planned {
            Ok(p) => p,
            // Past the end of what this case has: nothing, while it shows.
            Err(Error::NoEntry { .. }) => return (Given::Nothing, false),
            Err(_) => return (Given::Unread, false),
        };
        self.component_given(b, p, index.is_dynamic())
    }

    /// What reference `p`, planned in branch `b`, gives an element made
    /// there to extend it, and whether it is a group standing for its one
    /// component. `by_cell`: through an index only a value is read by.
    fn component_given(&mut self, b: TemplateId, p: RefId, by_cell: bool) -> (Given, bool) {
        // Past what this case has: nothing, while it shows.
        if self.ar.refs[p.index()].names_nothing() {
            return (Given::Nothing, false);
        }
        let ty = match self.rd().ref_type(&self.ar, b, p) {
            Typed::Is(PropType::Is(ty)) if ty.copyable() && !ty.symbolic() => ty,
            _ => {
                self.unplan(p);
                return (Given::Unread, false);
            }
        };
        // A group of one there stands for its component.
        let group = matches!(self.rd().ref_target(&self.ar, b, p),
            Ok((_, Some((gt, g)))) if self.outlined(gt).elems[g.index()].component_type.plays(Role::Group));
        let p = Reader::new(self.dast, &self.settled)
            .stand_in_plan(&mut self.ar, b, p)
            .unwrap_or(p);
        // A group or a choice named inside a choice, standing for what it
        // holds: read through an element made there for that.
        if let Some(Step::Iface(c, path)) = self.ar.refs[p.index()].steps.last()
            && self.ar.refs[p.index()].prop.is_none()
            && self.settled.choices[c.index()].branches.iter().any(|&ib| {
                matches!(self.rd().iface_hit(ib, path), NameHit::One(x)
                    if path.last().is_some_and(|&id| !self.rd().shows_from_inside(ib, x, id))
                        && (matches!(self.outlined(ib).elems[x.index()].body, Body::Choice(_))
                            || self.outlined(ib).elems[x.index()]
                                .component_type
                                .plays(Role::Group)))
            })
        {
            let (c, path, m) = (*c, path.clone(), self.ar.refs[p.index()].node);
            let Some(id) = self.make_stood_for(c, &path, m) else {
                self.unplan(p);
                return (Given::Unread, false);
            };
            if let Some(last) = self.ar.ref_mut(p).steps.last_mut() {
                *last = Step::Iface(c, Box::new([id]));
            }
        }
        // Through a cell only a value is read, not the component; and a
        // value a repeat names (`$cc.x[1].v`) is no component of its type.
        if self.ar.refs[p.index()].prop.is_none() {
            let of = match self.rd().ref_target_type(&self.ar, b, p) {
                Ok(Some(of)) => of,
                _ => ty,
            };
            if by_cell || of != ty {
                let Some(sel) = of.resolve_prop("value") else {
                    self.unplan(p);
                    return (Given::Unread, false);
                };
                self.ar.ref_mut(p).prop = Some(RefProp::of(of, sel));
            }
        }
        (Given::Is(p, ty), group)
    }

    /// Make, in each branch of choice `c`, an element extending the one
    /// component that what `path` names there, a group or a choice, stands
    /// for (#3840): its name, or None where a branch's stands for none.
    fn make_stood_for(&mut self, c: ChoiceId, path: &[NameId], m: NodeId) -> Option<NameId> {
        let branches = self.settled.choices[c.index()].branches.clone();
        let id = self.made_name(format!("..={}", self.settled.names.path_text(path)));
        if self
            .settled
            .names
            .by_scope
            .contains_key(&(*branches.first()?, ROOT_SCOPE, id))
        {
            return Some(id);
        }
        let mut given = Vec::new();
        for &b in &branches {
            let NameHit::One(x) = self.rd().iface_hit(b, path) else {
                break;
            };
            let p = self.ar.push_ref(RefPlan {
                then: None,
                hops: 0,
                steps: vec![Step::Elem(x)],
                prop: None,
                entries: Vec::new(),
                display: RefDisplay::Written,
                node: m,
            });
            // Of a conditional with no else, nothing while it shows no
            // case.
            let p = Reader::new(self.dast, &self.settled)
                .stand_in_plan_each_case(&mut self.ar, b, p)
                .unwrap_or(p);
            match self.component_given(b, p, false).0 {
                Given::Is(p, ty) => given.push((p, ty)),
                _ => break,
            }
        }
        let types: Vec<ComponentType> = given.iter().map(|g| g.1).collect();
        let joined =
            crate::components::types::join(&types).filter(|_| given.len() == branches.len());
        let Some(joined) = joined else {
            for (p, _) in given {
                self.unplan(p);
            }
            return None;
        };
        let given: Vec<Given> = given.into_iter().map(|(p, ty)| Given::Is(p, ty)).collect();
        self.make_in_branches(&branches, &given, joined, id, m);
        Some(id)
    }

    /// Make reference `p`, planned to see what it reads and read by nothing,
    /// name nothing, so no later stage reports it. It keeps its place: a
    /// clone made as it was planned may hold a reference planned before it.
    pub(super) fn unplan(&mut self, p: RefId) {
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
