//! References: name lookup through template scopes, and `$a.b[k].c` paths
//! turned into reference plans ([`RefPlan`]) that expansion resolves per
//! instance.

use super::source::{Description, description_name};
use crate::compile::*;

/// The child tags a reference reads as a prop of their parent, the last of
/// them, when the parent's type has no prop of the name (ADR 0075).
const CHILD_PROPS: &[&str] = &["label", "title", "caption", "shortDescription"];

/// The inputs an `<m>` draws in its expression (`view::values::embedded_input`).
const EMBEDDED: &[&str] = &["mathInput", "textInput", "choiceInput"];
/// What draws an input written in it as a gap in its expression.
const MATH_DISPLAYS: &[&str] = &["m", "me", "md", "men", "mdn", "mrow"];

/// What a reference names, as far as the templates tell: its type, and
/// the last element its path named.
pub(in crate::compile) type RefTarget = (Option<ComponentType>, Option<(TemplateId, ElemId)>);

/// A point sequence a reference reads (ADR 0091): its position among the
/// list's sequences, and the indices left to name its point and
/// coordinate.
///
/// Then, for a group whose second index a value gives, that index.
type PointSequence<'a> = (usize, Vec<&'a [NodeId]>, Option<IndexPlan>);

/// An entry of a value list written in the DoenetML
/// (`Reader::authored_entries`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WrittenEntry {
    /// A component written in it.
    Component(ElemId),
    /// A value of the text of a list written in it.
    TextOf(ElemId),
}

/// The item of a list of components an index reads, where a repeat or a
/// select among what is written in the list makes several of them.
pub(in crate::compile) enum ItemMade {
    /// None there makes several: each is one item.
    NoneMade,
    /// The one written at this place, 1 the first.
    Written(i64),
    /// An iteration of the repeat, of this template, by an index into it.
    Iteration(ElemId, TemplateId, IndexPlan),
    /// A pick of the select, by an index into it.
    Pick(ElemId, ChoiceId, IndexPlan),
    /// An item of the collect, by an index into it.
    Gathered(ElemId, IndexPlan),
    /// An item of the sort or shuffle of components, by an index into its
    /// order, the sequence named.
    Ordered(ElemId, PropSel, IndexPlan),
    /// Past the items, as many as this.
    PastAll(i64),
    /// After a repeat whose count only the run knows.
    NotCounted,
}

/// What [`SourceReader::spatial_read`] finds a reference to read.
#[derive(Clone)]
struct SpatialRead {
    /// Whether the DoenetML fixes the shape in space; else its dimension is
    /// its points'.
    always: bool,
    /// Whether it is a third coordinate read by index.
    third: bool,
    /// The shape's `inSpace`, and the entry in it, the point the third
    /// coordinate is of.
    held: RefProp,
    path: Vec<IndexPlan>,
}

impl SpatialRead {
    /// Whether it is the list of all the shape's points.
    fn is_the_points(&self) -> bool {
        matches!(&self.path[..], [list] if list.constant_value() == Some(1))
    }

    /// The third coordinate of the point, and the shape's count of
    /// coordinates, as `plan` names the shape.
    fn third_and_dims(&self, ar: &mut Arenas, plan: RefPlan) -> Option<[RefId; 2]> {
        let of = self.held.of;
        let (mut z, mut dims) = (plan.clone(), plan);
        self.point_at(&mut z, true);
        dims.entries.clear();
        dims.prop = Some(RefProp::of(of, of.resolve_prop("numDimensions")?));
        Some([ar.push_ref(z), ar.push_ref(dims)])
    }

    /// Make `plan` read the entry, or its `third` coordinate.
    fn point_at(&self, plan: &mut RefPlan, third: bool) {
        plan.prop = Some(self.held);
        let third = third.then(|| IndexPlan::constant(3));
        plan.entries = (self.path.iter().cloned().chain(third))
            .map(|index| EntryIndex {
                index,
                width: EntryIndex::IN_HANDLE,
            })
            .collect();
    }
}

/// The steps of plan `p` read from `by` templates further down, the plans
/// of the cells their indices read too.
fn steps_from_below(ar: &mut Arenas, p: RefId, by: u32) -> Vec<Step> {
    let steps = ar.refs[p.index()].steps.clone();
    if by == 0 {
        return steps;
    }
    (steps.iter())
        .map(|step| match step.shifted(by) {
            Step::Iter(ix) => Step::Iter(cells_from_below(ar, ix, by)),
            Step::Item(c, ix) => Step::Item(c, cells_from_below(ar, ix, by)),
            other => other,
        })
        .collect()
}

/// Index `ix` with the plan of each cell it reads made from `by` templates
/// further down ([`steps_from_below`]).
fn cells_from_below(ar: &mut Arenas, mut ix: IndexPlan, by: u32) -> IndexPlan {
    for term in &mut ix.terms {
        if let IndexTerm::Cell(p, _) = term {
            let mut plan = ar.refs[p.index()].clone();
            plan.steps = steps_from_below(ar, *p, by);
            plan.hops += by;
            for entry in &mut plan.entries {
                let Step::Item(_, index) =
                    Step::Item(Collection::Items, entry.index.clone()).shifted(by)
                else {
                    unreachable!("an item's step is one shifted");
                };
                entry.index = cells_from_below(ar, index, by);
            }
            *p = ar.push_ref(plan);
        }
    }
    ix
}

/// Reference plans: name lookup through template scopes and `$a.b[k].c` paths,
/// run by outlining, parsing and planning (ADR 0031, "Code more than one stage
/// runs"). Writes only the reference arena.
impl<'a> SourceReader<'a> {
    /// Where `steps`, from template `t`, end, when they go through elements
    /// and iterations to one, or to an entry of one that orders components:
    /// the template it is in, and the element, the one component of an
    /// iteration where it holds one. None for any other path.
    fn named_by_steps(
        &self,
        t: TemplateId,
        steps: &[Step],
    ) -> Option<(TemplateId, Option<ElemId>)> {
        let (mut t, mut at) = (t, None);
        for (i, step) in steps.iter().enumerate() {
            match step {
                Step::Elem(x) => at = Some(*x),
                Step::Iter(_) => {
                    let Body::Repeat { template } = self.outlined(t).elems[at?.index()].body else {
                        return None;
                    };
                    t = template;
                    at = self.one_elem(t);
                }
                Step::Item(Collection::Items, _) if i + 1 == steps.len() => {}
                _ => return None,
            }
        }
        (!steps.is_empty()).then_some((t, at))
    }

    /// A copy of plan `p` naming `prop` instead of its own (`$l` -> `$l.x2`);
    /// a private one, which no reference names, by its position
    /// ([`PropDef::private`](crate::components::PropDef::private)).
    pub(in crate::compile) fn plan_with_prop(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        prop: &'static str,
    ) -> Result<RefId> {
        let private = |ty: ComponentType| {
            let at = ty.prop_index(prop)?;
            let sel = PropSel::At(PropAt::Position(at));
            (ty.prop_defs()[at].private).then(|| RefProp::of(ty, sel))
        };
        let named = match self.ref_target_type(ar, t, p).ok().flatten() {
            Some(ty) if let Some(private) = private(ty) => Some(private),
            _ => self.prop_named(ar, t, p, prop)?,
        };
        let mut plan = ar.refs[p.index()].clone();
        plan.prop = named;
        plan.display = RefDisplay::Prop(Box::new(plan.display), prop);
        Ok(ar.push_ref(plan))
    }

    /// Entry `k` (1-based) of the math plan `p` names, a math holding its
    /// entries (ADR 0064 §1): a plan of its own, its `entries` indexed.
    pub(in crate::compile) fn plan_entry(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        k: i64,
    ) -> Result<RefId> {
        let ty = self.ref_target_type(ar, t, p)?;
        let Some(sel) = ty.and_then(|ty| ty.resolve_prop("entries").map(|sel| (ty, sel))) else {
            return Err(Error::UnknownProp {
                name: display_of(self.dast, &ar.refs[p.index()]),
                tag: ty.map_or("", ComponentType::tag).into(),
                prop: "entries".into(),
            });
        };
        let mut plan = ar.refs[p.index()].clone();
        plan.prop = Some(RefProp::of(sel.0, sel.1));
        plan.entries.push(EntryIndex {
            index: IndexPlan::constant(k),
            width: 1,
        });
        Ok(ar.push_ref(plan))
    }

    /// Entry (`i`, `j`), 1-based, of the matrix plan `p` names, as
    /// `$A[i][j]` reads it: row `i` of its value, then entry `j` of the
    /// row (ADR 0041, decision 2). Missing past its size.
    pub(in crate::compile) fn plan_matrix_entry(
        &self,
        ar: &mut Arenas,
        of: (RefId, ComponentType),
        (i, j): (i64, i64),
    ) -> Option<RefId> {
        self.plan_entry_inside(ar, of, &[i, j])
    }

    /// The entry at `path`, each index 1-based, inside the value of the
    /// math plan `p` names, of type `ty`, as `$m[1]` reads one of a math
    /// held whole (a vector in angle brackets, #4400).
    pub(in crate::compile) fn plan_entry_inside(
        &self,
        ar: &mut Arenas,
        (p, ty): (RefId, ComponentType),
        path: &[i64],
    ) -> Option<RefId> {
        let mut plan = ar.refs[p.index()].clone();
        plan.prop = Some(RefProp::of(ty, ty.handle_sel()?));
        for &k in path {
            plan.entries.push(EntryIndex {
                index: IndexPlan::constant(k),
                width: EntryIndex::IN_HANDLE,
            });
        }
        Some(ar.push_ref(plan))
    }

    /// Prop `name` of what plan `p`, planned from `t`, names, resolved on
    /// the type the path reaches. None where the templates reach no type: a
    /// box, what is under one, or a whole pick or iteration holding several
    /// components.
    pub(in crate::compile) fn prop_named(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
        name: &'static str,
    ) -> Result<Option<RefProp>> {
        match self.ref_target_type(ar, t, p)? {
            None => Ok(None),
            Some(ty) if ty.plays(Role::Refused) => Ok(None),
            Some(ty) => RefProp::named(ty, name)
                .map(Some)
                .ok_or_else(|| Error::UnknownProp {
                    name: ar.ref_display(self.dast, p),
                    tag: ty.tag().into(),
                    prop: name.into(),
                }),
        }
    }

    /// The template and element that hold template `t`, if any does.
    pub(in crate::compile) fn outlined_parent(
        &self,
        t: TemplateId,
    ) -> Option<(TemplateId, ElemId)> {
        self.outlined(t).parent
    }

    /// The element that holds element `e` of template `t`, by outlining's
    /// rows, if any does.
    pub(in crate::compile) fn outlined_around(
        &self,
        (t, e): (TemplateId, ElemId),
    ) -> Option<(TemplateId, ElemId)> {
        let scope = self.outlined(t).elems[e.index()].name_scope;
        if scope != ROOT_SCOPE && scope != e {
            return Some((t, scope));
        }
        self.outlined_parent(t)
    }

    /// The template `hops` levels up from `t`: the one a plan's names are
    /// looked up in.
    pub(in crate::compile) fn template_up(&self, mut t: TemplateId, hops: u32) -> TemplateId {
        for _ in 0..hops {
            t = self
                .outlined(t)
                .parent
                .expect("a plan's hops stay within the template nesting")
                .0;
        }
        t
    }

    /// Whether element `x` of template `t` holds several maths, of a count a
    /// value gives, that a reference to it reads as one list: a `<mathInput
    /// list>`, a repeat or a collect, no list over a value.
    pub(in crate::compile) fn holds_several(&self, ar: &Arenas, t: TemplateId, x: ElemId) -> bool {
        let el = &self.outlined(t).elems[x.index()];
        match el.body {
            Body::Repeat { .. } | Body::Collect { .. } => {
                !el.component_type.is_over_value()
                    && !el.component_type.plays(Role::WrittenTexts)
                    && !el.component_type.plays(Role::WrittenBooleans)
            }
            _ => self.input_holds_a_list(ar, t, x) == Some(true),
        }
    }

    /// Whether element `x` of template `t` is a conditional with no else.
    fn shows_none_at_times(&self, t: TemplateId, x: ElemId) -> bool {
        matches!(self.outlined(t).elems[x.index()].body,
            Body::Choice(cid) if self.choice(cid).may_show_none())
    }

    /// Whether element `x` of template `t` is a repeat whose iterations
    /// hold a conditional with no else: as many items as show one
    /// (VALUES-1.7).
    pub(in crate::compile) fn iterations_may_show_none(&self, t: TemplateId, x: ElemId) -> bool {
        let Body::Repeat { template } = self.outlined(t).elems[x.index()].body else {
            return false;
        };
        let kids = &self.outlined(template).children;
        kids.iter()
            .any(|c| matches!(c, Child::Elem(k) if self.shows_none_at_times(template, *k)))
    }

    /// Whether reference `p`, planned from `t`, names whole what
    /// [`holds_several`](Self::holds_several), by its own name or a path of
    /// names (`$s.i` of a section's `<mathInput list>`).
    pub(in crate::compile) fn names_what_holds_several(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        match plan.steps[..] {
            [Step::Elem(x)] => self.holds_several(ar, self.template_up(t, plan.hops), x),
            // Not a component an index or a pick chooses in a collect.
            [.., Step::Elem(last)] => match self.ref_target(ar, t, p) {
                Ok((_, Some((rt, x)))) => x == last && self.holds_several(ar, rt, x),
                _ => false,
            },
            _ => false,
        }
    }

    /// The plan a `$ref` child reads where its path chooses a component by
    /// a cell, `$r[$n].t`: that is no one component to copy, so it reads
    /// as its value, its type's default prop, where that is one value (a
    /// point's coordinates, which show as the point, stay refused).
    /// `p` itself for anything else, and for an `extend`, which is
    /// planned apart and keeps the component (REFERENCES-1.1).
    pub(in crate::compile) fn read_chosen_value(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> RefId {
        let plan = &ar.refs[p.index()];
        let chosen = plan
            .steps
            .iter()
            .any(|s| matches!(s, Step::Iter(ip) if ip.is_dynamic()));
        if !chosen || plan.prop.is_some() || !plan.entries.is_empty() {
            return p;
        }
        let mut cur_t = self.template_up(t, plan.hops);
        let mut last = None;
        for step in &plan.steps {
            match (step, last) {
                (Step::Elem(e), _) => last = Some(*e),
                (Step::Iter(_), Some(e)) => match self.outlined(cur_t).elems[e.index()].body {
                    Body::Repeat { template } => {
                        cur_t = template;
                        last = None;
                    }
                    _ => return p,
                },
                _ => return p,
            }
        }
        let Some(e) = last else { return p };
        let ty = self.outlined(cur_t).elems[e.index()].component_type;
        // One that shows whole, with its own display settings, stays the
        // component (`Expander::chosen_component`). An input named is its
        // value (REFERENCES-1.3).
        if !ty.is_input() && crate::components::types::chosen_by_index(ty) {
            return p;
        }
        let Some(prop) = ty
            .default_sel()
            .map(|sel| RefProp::of(ty, sel))
            .filter(|rp| !rp.is_own_parts())
        else {
            return p;
        };
        let mut read = plan.clone();
        read.prop = Some(prop);
        ar.push_ref(read)
    }

    /// The element that element `e` of template `t` shows again: its like
    /// in the branch its choice is made from, through the links a choice
    /// shown again gives what its branches hold; else itself.
    pub(in crate::compile) fn linked_member(
        &self,
        ar: &Arenas,
        mut t: TemplateId,
        mut e: ElemId,
    ) -> (TemplateId, ElemId) {
        for _ in 0..16 {
            let Some(p) = self.elem(t, e).extend else {
                break;
            };
            let plan = &ar.refs[p.index()];
            let [.., Step::InOption(b), Step::Elem(y)] = plan.steps[..] else {
                break;
            };
            if plan.prop.is_some() || !plan.entries.is_empty() {
                break;
            }
            (t, e) = (b, y);
        }
        (t, e)
    }

    /// Notes the `credit` of `node`, read as `v`, when it is a reference
    /// and nothing more: whether its value is a credit is known once the
    /// graph is made (#5410). `v` is a reference's value, or the number a
    /// text's writes.
    pub(in crate::compile) fn note_credit(&self, ar: &mut Arenas, node: NodeId, v: &Source) {
        let d = self.dast;
        if let Some(a) = d.attr_peek(node, "credit")
            && let &[m] = d.attr_children(a)
            && d.kind(m) == NodeKind::Macro
            // One warned about already ([`Self::warn_credit_of_blank`]).
            && !ar.warnings.iter().any(|w| {
                w.code == crate::diagnostics::CREDIT_NOT_A_NUMBER && w.node == Some(node)
            })
        {
            let text = !matches!(v, Source::Flow(Flow::Alias(_)));
            ar.credit_refs.insert(m, (node, text));
        }
    }

    /// Warns at the `credit` of `node` when it is `v`, a reference to a
    /// math whose text holds a blank, never a number (#3701).
    pub(in crate::compile) fn warn_credit_of_blank(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        node: NodeId,
        v: &Source,
    ) {
        let d = self.dast;
        let Some(a) = d.attr_peek(node, "credit") else {
            return;
        };
        let Source::Flow(Flow::Alias(Arg::Ref(p, _))) = *v else {
            return;
        };
        let Some((it, x)) = self.static_target(ar, t, p) else {
            return;
        };
        if !ar.blank_maths.contains(&(it, x)) || !d.names_alone(a, self.elem(it, x).node) {
            return;
        }
        let value = d.reference_written(d.attr_children(a)[0]);
        let tag = d.str(node).to_string();
        let warning = crate::diagnostics::credit_not_a_number(node, tag, value);
        let told =
            |w: &crate::diagnostics::Diagnostic| w.code == warning.code && w.node == warning.node;
        if !ar.warnings.iter().any(told) {
            ar.warnings.push(warning);
        }
    }

    /// The element a plan names, wherever it is up the template nesting,
    /// when the path is names only (no index, no interface), with its
    /// template. The plan may name a prop of it.
    pub(in crate::compile) fn static_target(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<(TemplateId, ElemId)> {
        let plan = &ar.refs[p.index()];
        if !plan.entries.is_empty() {
            return None;
        }
        let mut last = None;
        for step in &plan.steps {
            match step {
                Step::Elem(e) => last = Some(*e),
                Step::Iter(_)
                | Step::Item(..)
                | Step::Iface(..)
                | Step::Named(_)
                | Step::InOption(_)
                | Step::Nothing => return None,
            }
        }
        last.map(|e| (self.template_up(t, plan.hops), e))
    }

    /// What a copy or an extend by reference `p` is made from, whole: as
    /// [`Self::static_target`] names it, or in an iteration (`$r[1].c`).
    pub(in crate::compile) fn made_from(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<(TemplateId, ElemId)> {
        self.static_target(ar, t, p).or_else(|| {
            (ar.refs[p.index()].entries.is_empty())
                .then(|| self.target_in_iterations(ar, t, p))
                .flatten()
        })
    }

    /// The element reference `p` of template `t` names, through elements
    /// and the iterations of repeats (`$r[$i].P`): in the template of the
    /// innermost's body. Its entries are not followed.
    pub(in crate::compile) fn target_in_iterations(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<(TemplateId, ElemId)> {
        let plan = &ar.refs[p.index()];
        let mut target = None;
        let mut up = self.template_up(t, plan.hops);
        for step in &plan.steps {
            match step {
                Step::Elem(e) => target = Some(*e),
                Step::Iter(_) => {
                    let Body::Repeat { template } = self.elem(up, target.take()?).body else {
                        return None;
                    };
                    up = template;
                    // An iteration named whole is its one component.
                    target = self.one_elem(template);
                }
                _ => return None,
            }
        }
        Some((up, target?))
    }

    /// Whether element `e` of template `t` is a choice input that selects
    /// several: its own `selectMultiple`, or that of what it extends. Not
    /// the input an answer makes of its `<choice>`s, which no name reaches.
    pub(in crate::compile) fn chooses_several(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> bool {
        let (mut t, mut e) = (t, e);
        // Along the chain of its extends.
        for _ in 0..64 {
            let row = &self.outlined(t).elems[e.index()];
            if !crate::components::is_choice_input(row.component_type) {
                return false;
            }
            let node = row.node;
            // The nearest written says.
            if self.dast.attr_peek(node, "selectMultiple").is_some() {
                return self.attr_on(node, "selectMultiple");
            }
            match row.extend.and_then(|q| self.static_target(ar, t, q)) {
                Some(at) => (t, e) = at,
                None => return false,
            }
        }
        false
    }

    /// Reference `p` of template `t`, an item of a list: where it names an
    /// iteration that holds one `<sequence>` alone (`$r[1]`), that sequence,
    /// whose entries the list has (REPEATS-1.2, LISTS-2.5); or a conditional
    /// with no else, which may be no item (CHOICES-1.8).
    pub(in crate::compile) fn sequence_of_an_iteration(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> RefId {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_none()
            && plan.entries.is_empty()
            && let Some(Step::Iter(_)) = plan.steps.last()
            && let Ok((ty, Some((rt, r)))) = self.ref_target(ar, t, p)
            && let Body::Repeat { template } = self.outlined(rt).elems[r.index()].body
            && let Some(x) = self.one_elem(template)
            && (ty.is_some_and(|ty| ty.is_sequence()) || self.shows_none_at_times(template, x))
        {
            let mut plan = plan.clone();
            plan.steps.push(Step::Elem(x));
            return ar.push_ref(plan);
        }
        p
    }

    /// The named sequence with a live length of its own (ADR 0041 decision
    /// 2) that plan `p` of template `t` names whole, by a path of names
    /// alone: `$ci.selectedValues`, and a bare `$ci` of a choice input that
    /// selects several, which is that list (#3691). With it, the prop
    /// holding its live length, and how many entries it has, where the
    /// choices written tell. None for anything else.
    pub(in crate::compile) fn live_sequence(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<LiveSequence> {
        let plan = &ar.refs[p.index()];
        if plan.then.is_some() {
            return None;
        }
        let (rt, x) = self.static_target(ar, t, p)?;
        let ty = self.outlined(rt).elems[x.index()].component_type;
        let sel = match plan.prop {
            None if self.chooses_several(ar, rt, x) => ty.resolve_prop("selectedValues")?,
            Some(rp) if rp.of == ty => rp.sel,
            _ => return None,
        };
        // The list of a type that has as many as a count says is one too,
        // by its name (a cobweb's `vertices`, a tally's `values`).
        let list =
            sel == PropSel::At(PropAt::List) && plan.entries.is_empty() && plan.prop.is_some();
        if !matches!(sel, PropSel::At(PropAt::Sequence(_))) && !list {
            return None;
        }
        let shape = crate::components::ListShape::new(ty, None);
        let crate::components::Live::Prop(live) = shape.live_of(sel)? else {
            return None;
        };
        // A side by side's layout has one entry a panel, where the compile
        // knows how many, as any other sequence (#5554).
        if ty.def().list_item == Some(crate::components::ListItemRole::Panels)
            && self.panels_of(rt, x).is_some()
        {
            return None;
        }
        let choices = (crate::components::is_choice_input(ty))
            .then(|| self.choices_written(ar, rt, x))
            .flatten();
        Some(LiveSequence {
            prop: RefProp::of(ty, sel),
            live: RefProp::of(ty, PropSel::At(PropAt::Position(live))),
            entries: choices,
            several: self.chooses_several(ar, rt, x),
        })
    }

    /// How many choices the choice input `x` has, each written in it, beside
    /// what describes it (its `<label>`). None where another child may make
    /// some, and for none. An extend has its source's, and can't add one.
    fn choices_written(&self, ar: &Arenas, t: TemplateId, x: ElemId) -> Option<usize> {
        let (mut t, mut x) = (t, x);
        for _ in 0..64 {
            let row = &self.outlined(t).elems[x.index()];
            match row.extend.filter(|_| row.copy == CopyKind::Extend) {
                Some(p) => (t, x) = self.static_target(ar, t, p)?,
                None => break,
            }
        }
        let mut n = 0;
        for c in &self.outlined(t).elems[x.index()].children {
            match c {
                Child::Elem(k) => {
                    let ty = self.outlined(t).elems[k.index()].component_type;
                    if ty.tag() == "choice" {
                        n += 1;
                    } else if !crate::components::DESCRIBING.contains(&ty) {
                        return None;
                    }
                }
                Child::Macro(_) => return None,
                Child::Text(_) => {}
            }
        }
        (n > 0).then_some(n)
    }

    /// The prop that counts the pieces reference `p` names whole, by a path
    /// of names alone: `numListItems` for a text's `list`, `numWords` for
    /// its `words`, `numCharacters` for a text input's `characters`
    /// (#2988). A list
    /// that reads them has each as an entry (LISTS-2.5). None for anything
    /// else.
    pub(in crate::compile) fn pieces_count(&self, ar: &Arenas, p: RefId) -> Option<&'static str> {
        use crate::program::text_ops::SplitBy;
        let plan = &ar.refs[p.index()];
        if plan.then.is_some()
            || !plan.entries.is_empty()
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let rp = plan.prop?;
        match crate::components::operators::split::pieces::split_of(rp.of, &rp.name())? {
            SplitBy::ListItem => Some("numListItems"),
            SplitBy::TextWord => Some("numWords"),
            // A `<text>`'s count is of the text as shown, each run of
            // spaces one, and its pieces are of the text as held.
            SplitBy::Character
                if matches!(
                    rp.of.response(),
                    Some(crate::components::ResponseKind::Text(_))
                ) =>
            {
                Some("numCharacters")
            }
            _ => None,
        }
    }

    /// The element reference `p` of template `t` names, or the one of an
    /// iteration's template it names there (`$r[1].m`).
    pub(in crate::compile) fn target_in_iteration(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<(TemplateId, ElemId)> {
        self.static_target(ar, t, p).or_else(|| {
            let (ty, at) = self.ref_target(ar, t, p).ok()?;
            at.filter(|&(rt, re)| ty == Some(self.elem(rt, re).component_type))
        })
    }

    /// Whether reference `p` of template `t` names one value whole, a math,
    /// a number, a text or a boolean, or that value by name (`$m.value`): one
    /// item of a repeat's `for` (REPEATS-2.1). A list input's maths are an
    /// item each.
    pub(in crate::compile) fn names_one_value(&self, ar: &Arenas, t: TemplateId, p: RefId) -> bool {
        let plan = &ar.refs[p.index()];
        let Some((rt, re)) = self.target_in_iteration(ar, t, p) else {
            return false;
        };
        let ty = self.elem(rt, re).component_type;
        plan.entries.is_empty()
            && (plan.prop).is_none_or(|rp| rp.of == ty && Some(rp.sel) == ty.default_sel())
            && (crate::compile::stages::plan::one_value_kind(ty).is_some()
                || ty.handle_sel().is_some() && self.input_holds_a_list(ar, rt, re) != Some(true))
    }

    /// The entries a value counts that reference `p` of template `t` names
    /// whole, by a property (`$t.words`, a choice input's
    /// `$ci.selectedValues`), as a repeat goes over them: the property of
    /// how many there are, how wide an entry step is, and the kind of an
    /// entry. None for anything else.
    pub(in crate::compile) fn counted_entries(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<(RefProp, u8, crate::components::EntryKind)> {
        use crate::components::{EntryKind, PropType};
        let plan = &ar.refs[p.index()];
        let rp = plan.prop?;
        if !plan.entries.is_empty() {
            return None;
        }
        if let Some(name) = self.pieces_count(ar, p) {
            let count = RefProp::of(rp.of, rp.of.resolve_prop(name)?);
            return Some((count, EntryIndex::IN_HANDLE, EntryKind::Text));
        }
        // A list of maths in one value: an eigenDecomposition's eigenvectors,
        // a matrix's rows (#2965, #3495).
        if let Some(name) = crate::components::derived::maths_count(&rp) {
            let count = RefProp::named(rp.of, name)?;
            return Some((count, EntryIndex::ITEM, EntryKind::Math));
        }
        let seq = self.live_sequence(ar, t, p).filter(|s| s.several)?;
        let kind = match rp.of.sel_type(rp.sel)? {
            PropType::ListOf(e) => match PropType::Is(e).value_kind()? {
                ValueKind::Text => EntryKind::Text,
                ValueKind::Boolean => EntryKind::Boolean,
                ValueKind::Number => EntryKind::Number,
                ValueKind::Math => EntryKind::Math,
                _ => return None,
            },
            _ => return None,
        };
        Some((seq.live, 1, kind))
    }

    /// Has reference `p` of template `t`, read as a value, name the list of
    /// the values chosen where it is a bare one to a choice input that
    /// selects several (choiceInput.select-multiple, #3691), so what takes
    /// one value refuses it and reads no first choice alone.
    pub(in crate::compile) fn name_chosen(&self, ar: &mut Arenas, t: TemplateId, p: RefId) {
        if ar.refs[p.index()].prop.is_none()
            && let Some(seq) = self.live_sequence(ar, t, p)
        {
            ar.ref_mut(p).prop = Some(seq.prop);
        }
    }

    /// Refuses `$i.shortDescription` of an input that writes no
    /// `<shortDescription>` when the current core gives it one that is not
    /// the empty text its derived prop holds (ADR 0075): an extend's or a
    /// copy's, which is its referent's, and an input written in an `<m>`,
    /// `<me>` or `<md>` with no label, which the current core describes by
    /// the expression it is a gap in.
    fn short_description_is_empty(&self, t: TemplateId, e: ElemId, display: &str) -> Result<()> {
        let el = &self.outlined(t).elems[e.index()];
        let d = self.dast;
        let refuse = |why: &str| {
            Err(Error::Unsupported(format!(
                "{display}: the short description of {why}"
            )))
        };
        if el.node == NodeId::NONE || el.cloned || el.extend.is_some() {
            return refuse("an extend or a copy that writes none of its own");
        }
        let node = el.node;
        let labeled = d.attr(node, "label").is_some()
            || d.attr(node, "labelIsName").is_some_and(|a| {
                self.attr_text(a)
                    .is_none_or(|v| !v.trim().eq_ignore_ascii_case("false"))
            })
            || d.children(node)
                .iter()
                .any(|&k| d.kind(k) == NodeKind::Element && d.str(k) == "label");
        if labeled || !EMBEDDED.contains(&el.component_type.tag()) {
            return Ok(());
        }
        let in_math = (0..d.len()).map(NodeId::from_index).any(|p| {
            d.kind(p) == NodeKind::Element
                && MATH_DISPLAYS.contains(&d.str(p))
                && d.children(p).contains(&node)
        });
        if in_math {
            return refuse(
                "an input written in math with no label, which reads the expression it is a gap in",
            );
        }
        Ok(())
    }

    /// The last `<name>` child of element `e` of template `t`, as written,
    /// for a `name` of [`CHILD_PROPS`] (ADR 0075): `$P.label`, `$s.title`,
    /// `$f.caption`, `$g.shortDescription`. A `<label>` child is read
    /// before a `label` prop, which stands for a label where there is no
    /// child (INHERITANCE-1.9): the child keeps its markup. The others are
    /// read when the type has no prop of that name.
    pub(super) fn prop_child(&self, t: TemplateId, e: ElemId, name: &str) -> Option<ElemId> {
        let el = &self.outlined(t).elems[e.index()];
        if !CHILD_PROPS.contains(&name)
            || (name != "label" && el.component_type.prop_index(name).is_some())
        {
            return None;
        }
        if let Some(&ty) = crate::components::DESCRIBED_THROUGH
            .iter()
            .find(|ty| ty.tag() == name)
        {
            return self
                .described_by(t, e, ty)
                .filter(|k| self.outlined(t).elems[k.index()].node != NodeId::NONE);
        }
        // Of several, the one its parent does not supersede (REFERENCES-1.7);
        // a label the last of those, as the current core's label is its
        // last `<label>` (a `<legend>`'s, each an entry, none superseded).
        let found = |ch: &Child| match *ch {
            Child::Elem(k) => {
                let node = self.outlined(t).elems[k.index()].node;
                (node != NodeId::NONE
                    && !self.superseded(t, k)
                    && self.dast.kind(node) == NodeKind::Element
                    && self.dast.str(node) == name)
                    .then_some(k)
            }
            _ => None,
        };
        if name == "label" {
            el.children.iter().rev().find_map(found)
        } else {
            el.children.iter().find_map(found)
        }
    }

    /// Whether sampler `e` of template `t` writes no `numSamples`, or
    /// writes it as `1`: one written `1.4` draws one value, rounded, and
    /// still has entries (sampleRandomNumbers.num-samples, #5693).
    fn samples_one_as_written(&self, t: TemplateId, e: ElemId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        if el.node == NodeId::NONE {
            return true;
        }
        let Some(a) = self.dast.attr(el.node, "numSamples") else {
            return true;
        };
        match self.dast.attr_children(a) {
            &[n] if self.dast.kind(n) == NodeKind::Text => self.dast.written_text(n).trim() == "1",
            _ => false,
        }
    }

    /// Whether element `e` of template `t` is a selection that picks one
    /// (CHOICES-1.8): a `select…` tag written with no `numToSelect`, or
    /// with `numToSelect="1"`. Which it is comes from what is written.
    fn selects_one(&self, t: TemplateId, e: ElemId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        if !el.component_type.tag().starts_with("select") || el.node == NodeId::NONE {
            return false;
        }
        match self.dast.attr(el.node, "numToSelect") {
            // One made again from another (a copy of a select, #3893)
            // picks as many as outlining settled from its referent.
            None if let Body::Choice(cid) = el.body
                && el.source() != NodeId::NONE =>
            {
                self.choice(cid).num_to_select == Some(1)
            }
            // One written empty, read as not written, still writes a count:
            // it counts its pick (#5400).
            None if self.dast.emptied().iter().any(|&(n, a)| {
                n == el.node && self.dast.attr_name(a).eq_ignore_ascii_case("numToSelect")
            }) =>
            {
                false
            }
            None => true,
            Some(a) => self.attr_text(a).is_some_and(|v| v.trim() == "1"),
        }
    }

    /// Whether property `name` is the count of a `<select>` of one, `e` of
    /// template `t`: that of the list it shows, as it has none itself
    /// (CHOICES-1.8, #5613).
    pub(in crate::compile) fn counts_what_it_shows(
        &self,
        t: TemplateId,
        e: ElemId,
        name: &str,
    ) -> bool {
        name.trim() == "numItems"
            && matches!(self.outlined(t).elems[e.index()].body, Body::Choice(_))
            && self.selects_one(t, e)
    }

    /// What element `e` of template `t`, a selection, picks where it picks
    /// one: Some of its entries' kind, read from its source through
    /// extends; Some(None) where it picks several, or its kind can't be
    /// read; None while an extend of it isn't resolved, which is judged
    /// once it is.
    fn one_pick(&self, ar: &Arenas, t: TemplateId, e: ElemId) -> Option<Option<EntryKind>> {
        let el = &self.outlined(t).elems[e.index()];
        let node = el.node;
        let unresolved = el.extend.is_none()
            && node != NodeId::NONE
            && ["extend", "copy", "copyWithState"]
                .iter()
                .any(|a| self.dast.attr_peek(node, a).is_some());
        if unresolved {
            return None;
        }
        if !self.makes_one_value(ar, t, e, 0) {
            return Some(None);
        }
        let (mut st, mut se) = (t, e);
        for _ in 0..8 {
            let Some(p) = self.outlined(st).elems[se.index()].extend else {
                break;
            };
            let Some(next) = self.static_target(ar, st, p) else {
                return Some(None);
            };
            (st, se) = next;
        }
        let source = self.outlined(st).elems[se.index()].node;
        if source == NodeId::NONE {
            return Some(None);
        }
        Some(self.own_entry_kind(el.component_type, source))
    }

    /// Whether element `e` of template `t` makes one value it picks or
    /// samples (a `<selectFromSequence>` with no `numToSelect`, a
    /// `<sampleRandomNumbers>` with no `numSamples`), which it stands for:
    /// a scalar, with no entries (CHOICES-1.5, NAMES-1.3, #4547). An extend
    /// or a copy of one is as its source.
    pub(in crate::compile) fn makes_one_value(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        depth: usize,
    ) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        let tag = el.component_type.tag();
        // A multivariate sample is a tuple, which has entries.
        let count = if tag.contains("Multivariate") {
            return false;
        } else if tag.starts_with("select") {
            "numToSelect"
        } else if tag.starts_with("sample") {
            "numSamples"
        } else {
            return false;
        };
        if !matches!(
            el.component_type.default_sel(),
            Some(PropSel::At(PropAt::List))
        ) {
            return false;
        }
        let written = (el.node != NodeId::NONE)
            .then(|| self.dast.attr(el.node, count))
            .flatten();
        match written {
            Some(a) => self.attr_text(a).is_some_and(|v| v.trim() == "1"),
            None => match el.extend {
                Some(p) if depth < 8 => self
                    .static_target(ar, t, p)
                    .is_some_and(|(st, se)| self.makes_one_value(ar, st, se, depth + 1)),
                Some(_) => false,
                // An extend or a copy not yet resolved: its source decides,
                // when it is.
                None => {
                    el.node != NodeId::NONE
                        && ["extend", "copy", "copyWithState"]
                            .iter()
                            .all(|a| self.dast.attr(el.node, a).is_none())
                }
            },
        }
    }

    /// How many entries property `prop` of element `e` of template `t` has
    /// as it is written ([`ComponentType::entries_as_written`]); an extend
    /// as its source does, and a copy none it can list.
    pub(in crate::compile) fn entries_as_written(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        prop: &str,
    ) -> Option<Option<usize>> {
        let (mut t, mut e) = (t, e);
        for _ in 0..64 {
            let el = &self.outlined(t).elems[e.index()];
            let written = |name: &str| {
                let node = Some(el.node).filter(|&n| n != NodeId::NONE)?;
                let a = self.dast.attr(node, name)?;
                Some(self.attr_text(a).unwrap_or_default())
            };
            let n = el.component_type.entries_as_written(prop, written)?;
            if ["copy", "copyWithState"]
                .iter()
                .any(|a| written(a).is_some())
            {
                return Some(None);
            }
            let Some(p) = el.extend else {
                // An extend not yet resolved: its source decides, when it is.
                return written("extend").is_none().then_some(n);
            };
            (t, e) = self.static_target(ar, t, p)?;
        }
        None
    }

    /// The element a plan names, if it is in template `t` itself (a path of
    /// names without indices, no prop).
    pub(in crate::compile) fn plan_elem_target(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<ElemId> {
        let plan = &ar.refs[p.index()];
        if plan.hops != 0 || plan.prop.is_some() {
            return None;
        }
        self.static_target(ar, t, p).map(|(_, e)| e)
    }

    /// The component type a plan names, when it can be told from the
    /// templates alone: the type of the element its path ends at, as
    /// outlining made it. `None` where the path cannot be followed, or
    /// names a whole iteration or pick that holds several components.
    pub(in crate::compile) fn ref_target_type(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Result<Option<ComponentType>> {
        Ok(self.ref_target(ar, t, p)?.0)
    }

    /// `ref_target_type`, and the last element the path named on the way
    /// (the target, or the collect an index steps into).
    pub(in crate::compile) fn ref_target(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Result<RefTarget> {
        let hops = ar.refs[p.index()].hops;
        let mut t = t;
        for _ in 0..hops {
            let Some((pt, _)) = self.outlined(t).parent else {
                return Ok((None, None));
            };
            t = pt;
        }
        let mut cur: Option<ElemId> = None;
        let mut last = None;
        let mut ty = None;
        for step in &ar.refs[p.index()].steps {
            match step.clone() {
                // Names nothing: no type (ADR 0046).
                Step::Nothing => return Ok((None, None)),
                Step::Elem(e) => {
                    cur = Some(e);
                    last = Some((t, e));
                    ty = Some(self.outlined_elem(t, e)?.component_type);
                }
                Step::Iter(_) => {
                    let Some(c) = cur else {
                        return Ok((None, last));
                    };
                    let Body::Repeat { template } = self.outlined(t).elems[c.index()].body else {
                        return Ok((None, last));
                    };
                    t = template;
                    cur = None;
                    // A bare `$r[k]` names the one component of the
                    // iteration, when the body holds one.
                    ty = self.single_child_type(t);
                }
                Step::Item(Collection::Gathered, _) => {
                    let Some(c) = cur else {
                        return Ok((None, last));
                    };
                    let Body::Collect { component_type, .. } =
                        self.outlined(t).elems[c.index()].body
                    else {
                        return Ok((None, last));
                    };
                    ty = Some(component_type);
                }
                Step::Item(Collection::ListPoints, _) => {
                    ty = Some(match cur {
                        Some(c) => self.made_row_type(t, c).unwrap_or_else(|| {
                            list_row_type(self.outlined(t).elems[c.index()].component_type)
                        }),
                        None => Role::ListPoint.ty(),
                    })
                }
                Step::Item(Collection::Items, _) => {
                    ty = cur.and_then(|c| self.item_type(t, c));
                }
                // A name in a gathered item: of its one type (planning
                // refuses names of several).
                Step::Named(map) => {
                    let Some(&(nt, _, ne)) = map.first() else {
                        return Ok((None, last));
                    };
                    cur = None;
                    ty = Some(self.outlined(nt).elems[ne.index()].component_type);
                }
                Step::Item(Collection::Picks, _) => {
                    let Some(c) = cur else {
                        return Ok((None, last));
                    };
                    let Body::Choice(cid) = self.outlined(t).elems[c.index()].body else {
                        return Ok((None, last));
                    };
                    // A whole pick may be any option: its type is known
                    // when every option holds one component of one type.
                    let branches = self.choice(cid).branches.clone();
                    let mut types = branches.iter().map(|&b| self.single_child_type(b));
                    let first = types.next().flatten();
                    cur = None;
                    ty = first.filter(|_| types.all(|x| x == first));
                    // What follows is in the option, the only one.
                    if let [only] = branches[..] {
                        t = only;
                    }
                }
                Step::Item(_, _) => return Ok((None, last)),
                // The pick as one option's: that option's template.
                Step::InOption(b) => {
                    t = b;
                    cur = None;
                    ty = self.single_child_type(t);
                }
                Step::Iface(cid, id) => {
                    let Some((bt, be)) = self.iface_path_target(cid, &id) else {
                        return Ok((None, last));
                    };
                    t = bt;
                    cur = Some(be);
                    // A case's one component: the type every case's joins at.
                    // A name: the type its components join at, a number
                    // beside a math a math (CHOICES-1.5).
                    // A group of one in each branch stands for its one
                    // component (ADR 0076 §5), as sealing makes the
                    // interface and the build its stand-in (row 32).
                    let one_each = || -> Option<ComponentType> {
                        let types: Vec<ComponentType> = self
                            .choice(cid)
                            .branches
                            .iter()
                            .map(|&b| match self.iface_hit(b, &id) {
                                NameHit::One(x) => self
                                    .stands_in_element(b, x)
                                    .map(|y| self.outlined(b).elems[y.index()].component_type),
                                _ => None,
                            })
                            .collect::<Option<_>>()?;
                        types.iter().all(|&ty| ty == types[0]).then(|| types[0])
                    };
                    ty = if id.is_empty() {
                        self.branches_type(&self.choice(cid).branches)
                    } else {
                        one_each()
                            .or_else(|| self.iface_stand_type(cid, &id))
                            .or_else(|| self.iface_join(cid, &id))
                            .or(Some(self.outlined(bt).elems[be.index()].component_type))
                    };
                }
            }
        }
        Ok((ty, last))
    }

    /// The components group element `e` of template `t` holds, a setup
    /// aside, written or made by an extend (`<group extend="$r[1]"/>`),
    /// where it holds several; None otherwise.
    pub(in crate::compile) fn group_components(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<Vec<&Child>> {
        let elem = &self.outlined(t).elems[e.index()];
        if !elem.component_type.plays(crate::components::Role::Group) {
            return None;
        }
        Some(self.components(t, &elem.children)).filter(|held| held.len() > 1)
    }

    /// The type of the one component template `t` holds at its top, when
    /// it holds exactly one and that is an element (a `$ref` child's type
    /// is known only when it resolves).
    fn single_child_type(&self, t: TemplateId) -> Option<ComponentType> {
        let e = self.single_child(t)?;
        Some(self.outlined(t).elems[e.index()].component_type)
    }

    /// The one element an iteration of repeat `e` of template `t` holds,
    /// with its template.
    pub(in crate::compile) fn iterations_child(
        &self,
        (t, e): (TemplateId, ElemId),
    ) -> Option<(TemplateId, ElemId)> {
        let Body::Repeat { template } = self.outlined(t).elems[e.index()].body else {
            return None;
        };
        Some((template, self.single_child(template)?))
    }

    /// The one component template `t` holds at its top, an element.
    fn single_child(&self, t: TemplateId) -> Option<ElemId> {
        let mut comps = self
            .outlined(t)
            .children
            .iter()
            .filter(|c| !matches!(c, Child::Text(_)) && !self.uncounted(t, c));
        match (comps.next(), comps.next()) {
            (Some(&Child::Elem(e)), None) => Some(e),
            _ => None,
        }
    }

    /// Find a name: from the referencing element `from` (or `ROOT_SCOPE`)
    /// walk up the ancestors; at each, a unique descendant with the name
    /// wins, then the ancestor's own name; several descendants are an
    /// ambiguity. Then continue in the enclosing template from the repeat
    /// or choice element. Returns (hops, element).
    pub(in crate::compile) fn lookup(
        &self,
        t: TemplateId,
        from: ElemId,
        name: StrId,
    ) -> Result<Option<(u32, ElemId)>> {
        let names = self.names();
        let Some(id) = names.id_of(self.dast, name) else {
            return Ok(self.automatic_document_name(t, name));
        };
        let doc = crate::compile::ir::names::elem_doc(self.dast, self.outlined(t), from);
        self.lookup_id(t, from, id, doc, None)
            .map_err(|()| Error::AmbiguousName(self.dast.strings.get(name).trim().to_string()))
    }

    /// The document's automatic name, `_document1`, as the current core
    /// names it, where no element writes it (CORE-REQUESTS row 51): the
    /// document, from template `t`, as (hops, element). None for any
    /// other name.
    fn automatic_document_name(&self, t: TemplateId, name: StrId) -> Option<(u32, ElemId)> {
        if self.dast.strings.get(name).trim() != "_document1" {
            return None;
        }
        let root = TemplateId::new(0);
        let Some(&Child::Elem(doc)) = self.outlined(root).children.first() else {
            return None;
        };
        let (mut at, mut hops) = (t, 0u32);
        while at != root {
            at = self.outlined(at).parent?.0;
            hops += 1;
        }
        Some((hops, doc))
    }

    /// [`Self::lookup`] for reference `m`, written in source document `doc`
    /// (NAMES-1.6): it sees that document's names, whatever scope it is
    /// resolved from.
    pub(in crate::compile) fn lookup_in_doc(
        &self,
        t: TemplateId,
        from: ElemId,
        name: StrId,
        doc: u32,
        m: NodeId,
    ) -> Result<Option<(u32, ElemId)>> {
        let names = self.names();
        let Some(id) = names.id_of(self.dast, name) else {
            return Ok(self.automatic_document_name(t, name));
        };
        self.lookup_id(t, from, id, doc, Some(m))
            .map_err(|()| Error::AmbiguousName(self.dast.strings.get(name).trim().to_string()))
    }

    /// `lookup` of name `id`, in reference `m` where that is known; `Err`
    /// when the name is ambiguous.
    pub(super) fn lookup_id(
        &self,
        mut t: TemplateId,
        mut from: ElemId,
        id: NameId,
        doc: u32,
        m: Option<NodeId>,
    ) -> std::result::Result<Option<(u32, ElemId)>, ()> {
        let names = self.names();
        let start = (t, from);
        let mut moved = false;
        // One in an attribute of what is outlined again: from where that
        // attribute is written.
        if let Some(m) = m
            && !self.settled.attrs_outlined_from.is_empty()
            && let Some(&owner) = self.settled.attr_owner.get(&m)
            && let Some(&(st, se)) = self.settled.attrs_outlined_from.get(&(t, from, owner))
        {
            (t, from) = (st, self.outlined(st).elems[se.index()].name_scope);
            moved = true;
        }
        // What is found where a source is written is that many templates up
        // from the start; one in a template that is not above it (a name of
        // the source's own iteration) is not named from here.
        let found = |t: TemplateId, hops: u32, moved: bool, e: ElemId| {
            if moved {
                self.hops_to(start.0, t).map(|hops| (hops, e))
            } else {
                Some((hops, e))
            }
        };
        let mut hops = 0;
        // A reference inside content another document gave sees that
        // document's names, and none of the document around it: it reaches
        // no further out than the edge holding it (NAMES-1.6).
        // Whether the reference is written in the source, in elements
        // written there all the way up: written beside a copy's clones,
        // in the copy's own children, it doesn't see them (NAMES-1.4);
        // in content a copy made or rebuilt, it does.
        let written =
            |el: &Elem| el.node != NodeId::NONE && el.source() == NodeId::NONE && !el.cloned;
        let mut in_written = from != ROOT_SCOPE && written(&self.outlined(t).elems[from.index()]);
        let mut moved_from: Vec<(TemplateId, ElemId)> = Vec::new();
        'up: loop {
            let tpl = self.outlined(t);
            let mut a = from;
            loop {
                if a != ROOT_SCOPE && crate::compile::ir::names::elem_doc(self.dast, tpl, a) != doc
                {
                    return match names.sealed_at(t, a, id) {
                        NameHit::One(e) => Ok(found(t, hops, moved, e)),
                        NameHit::Ambiguous => Err(()),
                        NameHit::None => Ok(None),
                    };
                }
                // Inside a component, a descendant of its name comes before
                // it (NAMES-1.2).
                let hit = names.at_id(t, a, id);
                // In the body of a copy of a repeat, the iteration names of
                // what `m` is written in.
                let hit = match m {
                    Some(m) if a == ROOT_SCOPE => match self.settled.copy_names.get(&t) {
                        Some(of_copy) => of_copy.seen(m, id, hit),
                        None => hit,
                    },
                    _ => hit,
                };
                match hit {
                    NameHit::One(e)
                        if in_written
                            && a != from
                            && tpl.elems[e.index()].cloned
                            && tpl.elems[e.index()].node == NodeId::NONE => {}
                    NameHit::One(e) => return Ok(found(t, hops, moved, e)),
                    NameHit::Ambiguous => return Err(()),
                    NameHit::None => {}
                }
                if a != ROOT_SCOPE {
                    in_written &= written(&tpl.elems[a.index()]);
                    let own = tpl.elems[a.index()].name;
                    if own != StrId::NONE && names.id_of(self.dast, own) == Some(id) {
                        return Ok(found(t, hops, moved, a));
                    }
                }
                if a == ROOT_SCOPE {
                    break;
                }
                // Out of a copy, from DoenetML its referent's source writes
                // and the copy doesn't hold: on from where that is written
                // (#4953).
                if let Some(m) = m
                    && let Some(&(ot, oe)) = self.settled.copy_written_from.get(&(t, a))
                    && !moved_from.contains(&(ot, oe))
                {
                    let own = tpl.elems[a.index()].node;
                    let orig = self.outlined(ot).elems[oe.index()].node;
                    if orig != NodeId::NONE
                        && self.dast.holds(orig, m)
                        && (own == NodeId::NONE || !self.dast.holds(own, m))
                    {
                        // The source's own name there is the copy here
                        // (`$b.i` in answer `b`, COPIES-1.1).
                        let source = self.outlined(ot).elems[oe.index()].name;
                        if source != StrId::NONE && names.id_of(self.dast, source) == Some(id) {
                            return Ok(found(t, hops, moved, a));
                        }
                        moved_from.push((ot, oe));
                        (t, from) = (ot, self.outlined(ot).elems[oe.index()].name_scope);
                        moved = true;
                        continue 'up;
                    }
                }
                // Out of what is outlined again: on from where it is
                // written.
                // Each once: an element outlined again from itself (a
                // repeat that copies itself) would turn here for ever.
                if let Some(&source) = self.settled.outlined_from.get(&(t, a))
                    && !moved_from.contains(&source)
                    && self.reads_from_source((t, a), start, m)
                {
                    moved_from.push(source);
                    (t, from) = source;
                    moved = true;
                    continue 'up;
                }
                a = tpl.elems[a.index()].name_scope;
            }
            let Some((pt, pe)) = tpl.parent else {
                return Ok(None);
            };
            from = pe;
            t = pt;
            hops += 1;
        }
    }

    /// What reference `m`, read in `scope`, names by `name` inside the
    /// element it is written in an attribute of. One in an attribute of an
    /// element where `scope` is the element's own scope resolves from the
    /// element: as if written in a child of its tag, so its children come
    /// first (NAMES-2.1). What a copy holds as clones of its referent's
    /// children is no child written in it: an attribute of the copy sees
    /// only those written inside it (NAMES-2.1).
    pub(super) fn owners_child(
        &self,
        ar: &Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
        name: StrId,
    ) -> Option<ElemId> {
        let child = |owner: &NodeId| match self.settled.elem_at.get(&(t, *owner)) {
            Some(&e) if self.outlined(t).elems[e.index()].name_scope == scope => {
                // Then the element itself, before another of its name
                // beside it (#4914).
                self.written_child(t, e, name).or_else(|| {
                    let names = self.names();
                    let id = names.id_of(self.dast, name)?;
                    let own = self.outlined(t).elems[e.index()].name;
                    (own != StrId::NONE
                        && names.id_of(self.dast, own) == Some(id)
                        && matches!(names.at_id(t, e, id), NameHit::None))
                    .then_some(e)
                })
            }
            _ => self.modules_child_cloned(ar, t, scope, *owner, name),
        };
        // One in an index or an evaluation is in the attribute it is
        // written in too.
        (self.settled.attr_owner.get(&m).and_then(child))
            .or_else(|| self.settled.attr_within.get(&m).and_then(child))
    }

    /// The clone, below `scope`, of what an attribute of the module written
    /// as `owner` names first by `name` ([`Self::written_child`]): a copy of
    /// what is around the module holds a clone of it, and reads the
    /// module's attribute there (ADR 0117), its own clone of that child
    /// first. None when it holds several made alike.
    fn modules_child_cloned(
        &self,
        ar: &Arenas,
        t: TemplateId,
        scope: ElemId,
        owner: NodeId,
        name: StrId,
    ) -> Option<ElemId> {
        if !ComponentType::from_tag(self.dast.str(owner)).is_some_and(|ty| ty.plays(Role::Module)) {
            return None;
        }
        let id = self.names().id_of(self.dast, name)?;
        let elems = &self.outlined(t).elems;
        let below = |mut e: ElemId| {
            while e != scope && e != ROOT_SCOPE {
                e = elems[e.index()].name_scope;
            }
            e == scope
        };
        // How many copies `x` is a clone through of what is written there.
        let copies = |x: ElemId| {
            let (mut t, mut x) = (t, x);
            let mut copies = 0;
            while self.outlined(t).elems[x.index()].cloned {
                let from = self.outlined(t).elems[x.index()].extend?;
                let next = self.static_target(ar, t, from)?;
                if next == (t, x) {
                    return None;
                }
                (t, x) = next;
                copies += 1;
            }
            let &module = self.settled.elem_at.get(&(t, owner))?;
            (self.written_child(t, module, name) == Some(x)).then_some(copies)
        };
        // The fewest: a copy of the module beside it holds one too.
        let found: Vec<(u32, ElemId)> = (0..elems.len())
            .map(ElemId::from_index)
            .filter(|&x| {
                let el = &elems[x.index()];
                el.cloned
                    && el.name != StrId::NONE
                    && self.names().id_of(self.dast, el.name) == Some(id)
                    && below(x)
            })
            .filter_map(|x| Some((copies(x)?, x)))
            .collect();
        let fewest = found.iter().map(|&(n, _)| n).min()?;
        let mut nearest = found.iter().filter(|&&(n, _)| n == fewest);
        nearest
            .next()
            .filter(|_| nearest.next().is_none())
            .map(|&(_, x)| x)
    }

    /// Whether reference `m`, read from `start`, in or on element `at`,
    /// which is outlined again from another's DoenetML, is written in that
    /// DoenetML, not in what `at` writes itself. Where `m` is not known, it
    /// is when `at` writes no content and `start` is within it.
    fn reads_from_source(
        &self,
        at: (TemplateId, ElemId),
        start: (TemplateId, ElemId),
        m: Option<NodeId>,
    ) -> bool {
        let d = self.dast;
        let el = &self.outlined(at.0).elems[at.1.index()];
        match m {
            Some(m) => {
                el.source() != NodeId::NONE
                    && (d.holds(el.source(), m) || el.between().iter().any(|&n| d.holds(n, m)))
            }
            None => {
                start != at
                    && (el.node == NodeId::NONE
                        || d.kind(el.node) != NodeKind::Element
                        || d.children(el.node).iter().all(|&n| self.is_blank(n)))
            }
        }
    }

    /// The one descendant of `e` of template `t` named `name` written in
    /// it, not a clone a copy made: what a reference in an attribute of
    /// `e` names first (NAMES-2.1). None when no such descendant, or
    /// several, carry the name.
    fn written_child(&self, t: TemplateId, e: ElemId, name: StrId) -> Option<ElemId> {
        let id = self.names().id_of(self.dast, name)?;
        match self.names().at_id(t, e, id) {
            NameHit::One(x) if !self.outlined(t).elems[x.index()].cloned => Some(x),
            // A copy may hold a clone of the name too, which its attributes
            // don't see (NAMES-1.5).
            NameHit::Ambiguous if self.outlined(t).elems[e.index()].extend.is_some() => {
                let elems = &self.outlined(t).elems;
                let mut written = (0..elems.len()).map(ElemId::from_index).filter(|&x| {
                    let el = &elems[x.index()];
                    let mut at = el.name_scope;
                    !el.cloned
                        && el.name != StrId::NONE
                        && self.names().id_of(self.dast, el.name) == Some(id)
                        && {
                            while at != ROOT_SCOPE && at != e {
                                at = elems[at.index()].name_scope;
                            }
                            at == e
                        }
                });
                written.next().filter(|_| written.next().is_none())
            }
            _ => None,
        }
    }

    /// A unique descendant of `e` with `name`, for a dotted path.
    /// `name` inside each element of `ty`, a type a collect gathers whole,
    /// as [`Step::Named`] holds it, pushed on `steps`; and one of them, the
    /// component the path goes on from. Every one of the type it names.
    fn gathered_named(
        &self,
        ty: ComponentType,
        name: StrId,
        display: &dyn std::fmt::Display,
        steps: &mut Vec<Step>,
    ) -> Result<(TemplateId, ElemId)> {
        let mut map = Vec::new();
        for ti in 0..self.settled.templates.len() {
            let t = TemplateId::from_index(ti);
            for ei in 0..self.outlined(t).elems.len() {
                let e = ElemId::from_index(ei);
                if self.outlined(t).elems[ei].component_type != ty {
                    continue;
                }
                if let Some(child) = self.child_named(t, e, name)? {
                    map.push((t, e, child));
                }
            }
        }
        let Some(&(t0, _, c0)) = map.first() else {
            return Err(Error::UnknownName(display.to_string()));
        };
        let ty0 = self.outlined(t0).elems[c0.index()].component_type;
        if map
            .iter()
            .any(|&(t, _, c)| self.outlined(t).elems[c.index()].component_type != ty0)
        {
            return Err(Error::Unsupported(format!(
                "'${display}': the gathered items name components of different types so"
            )));
        }
        steps.push(Step::Named(map.into_boxed_slice()));
        Ok((t0, c0))
    }

    /// What `name`, the first of reference `m` read from `scope` of template
    /// `t`, names in the iteration around the repeat whose body or
    /// attribute it is written in, where that repeat is copied from there
    /// (`$v` in what `<group extend="$r[2]"/>` copies, #3811): the hops
    /// and steps to the iteration, its template and the component. None
    /// where it is not so written, or `found`, what the name finds from
    /// where the copy is, is in the copied body or a clone beside it.
    #[allow(clippy::type_complexity)]
    fn name_in_source_iteration(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
        name: StrId,
        found: Option<(u32, ElemId)>,
    ) -> Result<Option<(u32, Vec<Step>, TemplateId, ElemId)>> {
        let settled = self.settled;
        if settled.bodies_from_iterations.is_empty() {
            return Ok(None);
        }
        let written_in_copy = |up| {
            settled
                .copy_names
                .get(&up)
                .is_some_and(|names| names.written_in_copy(m))
        };
        let of_attr = settled
            .attr_owner
            .get(&m)
            .and_then(|&owner| settled.attrs_from_iterations.get(&(t, scope, owner)))
            .copied()
            .flatten();
        // From the attribute's template, or from around each body.
        let mut paths = of_attr.map(|q| (0, t, q)).into_iter().collect::<Vec<_>>();
        let (mut up, mut hops) = (t, 0);
        while let Some((parent, _)) = self.outlined(up).parent {
            hops += 1;
            if let Some(&q) = settled.bodies_from_iterations.get(&up)
                && !written_in_copy(up)
            {
                paths.push((hops, parent, q));
            }
            up = parent;
        }
        // The body and the attributes of a copy of a copy are the first
        // copy's: its path, from where that copy is.
        let mut paths = std::collections::VecDeque::from(paths);
        while let Some((hops, from, q)) = paths.pop_front() {
            // Found in the body, or among the clones beside the copy.
            if let Some((h, x)) = found
                && (h < hops
                    || h == hops && self.outlined(self.template_up(t, h)).elems[x.index()].cloned)
            {
                return Ok(None);
            }
            let plan = &ar.refs[q.index()];
            let mut at = self.template_up(from, plan.hops);
            let mut last = None;
            let mut iterations = Vec::new();
            // Templates the path enters, into the case that holds the
            // repeat copied (`$cc.x`): what is read from there is as many
            // levels nearer to the reference.
            let mut entered = 0;
            for (i, step) in plan.steps.iter().enumerate() {
                match step {
                    Step::Elem(x) => last = Some(*x),
                    Step::Iter(_) => {
                        let Some(x) = last.take() else { break };
                        let Body::Repeat { template } = self.outlined(at).elems[x.index()].body
                        else {
                            break;
                        };
                        at = template;
                        iterations.push((i, at));
                    }
                    Step::Item(Collection::Picks, _)
                        if matches!(plan.steps.get(i + 1), Some(Step::InOption(_))) => {}
                    Step::InOption(b) if iterations.is_empty() => {
                        at = *b;
                        last = None;
                        entered += 1;
                    }
                    _ => break,
                }
            }
            let body = last.and_then(|x| match self.outlined(at).elems[x.index()].body {
                Body::Repeat { template } => Some(template),
                Body::Choice(cid) => self.choice(cid).branches.first().copied(),
                _ => None,
            });
            if iterations.is_empty()
                && let Some(template) = body
                && let Some(&source) = settled.bodies_from_iterations.get(&template)
                && ar.refs[source.index()].hops >= entered
            {
                // Read from `at`, and from there up past what was entered.
                paths.push_front(((hops + plan.hops).saturating_sub(entered), at, source));
                continue;
            }
            for &(i, it) in iterations.iter().rev() {
                if let Some(x) = self.child_named(it, ROOT_SCOPE, name)? {
                    let mut path = plan.clone();
                    path.steps.truncate(i + 1);
                    for _ in 0..hops {
                        path = ar.one_down(&path);
                    }
                    return Ok(Some((path.hops, path.steps, it, x)));
                }
            }
        }
        Ok(None)
    }

    pub(in crate::compile) fn child_named(
        &self,
        t: TemplateId,
        e: ElemId,
        name: StrId,
    ) -> Result<Option<ElemId>> {
        let names = self.names();
        // A name of the element's own document first; else one of content
        // another document gave that it holds, reached through it as the
        // edge (NAMES-1.6): a local name beats an external one.
        let hit = match names.id_of(self.dast, name) {
            Some(id) => match names.at_id(t, e, id) {
                NameHit::None => names.sealed_at(t, e, id),
                hit => hit,
            },
            None => NameHit::None,
        };
        match hit {
            NameHit::One(c) => Ok(Some(c)),
            NameHit::Ambiguous => Err(Error::AmbiguousName(
                self.dast.strings.get(name).trim().to_string(),
            )),
            NameHit::None => Ok(None),
        }
    }

    /// The component `name` names in what element `e` of template `t`
    /// extends, where `e` is a copy of a value that holds no components of
    /// its own (not a container copy, whose children are clones): through
    /// a copy of a copy too, to the first that holds it, in whichever
    /// template that is (#4437); for a clone of one (in a copy of a
    /// paragraph holding it), through its original.
    fn extended_child_named(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        name: StrId,
    ) -> Result<Option<(TemplateId, ElemId)>> {
        let (mut t, mut e) = (t, e);
        // Each hop is to another element: a chain no longer than the
        // elements of every template, and a cycle is refused elsewhere.
        for _ in 0..self.settled.templates.len().max(1) * 64 {
            if !self.elem(t, e).children.is_empty() {
                return Ok(None);
            }
            let Some((ot, oe)) = self.extended_original(ar, t, e)? else {
                return Ok(None);
            };
            if let Some(child) = self.child_named(ot, oe, name)? {
                return Ok(Some((ot, child)));
            }
            (t, e) = (ot, oe);
        }
        Ok(None)
    }

    /// Whether interface path `path` of choice `cid`, whose last name is
    /// `name`, names a component in every branch, in one of them through a
    /// value that extends the one holding it (`$cc.Q.h` of `<list name="Q"
    /// extend="$m"/>`, #4437): an element made for the path reads it.
    pub(in crate::compile) fn names_in_what_is_extended(
        &self,
        ar: &Arenas,
        cid: ChoiceId,
        path: &[NameId],
        name: StrId,
    ) -> bool {
        let Some((_, up)) = path.split_last().filter(|(_, up)| !up.is_empty()) else {
            return false;
        };
        let mut extended = false;
        self.choice(cid).branches.iter().all(|&b| {
            if matches!(self.names().at_path(b, path), NameHit::One(_)) {
                return true;
            }
            let NameHit::One(x) = self.names().at_path(b, up) else {
                return false;
            };
            let found = matches!(self.extended_child_named(ar, b, x, name), Ok(Some(_)));
            extended |= found;
            found
        }) && extended
    }

    /// How many entries element `e` of template `t` is written with, a
    /// clone as its original ([`Self::written_entries`]).
    fn entries_of_original(&self, ar: &Arenas, t: TemplateId, e: ElemId) -> Result<Option<usize>> {
        let (mut t, mut e) = (t, e);
        for _ in 0..16 {
            if !self.elem(t, e).cloned {
                break;
            }
            let Some(original) = self.extended_original(ar, t, e)? else {
                break;
            };
            (t, e) = original;
        }
        Ok(self.written_entries(ar, t, e))
    }

    /// What element `e` of template `t` extends (a clone, its original),
    /// as its template and element, where that is not `e`.
    fn extended_original(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Result<Option<(TemplateId, ElemId)>> {
        let el = self.elem(t, e);
        let original = match el.extend {
            // A clone in a copy of a choice reads its original through the
            // branch it is in.
            Some(p) => match ar.refs[p.index()].steps[..] {
                [.., Step::InOption(b), Step::Elem(x)] if el.cloned => Some((b, x)),
                _ => self.static_target(ar, t, p),
            },
            // Not wired yet (outlining plans references before it wires
            // extends): the name the attribute is written with.
            None => {
                let d = self.dast;
                let Some(m) = (el.node != NodeId::NONE)
                    .then(|| d.attr_peek(el.node, "extend"))
                    .flatten()
                    .and_then(|a| self.single_macro(a))
                    .filter(|&m| d.macro_path(m).len() == 1 && !d.macro_has_index(m))
                else {
                    return Ok(None);
                };
                let doc = if d.has_source_docs() {
                    d.source_doc(m)
                } else {
                    0
                };
                self.lookup_in_doc(t, el.name_scope, d.macro_path(m)[0], doc, m)?
                    .map(|(hops, oe)| (self.template_up(t, hops), oe))
            }
        };
        Ok(original.filter(|&o| o != (t, e)))
    }

    /// How many templates up from `t` template `up` is, when it is `t` or
    /// one `t` is nested in.
    pub(in crate::compile) fn hops_to(&self, mut t: TemplateId, up: TemplateId) -> Option<u32> {
        let mut hops = 0;
        loop {
            if t == up {
                return Some(hops);
            }
            t = self.outlined(t).parent?.0;
            hops += 1;
        }
    }

    /// The `<label>` child of what element `e` of template `t` extends,
    /// where `e` writes no label of its own (no `<label>` child, no
    /// `label`, no `labelIsName`) and the source is in the same template:
    /// an extend's label is its source's (INHERITANCE-1.9), through an
    /// extend of an extend.
    fn extended_label_child(&self, ar: &mut Arenas, t: TemplateId, e: ElemId) -> Option<ElemId> {
        let d = self.dast;
        let mut e = e;
        for _ in 0..16 {
            // A copy has a label of its own, which reads the copy
            // (COPIES-1.4, #5135).
            if let Some(own) = self.copied_label(t, e) {
                return Some(own);
            }
            let el = self.elem(t, e);
            if el.cloned
                || el.node == NodeId::NONE
                || d.attr_peek(el.node, "label").is_some()
                || d.attr_peek(el.node, "labelIsName").is_some()
                || self.prop_child(t, e, "label").is_some()
                // An extend of a prop (`extend="$v.head"`) has no label
                // of its source's.
                || el.extend.is_some_and(|p| ar.refs[p.index()].prop.is_some())
            {
                return None;
            }
            let (ot, oe) = match self.extended_original(ar, t, e).ok()? {
                Some(original) => original,
                // An entry of a list of points stands for the point it
                // comes from (LISTS-1.4, #5312).
                None => (t, self.extended_entry(ar, t, e, false)?),
            };
            if ot != t {
                return None;
            }
            if let Some(child) = self.prop_child(t, oe, "label") {
                return Some(child);
            }
            e = oe;
        }
        None
    }

    /// The `<label>` copy `e` of template `t` has from its source, a clone
    /// of that one's: what it says of the source it says of the copy
    /// (`copy="$P"` of a `P` labeled `a $P`, COPIES-1.4, #5135). None for
    /// one that names itself with `labelIsName`, or an extend, which shows
    /// its source's own.
    pub(in crate::compile) fn copied_label(&self, t: TemplateId, e: ElemId) -> Option<ElemId> {
        let el = self.elem(t, e);
        if el.cloned
            || !el.copy.unlinked()
            || el.node == NodeId::NONE
            || self.dast.attr_peek(el.node, "labelIsName").is_some()
        {
            return None;
        }
        el.children.iter().rev().find_map(|ch| match *ch {
            Child::Elem(k) => {
                let label = self.elem(t, k);
                (label.cloned && label.component_type.tag() == "label").then_some(k)
            }
            _ => None,
        })
    }

    /// The component that is the entry of a list of points element `e` of
    /// template `t` extends, by a literal index (`extend="$pl[1]"`), in the
    /// same template. With `alike`, only where the lists it is read
    /// through say nothing of their entries that the component doesn't
    /// ([`Self::entry_component`]).
    pub(in crate::compile) fn extended_entry(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        alike: bool,
    ) -> Option<ElemId> {
        let plan = &ar.refs[self.elem(t, e).extend?.index()];
        // The steps are of elements of `t` itself.
        if plan.hops != 0 {
            return None;
        }
        let (names, list, ip) = match &plan.steps[..] {
            [
                names @ ..,
                Step::Elem(list),
                Step::Item(Collection::ListPoints, ip),
            ] => (names, *list, ip),
            // A list kept as one value (in a graph, or in space) has an
            // iteration for each entry (#5415).
            [names @ .., Step::Elem(list), Step::Iter(ip), Step::Elem(_)]
                if names.iter().all(|s| matches!(s, Step::Elem(_)))
                    && self.elem(t, *list).component_type.is_over_value() =>
            {
                (names, *list, ip)
            }
            _ => return None,
        };
        let k = ip.constant_value()?;
        if !names.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        self.entry_component(ar, t, list, k, alike)
    }

    /// Whether list of points `e` of template `t` holds a constraint, which
    /// constrains each of its points (point.constraints).
    pub(in crate::compile) fn constrains_its_points(&self, t: TemplateId, e: ElemId) -> bool {
        let (d, node) = (self.dast, self.elem(t, e).node);
        node != NodeId::NONE
            && d.children(node).iter().any(|&n| {
                d.kind(n) == NodeKind::Element
                    && ComponentType::from_tag(d.str(n)).is_some_and(ComponentType::is_a_constraint)
            })
    }

    /// The component written in template `t` that is entry `k` (1 the
    /// first) of its list of points `list`: one written in it, or, where
    /// its content is one reference to a list there or it extends one and
    /// has no content, that list's. None where the source alone doesn't
    /// say, and, with `alike`, where a list holds a constraint, which puts
    /// its entries elsewhere, or writes a style, which they are drawn in.
    fn entry_component(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        mut list: ElemId,
        k: i64,
        alike: bool,
    ) -> Option<ElemId> {
        let d = self.dast;
        let k = usize::try_from(k).ok()?.checked_sub(1)?;
        for _ in 0..16 {
            let el = self.elem(t, list);
            if !(el.component_type.holds_list_points() || el.component_type.is_over_value())
                || el.cloned
                || el.copy.unlinked()
                || el.node == NodeId::NONE
                || alike
                    && (self.constrains_its_points(t, list)
                        || d.attr_peek(el.node, "styleNumber").is_some())
            {
                return None;
            }
            let written: Vec<NodeId> = (d.children(el.node).iter().copied())
                .filter(|&n| d.kind(n) != NodeKind::Text || !d.str(n).trim().is_empty())
                .collect();
            let p = match (el.extend, &written[..]) {
                (Some(p), []) => p,
                (None, &[n]) if d.kind(n) == NodeKind::Macro => {
                    self.plan_ref_naming(ar, t, el.name_scope, n).ok()?
                }
                (None, _) => {
                    let mut items = Vec::new();
                    self.entries_within(t, list, 0, &mut items);
                    return match items.get(k) {
                        Some(&WrittenEntry::Component(x)) => Some(x),
                        Some(WrittenEntry::TextOf(_)) => None,
                        None => self.component_among_text(t, list, k),
                    };
                }
                _ => return None,
            };
            let plan = &ar.refs[p.index()];
            if plan.prop.is_some()
                || !plan.entries.is_empty()
                || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            {
                return None;
            }
            let (rt, x) = self.static_target(ar, t, p)?;
            if rt != t {
                return None;
            }
            list = x;
        }
        None
    }

    /// The `<point>` or `<vector>` written as entry `k` (0 the first) of
    /// list `list`, among entries written as text (`(1,2) <point/>`), where
    /// no other tag and no reference comes before it.
    fn component_among_text(&self, t: TemplateId, list: ElemId, k: usize) -> Option<ElemId> {
        use crate::components::ExtendValue;
        let (d, el) = (self.dast, self.elem(t, list));
        let mut at = 0;
        for &n in d.children(el.node) {
            match d.kind(n) {
                NodeKind::Text => {
                    let pieces = crate::components::values::list::split_pieces(d.str(n));
                    let pieces: Vec<&str> = (pieces.iter().map(|p| p.trim()))
                        .filter(|p| !p.is_empty())
                        .collect();
                    let whole = |p: &&str| p.starts_with('(') && p.ends_with(')');
                    if !pieces.iter().all(whole) {
                        return None;
                    }
                    at += pieces.len();
                }
                NodeKind::Element => {
                    let x = el.children.iter().find_map(|c| match *c {
                        Child::Elem(x) if self.elem(t, x).node == n => Some(x),
                        _ => None,
                    })?;
                    let one = matches!(
                        self.elem(t, x).component_type.def().extend_value,
                        Some(ExtendValue::Point(_) | ExtendValue::Attr("displacement"))
                    );
                    if !one {
                        return None;
                    }
                    if at == k {
                        return Some(x);
                    }
                    at += 1;
                }
                NodeKind::Other => {}
                NodeKind::Macro => return None,
            }
            if at > k {
                return None;
            }
        }
        None
    }

    /// What `name` names of element `e` of template `t` when it names its
    /// iterations' items ([`crate::components::ComponentDef::items_named`], ADR 0091): all of
    /// them (`vertices`, None), or the one numbered (`vertex2`, Some(2));
    /// nothing for a name its type has a prop of, or for a type with no
    /// such names.
    fn item_by_name(&self, t: TemplateId, e: ElemId, name: &str) -> Option<Option<i64>> {
        let el = &self.outlined(t).elems[e.index()];
        let named = el.component_type.def().items_named?;
        if !matches!(el.body, Body::Repeat { .. }) {
            return None;
        }
        // Also of a type with a prop of them all: an index into it names
        // the item (`$pl.vertices[2]`).
        if named.names.contains(&name) {
            return Some(None);
        }
        if el.component_type.prop_index(name).is_some() {
            return None;
        }
        let k: i64 = name.strip_prefix(named.one)?.parse().ok()?;
        (k >= 1).then_some(Some(k))
    }

    /// The type of the items reference `p`, planned from `t`, names all of
    /// by their name on what makes them (`$rp.vertices` of a
    /// `<regularPolygon>`, ADR 0091), where it names them so.
    pub(in crate::compile) fn names_all_items(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<ComponentType> {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.node == NodeId::NONE {
            return None;
        }
        let (rt, e) = self.static_target(ar, t, p)?;
        let &last = self.dast.macro_path(plan.node).last()?;
        let el = &self.outlined(rt).elems[e.index()];
        let name = self.dast.strings.get(last).trim();
        (last != el.name && self.item_by_name(rt, e, name) == Some(None))
            .then(|| el.component_type.def().item.map(|i| i.ty))?
    }

    /// The plan of reference `m` that names nothing, its error given: the
    /// missing value, and a box in its place in content.
    pub(in crate::compile) fn nothing(&self, ar: &mut Arenas, m: NodeId) -> RefId {
        ar.push_ref(RefPlan {
            then: None,
            hops: 0,
            steps: vec![Step::Nothing],
            prop: None,
            entries: Vec::new(),
            display: RefDisplay::Written,
            node: m,
        })
    }

    /// Reference `m` of attribute `decl`, which links its element to what it
    /// names ([`AttrDecl::links_each_case`]).
    ///
    /// [`AttrDecl::links_each_case`]: crate::components::AttrDecl::links_each_case
    pub(in crate::compile) fn plan_link(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        decl: &crate::components::AttrDecl,
        m: NodeId,
    ) -> Result<RefId> {
        let waited_on = std::mem::replace(&mut ar.waited_on, decl.links_each_case());
        let p = self.plan_ref(ar, t, scope, m);
        ar.waited_on = waited_on;
        p
    }

    pub(in crate::compile) fn plan_ref(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Result<RefId> {
        // `$$s` with no parentheses: its `<evaluate>` is the error, and
        // the reference names nothing, with nothing to say (#5118).
        if self.dast.is_bare_call_function(m) {
            return Ok(self.nothing(ar, m));
        }
        match self.plan_ref_naming(ar, t, scope, m) {
            // A reference that names nothing is an error where it is
            // written (DIAGNOSTICS-2.7), and missing: the element it is in still
            // builds, the blank in its place (DIAGNOSTICS-2.5, VALUES-1.2; ADR 0046).
            Err(e) if is_names_nothing(&e) => {
                // An index on what is indexed through a prop is a warning,
                // as the current core gives (`doenet-w0182`).
                if let Error::IndexThroughProp(..) = e {
                    let d = crate::Diagnostic::warning(e.code(), Some(m), e.to_string());
                    if !ar.warnings.contains(&d) {
                        ar.warnings.push(d);
                    }
                } else {
                    ar.error_at(m, &e);
                }
                Ok(self.nothing(ar, m))
            }
            Ok(r) => {
                let r = self.through_case_extend(ar, t, r);
                // An index after one function, in a call (`$$f[1](3)`,
                // `$$g[2](2)` of a group of one), selects nothing in any
                // state: an error at the call (DIAGNOSTICS-2.7, #4913).
                let plan = &ar.refs[r.index()];
                if self.dast.is_function_macro(m)
                    && !plan.entries.is_empty()
                    && plan.prop.is_some_and(|rp| {
                        rp.of.is_function() && Some(rp.sel) == rp.of.default_sel()
                    })
                {
                    let tag = plan.prop.map_or("function", |rp| rp.of.tag()).to_string();
                    ar.error_at(
                        m,
                        &Error::IndexSelectsNothing {
                            reference: self.dast.reference_written(m),
                            tag,
                        },
                    );
                    return Ok(self.nothing(ar, m));
                }
                // A literal index below 1 can never name anything: an
                // error where it is written (DIAGNOSTICS-2.7).
                let plan = &ar.refs[r.index()];
                let below_one = |ip: &IndexPlan| ip.constant_value().is_some_and(|k| k < 1);
                let bad = plan.entries.iter().any(|e| below_one(&e.index))
                    || plan.steps.iter().any(|s| match s {
                        Step::Iter(ip) | Step::Item(_, ip) => below_one(ip),
                        _ => false,
                    });
                if bad {
                    // One not a number at all is planned as 0, its error given.
                    let not_a_number = crate::Diagnostic::error(
                        Some(m),
                        &Error::BadIndex(self.dast.macro_written(m)),
                    );
                    if !ar
                        .warnings
                        .iter()
                        .any(|w| w.node == not_a_number.node && w.message == not_a_number.message)
                    {
                        ar.error_at(m, &Error::IndexBelowOne(self.dast.macro_written(m)));
                    }
                    return Ok(self.nothing(ar, m));
                }
                // Through a record item (`$d.P`) the index is the
                // iteration's own position, which names something always.
                // So has a name read in the iteration a repeat was copied
                // from (`$v`, #3811): the copy's own reference says it.
                // And one read through a tag that extends the iteration an
                // input's index names (`$h.v` of `<group name="h"
                // extend="$r[$k]"/>`): that tag says it (#3949).
                let through_a_tag = || {
                    ar.refs[r.index()].steps.iter().any(|s| {
                        matches!(s, Step::Iter(ip)
                            if ip.terms.iter().any(|t| matches!(t, IndexTerm::Cell(..))))
                    })
                };
                let in_copy = self
                    .dast
                    .macro_parts(m)
                    .all(|part| self.dast.part_indices(part).next().is_none())
                    && (!self.settled.bodies_from_iterations.is_empty() || through_a_tag());
                if !in_copy && !self.through_record(t, scope, m) {
                    self.info_index_from_input(ar, t, scope, r, m);
                }
                self.check_grid_address(ar, t, r, m);
                if self.check_coord_index(ar, t, r, m)
                    || self.check_point_index(ar, t, r, m)
                    || self.check_shape_point_coord(ar, t, r, m)
                {
                    return Ok(self.nothing(ar, m));
                }
                if let Err(error) = self.check_entry_of_part(ar, t, r, m) {
                    ar.error_at(m, &error);
                    return Ok(self.nothing(ar, m));
                }
                let past_one = |ip: &IndexPlan| ip.constant_value().is_some_and(|k| k > 1);
                let indexed = self.entry_read_of(t, scope, m).unwrap_or(r);
                let plan = &ar.refs[indexed.index()];
                if matches!(&plan.entries[..], [e] if past_one(&e.index))
                    || plan
                        .steps
                        .iter()
                        .any(|s| matches!(s, Step::Item(Collection::Gathered | Collection::ListPoints, ip) if past_one(ip)))
                {
                    ar.literal_indices.push((t, indexed));
                }
                self.spatial_coord(ar, t, r, m);
                if let Err(e) = self.check_responses_decided(ar, t, r, m) {
                    return self.undecided_in_choice(ar, m, e);
                }
                // An entry of a math that lists booleans is one (#5470).
                // Asked first: `ref_mut` copies the plan it gives.
                let plan = &ar.refs[r.index()];
                if plan.lists_booleans() && !plan.entries.is_empty() {
                    ar.ref_mut(r).then = Some(ValueText {
                        whether: Some(Whether::True),
                        ..ValueText::TEXT
                    });
                }
                Ok(r)
            }
            Err(e) => self.undecided_in_choice(ar, m, e),
        }
    }

    /// Error `e` of reference `m`. Where `m` is written in a `<choice>` and
    /// reads responses of undecided types, a blank in its place: the error
    /// is the reference's, and the input has its choices (DIAGNOSTICS-2.5,
    /// #5848).
    fn undecided_in_choice(&self, ar: &mut Arenas, m: NodeId, e: Error) -> Result<RefId> {
        if let Error::ResponseTypesUndecided { mark, .. } = &e
            && self
                .read_in(m)
                .is_some_and(|n| self.dast.str(n) == "choice")
        {
            ar.error_at(*mark, &e);
            return Ok(self.nothing(ar, m));
        }
        Err(e)
    }

    /// The tag reference `m` makes (its `extend`), which an error of what it
    /// is made from is at (TYPES-2.3), or `m` itself.
    fn made_from_or(&self, m: NodeId) -> NodeId {
        let d = self.dast;
        (0..d.len())
            .map(NodeId::from_index)
            .find(|&n| {
                d.kind(n) == NodeKind::Element
                    && d.attrs(n).any(|a| {
                        crate::dast::is_extend_attr(d.attr_name(a))
                            && d.attr_children(a).contains(&m)
                    })
            })
            .unwrap_or(m)
    }

    /// Reference `r`, written `m`, when it reads whole the responses of an
    /// answer whose response types what is written doesn't decide (bare,
    /// as its value, or `currentResponses` or `submittedResponses`): an
    /// error at it (`doenet-e0091`, TYPES-2.3); and one of an answer some of
    /// whose responses a repeat makes, which none reads yet. One naming it in
    /// `forAnswer`, or made into an `<answer>`, reads no response.
    fn check_responses_decided(
        &self,
        ar: &Arenas,
        t: TemplateId,
        r: RefId,
        m: NodeId,
    ) -> Result<()> {
        let (undecided, repeats) = (
            &self.settled.undecided_responses,
            &self.settled.considered_repeats,
        );
        if undecided.is_empty() && repeats.is_empty() {
            return Ok(());
        }
        let plan = &ar.refs[r.index()];
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return Ok(());
        };
        let answer = (self.template_up(t, plan.hops), x);
        let undecided = undecided.contains_key(&answer);
        // A repeat makes some, one per iteration (#3715).
        let each = (repeats.get(&answer)).is_some_and(|v| v.iter().any(|r| !r.2.is_empty()));
        if !undecided && !each {
            return Ok(());
        }
        let reads_them = match &plan.prop {
            None => true,
            Some(p) => matches!(&*p.name(), "currentResponses" | "submittedResponses"),
        };
        let d = self.dast;
        let names_it = (0..d.len()).map(NodeId::from_index).any(|n| {
            d.kind(n) == NodeKind::Element
                && d.attrs(n).any(|a| {
                    d.attr_children(a).contains(&m)
                        && (d.attr_name(a).eq_ignore_ascii_case("forAnswer")
                            || d.str(n) == "answer")
                })
        });
        if reads_them && !names_it && !undecided {
            return Err(Error::Unsupported(format!(
                "'${}', the responses of an <answer> that a <repeat> makes some of",
                d.macro_written(m)
            )));
        }
        if reads_them && !names_it {
            return Err(Error::ResponseTypesUndecided {
                written: format!("${}", d.macro_written(m)),
                mark: self.made_from_or(m),
            });
        }
        Ok(())
    }

    /// A point's third coordinate in a shape in space (`$pg.vertices[2][3]`,
    /// `$l.points[$k].z`, ADR 0137): of entry `k` of the points the shape's
    /// `inSpace` holds, where the DoenetML writes the shape with a point of
    /// three, or with one whose dimension is a value's.
    /// A point of such a shape, its points or its center read whole in text
    /// or math is what `inSpace` holds of it. Anywhere else one of a shape
    /// always in space is refused, an error at the reference: its points
    /// are two cells (ADR 0137). So is a list of the coordinates of one
    /// that may be in space (`$pg.vertices[2].xs`), a gap to close.
    fn spatial_coord(&self, ar: &mut Arenas, t: TemplateId, r: RefId, m: NodeId) {
        let Some(read) = self.spatial_read(ar, t, r, 0) else {
            return;
        };
        let read_as_math = read.third || self.read_in_text_or_math(m);
        // Its coordinates as a list (`$pg.vertices[2].xs`), which what holds
        // the point gives as one value: refused, as in a `<list>`, but in
        // parentheses of its own, where they are the tuple it is.
        if read_as_math
            && !read.third
            && self.names_coordinates(ar, r)
            && !self.alone_in_parentheses(m)
        {
            ar.error_at(
                m,
                &Error::Unsupported(format!(
                    "'${}' reads whole the coordinates of a point that may have three: read them by index",
                    self.dast.macro_written(m)
                )),
            );
            return;
        }
        // A repeat over its points reads each with its third (#2989).
        let d = self.dast;
        let repeated = || {
            (0..d.len()).map(NodeId::from_index).any(|n| {
                d.kind(n) == NodeKind::Element
                    && d.str(n) == "repeat"
                    && d.attr_peek(n, "for")
                        .is_some_and(|a| self.single_macro(a) == Some(m))
            })
        };
        if !read_as_math
            && (!read.always
                || if read.is_the_points() {
                    repeated()
                } else {
                    self.takes_a_live_point(m)
                })
        {
            return;
        }
        if !read_as_math {
            ar.error_at(
                m,
                &Error::Unsupported(format!(
                    "'${}' reads a point of a shape in three dimensions whole: read its coordinates by index",
                    self.dast.macro_written(m)
                )),
            );
            return;
        }
        let mut plan = ar.refs[r.index()].clone();
        read.point_at(&mut plan, read.third);
        ar.refs[r.index()] = plan;
    }

    /// Whether reference `m` is written with nothing beside it in
    /// parentheses (`<math>($P.xs)</math>`).
    fn alone_in_parentheses(&self, m: NodeId) -> bool {
        let d = self.dast;
        let text = |n: Option<&NodeId>| {
            n.filter(|&&n| d.kind(n) == NodeKind::Text)
                .map_or("", |&n| d.str(n).trim())
        };
        (0..d.len()).map(NodeId::from_index).any(|n| {
            d.kind(n) == NodeKind::Element && {
                let kids = d.children(n);
                kids.iter().position(|&k| k == m).is_some_and(|i| {
                    text(i.checked_sub(1).and_then(|i| kids.get(i))).ends_with('(')
                        && text(kids.get(i + 1)).starts_with(')')
                })
            }
        })
    }

    /// Where in what a shape holds its points in space (`inSpace`)
    /// reference `r` of template `t` reads: a point, all of them, its
    /// center, or a third coordinate. None for any other reference, and
    /// for a shape in the plane.
    fn spatial_read(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        r: RefId,
        depth: u8,
    ) -> Option<SpatialRead> {
        let plan = &ar.refs[r.index()];
        let rp = plan.prop?;
        let held = rp.of.prop_index("inSpace")?;
        let pair = |sel: PropSel| {
            let parts = sel.parts();
            rp.of
                .table_point_positions()
                .iter()
                .position(|pair| parts.len() == 2 && pair[..] == parts[..])
        };
        // A point, or the points, read whole.
        let whole = match (rp.sel, &plan.entries[..]) {
            (PropSel::At(PropAt::Item(_) | PropAt::List) | PropSel::TableList, []) => true,
            (PropSel::At(PropAt::List), [e]) => e.width == 2,
            // Its midpoint or its center too.
            (sel @ PropSel::Parts { list: false, .. }, []) => sel.parts().len() == 2,
            _ => false,
        };
        let third = match plan.entries.split_last() {
            Some((last, _)) => last.width == 1 && last.index.constant_value() == Some(3),
            None => false,
        };
        if !whole && !third {
            return None;
        }
        let (up, e) = self.target_in_iterations(ar, t, r)?;
        let always = self.written_spatial(ar, up, e, depth)?;
        // Entry 1 of what it holds is its points, and entry 2 its center.
        let plan = &ar.refs[r.index()];
        let rest = &plan.entries[..plan.entries.len() - usize::from(third)];
        let path = match (rp.sel, rest) {
            (PropSel::At(PropAt::Item(k)), []) => {
                vec![IndexPlan::constant(1), IndexPlan::constant(k as i64)]
            }
            (PropSel::At(PropAt::List) | PropSel::TableList, []) if whole => {
                vec![IndexPlan::constant(1)]
            }
            (PropSel::At(PropAt::List), [e]) if e.width == 2 => {
                vec![IndexPlan::constant(1), e.index.clone()]
            }
            (sel @ PropSel::Parts { list: false, .. }, []) => match pair(sel) {
                Some(k) => vec![IndexPlan::constant(1), IndexPlan::constant(k as i64 + 1)],
                None => {
                    // Its midpoint or its center, or a ray's points and
                    // direction, in their order.
                    let own = rp.of.def().combined_props.iter();
                    let own = own.filter(|(name, _)| {
                        rp.of
                            .resolve_prop(name)
                            .is_some_and(|sel| pair(sel).is_none())
                    });
                    let k = own
                        .map(|&(name, _)| rp.of.resolve_prop(name))
                        .position(|of| of.is_some_and(|of| of.parts()[..] == sel.parts()[..]));
                    vec![IndexPlan::constant(2 + k.unwrap_or(0) as i64)]
                }
            },
            _ => return None,
        };
        Some(SpatialRead {
            always,
            third,
            held: RefProp::of(rp.of, PropSel::At(PropAt::Position(held))),
            path,
        })
    }

    /// Whether reference `p` of template `t` names whole a point, or the
    /// points, of a shape in space, or of one whose dimension is a value's
    /// points' (ADR 0137).
    pub(in crate::compile) fn names_live_shape(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        self.spatial_read(ar, t, p, 0)
            .is_some_and(|read| !read.always && !read.third)
    }

    /// Whether reference `p` of template `t` names a point, or the points,
    /// of a shape in space, always or as a value's points are.
    pub(in crate::compile) fn is_in_space(&self, ar: &mut Arenas, t: TemplateId, p: RefId) -> bool {
        self.spatial_read(ar, t, p, 0).is_some()
    }

    /// The points reference `p` of template `t` names, a shape's of a
    /// value's dimension (`names_live_shape`), as math, each a reference:
    /// `n` where it names them all.
    pub(in crate::compile) fn live_shape_points(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        n: usize,
    ) -> Option<Vec<RefId>> {
        let read = self.spatial_read(ar, t, p, 0)?;
        if read.always || read.third {
            return None;
        }
        let paths = if read.is_the_points() {
            (1..=n)
                .map(|k| vec![IndexPlan::constant(1), IndexPlan::constant(k as i64)])
                .collect()
        } else {
            vec![read.path.clone()]
        };
        let plan = ar.refs[p.index()].clone();
        Some(
            paths
                .into_iter()
                .map(|path| {
                    let mut point = plan.clone();
                    SpatialRead { path, ..read }.point_at(&mut point, false);
                    ar.push_ref(point)
                })
                .collect(),
        )
    }

    /// The third coordinate and the count of coordinates of the point of a
    /// shape reference `p` of template `t` names whole (`$pg.vertices[2]`),
    /// where the shape is in space, or has as many dimensions as a value's
    /// points (ADR 0137). None for any other.
    pub(in crate::compile) fn live_vertex(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        depth: u8,
    ) -> Option<[RefId; 2]> {
        let read = self.spatial_read(ar, t, p, depth)?;
        // The list of its points is no one point.
        if read.third || read.is_the_points() {
            return None;
        }
        read.third_and_dims(ar, ar.refs[p.index()].clone())
    }

    /// The same of point `at` of the points `p` names whole, of a shape in
    /// space or of a value's dimension, read from the body of a repeat
    /// over them: in the template `at` is of, one below `t`.
    pub(in crate::compile) fn vertex_in_space(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        at: IndexPlan,
    ) -> Option<[RefId; 2]> {
        let mut read = self.spatial_read(ar, t, p, 0)?;
        if !read.is_the_points() {
            return None;
        }
        read.path.push(at);
        let mut plan = ar.refs[p.index()].clone();
        plan.hops += 1;
        read.third_and_dims(ar, plan)
    }

    /// Whether reference `m` is where a point of a value's dimension gives
    /// all its coordinates: alone in a point or what one or a vector takes
    /// its value from, or among the points of a shape that may be in space.
    fn takes_a_live_point(&self, m: NodeId) -> bool {
        let d = self.dast;
        (0..d.len()).map(NodeId::from_index).any(|n| {
            if d.kind(n) != NodeKind::Element {
                return false;
            }
            let of = |a: AttrId| (d.attr_children(a).contains(&m)).then(|| d.attr_name(a));
            let attribute = d.attrs(n).find_map(of);
            match (d.str(n), attribute) {
                ("point", None) => {
                    d.children(n).contains(&m)
                        && d.children(n)
                            .iter()
                            .all(|&c| c == m || self.is_not_content(c))
                }
                ("point", Some(name)) => matches!(name, "extend" | "copy" | "coords"),
                ("vector", Some(name)) => matches!(name, "tail" | "head"),
                ("polygon" | "polyline", Some(name)) => name == "vertices",
                ("line", Some(name)) => name == "through",
                ("lineSegment", Some(name)) => name == "endpoints",
                ("ray", Some(name)) => matches!(name, "endpoint" | "through"),
                _ => false,
            }
        })
    }

    /// Whether reference `m` is written in the content of an element that
    /// shows it or reads it in math, outside a graph, where it would be a
    /// point drawn.
    fn read_in_text_or_math(&self, m: NodeId) -> bool {
        let d = self.dast;
        let holder = |x: NodeId| {
            (0..d.len())
                .map(NodeId::from_index)
                .find(|&n| d.kind(n) == NodeKind::Element && d.children(n).contains(&x))
        };
        let Some(reader) = holder(m) else {
            // In an attribute, or in the document itself.
            return !(0..d.len()).map(NodeId::from_index).any(|n| {
                d.kind(n) == NodeKind::Element
                    && d.attrs(n).any(|a| d.attr_children(a).contains(&m))
            });
        };
        let reads = crate::components::ComponentType::from_tag(d.str(reader)).is_some_and(|ty| {
            use crate::components::ChildrenKind;
            let point = matches!(
                ty.text_kind(),
                Some(crate::components::TextKind::Coords(..))
            );
            !point
                && match ty.def().children.kind {
                    ChildrenKind::Rendered | ChildrenKind::Math => true,
                    ChildrenKind::Value => ty.def().default_prop.is_some(),
                    ChildrenKind::List | ChildrenKind::None => false,
                }
        });
        let mut at = Some(reader);
        while let Some(n) = at {
            if d.str(n) == "graph" {
                return false;
            }
            at = holder(n);
        }
        reads
    }

    /// Whether reference `p` names, as a list, the coordinates of a point:
    /// `$P.xs`, or a vertex's, `$pg.vertices[2].xs`, planned as the vertex.
    pub(in crate::compile) fn names_coordinates(&self, ar: &Arenas, p: RefId) -> bool {
        let plan = &ar.refs[p.index()];
        let Some(rp) = plan.prop.filter(|_| plan.then.is_none()) else {
            return false;
        };
        let d = self.dast;
        let point = match &plan.entries[..] {
            [] => matches!(rp.sel, PropSel::Parts { .. } | PropSel::At(PropAt::Item(_))),
            [entry] => entry.width == 2,
            _ => false,
        };
        // Not another list of parts (a matrix's `matrixSize`).
        rp.sel.is_list_parts()
            && plan.entries.is_empty()
            && rp.of.prop_index("numDimensions").is_some()
            || point
                && !d.macro_ends_in_index(plan.node)
                && (d.macro_path(plan.node).last())
                    .is_some_and(|&name| d.strings.get(name).trim() == "xs")
    }

    /// Whether reference `p` names, as a list, several values of one
    /// component: a point's coordinates, a matrix's `matrixSize`.
    pub(in crate::compile) fn names_parts(&self, ar: &Arenas, p: RefId) -> bool {
        let plan = &ar.refs[p.index()];
        plan.then.is_none()
            && plan.entries.is_empty()
            && plan.prop.is_some_and(|rp| rp.sel.is_list_parts())
            || self.names_coordinates(ar, p)
    }

    /// Whether reference `p` of template `t` names, as a list, coordinates
    /// (`names_coordinates`) of a point whose tuple the source doesn't
    /// write, so what counts them may be a value.
    pub(in crate::compile) fn names_live_coordinates(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        self.names_coordinates(ar, p)
            && !(self.static_target(ar, t, p))
                .is_some_and(|(rt, e)| self.written_dims(rt, e).is_some())
    }

    /// Whether element `e` of template `t` writes a point of three
    /// coordinates in an attribute that keeps them (ADR 0137).
    /// one of its own or a reference to one, or is another's extension that
    /// writes no points of its own.
    ///
    /// Some(true) where the DoenetML fixes it, Some(false) where a point
    /// has as many coordinates as a value's entry
    /// ([`names_live_entry`](Self::names_live_entry)).
    pub(in crate::compile) fn written_spatial(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        depth: u8,
    ) -> Option<bool> {
        // One question (`depth` 0) asks of each shape once: shapes that
        // name points of one another, or of themselves, would be asked of
        // twice as often at each step, and without end.
        if depth == 0 {
            ar.spatial_asked.clear();
        }
        if let Some(&known) = ar.spatial_asked.get(&(t, e)) {
            return known;
        }
        // While it is being answered it adds nothing to its own answer.
        ar.spatial_asked.insert((t, e), None);
        let answer = self.written_spatial_of(ar, t, e, depth);
        ar.spatial_asked.insert((t, e), answer);
        answer
    }

    /// [`written_spatial`](Self::written_spatial), asked of a shape for the
    /// first time.
    fn written_spatial_of(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        depth: u8,
    ) -> Option<bool> {
        let d = self.dast;
        let el = self.elem(t, e);
        // An element no source writes (a copy's clone) writes no point.
        if el.node == NodeId::NONE {
            return None;
        }
        // The attributes that give its points: a list of them, or one each
        // (a ray's).
        let of = el.component_type;
        let lists = of.def().attributes.iter().any(|decl| {
            matches!(
                decl.kind,
                crate::components::AttrKind::Points { spatial: true, .. }
            )
        });
        let written: Vec<_> = of
            .def()
            .attributes
            .iter()
            .filter(|decl| match decl.kind {
                crate::components::AttrKind::Points { spatial, .. } => spatial,
                crate::components::AttrKind::Point => !lists,
                _ => false,
            })
            .filter_map(|decl| d.attr_peek(el.node, decl.name))
            .collect();
        if written.is_empty() || of.prop_index("inSpace").is_none() {
            let (t, e) = self.static_target(ar, t, el.extend.filter(|_| depth < 32)?)?;
            return self.written_spatial(ar, t, e, depth + 1);
        }
        let has_three = |a: AttrId| {
            let Ok(mt) = self.math_text(d.attr_children(a)) else {
                return false;
            };
            let toks = &mt.toks;
            let (mut i, mut depth, mut start) = (0, 0i32, 0);
            while i < toks.len() {
                match toks[i] {
                    Token::LParen => {
                        if depth == 0 {
                            start = i;
                        }
                        depth += 1;
                    }
                    Token::RParen => {
                        depth -= 1;
                        if depth == 0
                            && expr::tuple_entries(&toks[start..=i])
                                .is_some_and(|entries| entries.len() == 3)
                        {
                            return true;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            false
        };
        // A segment's midpoint beside its one endpoint gives it too.
        let midpoint = d
            .attr_peek(el.node, "midpoint")
            .map_or(&[][..], |a| d.attr_children(a));
        if written.iter().any(|&a| has_three(a)) {
            return Some(true);
        }
        let mut live = None;
        let of_each = written.iter().map(|&a| d.attr_children(a));
        for n in of_each.chain([midpoint]).flat_map(|c| self.lone_macros(c)) {
            if let Ok(q) = self.plan_ref_naming(ar, t, el.name_scope, n) {
                if self.names_three(ar, t, q, 0) {
                    return Some(true);
                }
                if self.names_live_entry(ar, t, q, depth) {
                    live = Some(false);
                }
            }
        }
        live
    }

    /// The references among `nodes`, a list of points as written, each of
    /// which is a piece of its own: outside brackets, and beside nothing
    /// but space, a comma, a bracketed piece or another reference (the
    /// space between two of which is no text): `$n (1,2)`, not `($n,2)` or
    /// `$n+(1,2)`.
    pub(super) fn lone_macros(&self, nodes: &[NodeId]) -> Vec<NodeId> {
        let d = self.dast;
        let text = |k: Option<usize>| {
            k.and_then(|k| nodes.get(k))
                .map(|&n| (d.kind(n) == NodeKind::Text).then(|| d.str(n)))
        };
        let mut depth = 0i32;
        let mut lone = Vec::new();
        for (k, &n) in nodes.iter().enumerate() {
            match d.kind(n) {
                NodeKind::Text => {
                    for c in d.str(n).chars() {
                        depth += match c {
                            '(' | '[' | '{' => 1,
                            ')' | ']' | '}' => -1,
                            _ => 0,
                        };
                    }
                }
                NodeKind::Macro if depth == 0 => {
                    let apart = |c: char| c.is_whitespace() || c == ',';
                    let before = match text(k.checked_sub(1)) {
                        None | Some(None) => true,
                        Some(Some(s)) => s.ends_with(|c: char| apart(c) || c == ')'),
                    };
                    let after = match text(Some(k + 1)) {
                        None | Some(None) => true,
                        Some(Some(s)) => s.starts_with(|c: char| apart(c) || c == '('),
                    };
                    if before && after {
                        lone.push(n);
                    }
                }
                _ => {}
            }
        }
        lone
    }

    /// What a name after a point (`$l.points[1].x`, `$c.nextControls[2].xs`)
    /// selects of it: a coordinate (`x`, `y`, `z`, `x1`.., or `1`, `2`),
    /// or the whole point (`xs`, `coords`), or the coordinate an index
    /// after those names (`.xs[1]`); none of the point's other props.
    fn point_part(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        name: StrId,
        part: crate::dast::PathPart,
        display: &dyn std::fmt::Display,
    ) -> Result<Option<IndexPlan>> {
        let d = self.dast;
        let name = d.strings.get(name).trim();
        let mut indices = d.part_indices(part);
        let k = match name {
            "x" | "x1" | "1" => 1,
            "y" | "x2" | "2" => 2,
            "z" | "x3" | "3" => 3,
            "xs" | "coords" => {
                let first = indices.next();
                if indices.next().is_some() {
                    return Err(Error::PathTooDeep(display.to_string()));
                }
                return match first {
                    Some(expr) => Ok(Some(self.plan_entry_index(ar, t, scope, expr, display)?)),
                    None => Ok(None),
                };
            }
            _ => return Err(Error::PathTooDeep(display.to_string())),
        };
        if indices.next().is_some() {
            return Err(Error::PathTooDeep(display.to_string()));
        }
        Ok(Some(IndexPlan::constant(k)))
    }

    /// The coordinate the parts after part `i`, a point, name: `.x` alone,
    /// or the point's `coords` or `xs` and then `.x`
    /// (`$pg.vertices[3].coords.x`, NAMES-1.3, #4417). Too deep
    /// otherwise.
    #[allow(clippy::too_many_arguments)]
    fn coord_after(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        names: &[StrId],
        parts: &[crate::dast::PathPart],
        i: usize,
        display: &dyn std::fmt::Display,
    ) -> Result<Option<IndexPlan>> {
        let d = self.dast;
        match parts.len() - i {
            2 => self.point_part(ar, t, scope, names[i + 1], parts[i + 1], display),
            3 if matches!(d.strings.get(names[i + 1]).trim(), "coords" | "xs")
                && d.part_indices(parts[i + 1]).next().is_none() =>
            {
                self.point_part(ar, t, scope, names[i + 2], parts[i + 2], display)
            }
            _ => Err(Error::PathTooDeep(display.to_string())),
        }
    }

    /// How many entries what the last index of reference `r`, which a value
    /// gives, goes into is written with, and whether that is a math named
    /// whole (`$w[$n]`), which something may change; an item of a list, or
    /// an entry in it, is taken as written, as by a literal index. None
    /// where the last index is a literal, one before it isn't, or the
    /// DoenetML doesn't write the entries.
    fn written_end(&self, ar: &Arenas, t: TemplateId, r: RefId) -> Option<(usize, bool)> {
        let plan = &ar.refs[r.index()];
        let (last, before) = plan.entries.split_last()?;
        let [Step::Elem(x)] = plan.steps[..] else {
            return None;
        };
        if !last.index.is_dynamic() {
            return None;
        }
        let path: Vec<usize> = (before.iter())
            .map(|e| (usize::try_from(e.index.constant_value()?).ok()).filter(|&k| k > 0))
            .collect::<Option<_>>()?;
        let up = self.template_up(t, plan.hops);
        let prop = plan.prop?;
        if prop.sel == PropSel::At(PropAt::List) {
            let (&first, inside) = path.split_first()?;
            return Some((self.written_item_entries(ar, up, x, first, inside)?, false));
        }
        // A point's coordinates (`$P.xs[$n]`), as many as are written.
        if prop.sel.is_list_parts() && path.is_empty() && prop.name() == "xs" {
            return Some((self.fixed_coordinates(ar, up, x)?, false));
        }
        let ty = self.elem(up, x).component_type;
        let whole =
            Some(prop.sel) == ty.handle_sel() || ty.resolve_prop("entries") == Some(prop.sel);
        if !whole {
            return None;
        }
        let n = self.written_entries_at(ar, up, x, &path)?;
        Some((n, path.is_empty()))
    }

    /// Whether item `k` (from 1) of list `x` of template `t` is a reference
    /// to what a reader types ([`Self::shape_typed`]), after items each
    /// written as one (`$m 2`).
    fn item_shape_typed(&self, t: TemplateId, x: ElemId, k: i64) -> bool {
        let (row, d) = (self.elem(t, x), self.dast);
        if row.node == NodeId::NONE || row.extend.is_some() || d.kind(row.node) != NodeKind::Element
        {
            return false;
        }
        let mut before = k - 1;
        for &c in d.children(row.node) {
            match d.kind(c) {
                NodeKind::Text => {
                    let text = d.str(c);
                    let pieces = crate::components::values::list::split_pieces(text);
                    let n = pieces.iter().filter(|p| !p.trim().is_empty()).count();
                    if n > 0
                        && !text.starts_with(char::is_whitespace)
                        && c != d.children(row.node)[0]
                    {
                        return false;
                    }
                    before -= i64::try_from(n).unwrap_or(i64::MAX);
                }
                NodeKind::Macro if d.macro_path(c).len() == 1 && !d.macro_has_index(c) => {
                    let Some((_, (st, s))) = self.source_named(t, row.name_scope, c) else {
                        return false;
                    };
                    if before == 0 {
                        return self.shape_typed(st, s, 0);
                    }
                    let tag = self.elem(st, s).component_type.tag();
                    if !matches!(tag, "math" | "number" | "integer") && !self.shape_typed(st, s, 0)
                    {
                        return false;
                    }
                    before -= 1;
                }
                _ => return false,
            }
            if before < 0 {
                return false;
            }
        }
        false
    }

    /// Whether `plan`, of template `t`, is one of a shape's points of which
    /// it always has as many (a line's two) by the one index `c`, and the
    /// input `c` reads starts at one of them.
    fn copied_point_there(&self, ar: &Arenas, t: TemplateId, plan: &RefPlan, c: RefId) -> bool {
        let (Some(rp), [entry]) = (plan.prop, &plan.entries[..]) else {
            return false;
        };
        let Some(n) = table_points(rp, entry.width.into()) else {
            return false;
        };
        plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            && matches!(entry.index.terms[..], [IndexTerm::Cell(at, false)] if at == c)
            && matches!(self.ref_target(ar, t, c), Ok((_, Some(at)))
                if self.typed_at_load(at, 0)
                    .and_then(|v| v.trim().parse::<usize>().ok())
                    .is_some_and(|k| (1..=n).contains(&k)))
    }

    /// Whether reference `m` is the one name of a group and an index past the
    /// one component it holds, which the DoenetML fixes (`$g[$five]`,
    /// DIAGNOSTICS-2.7, #5839).
    pub(in crate::compile) fn past_the_one_in_a_group(
        &self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> bool {
        let d = self.dast;
        let (&[name], Some(part)) = (d.macro_path(m), d.macro_parts(m).next()) else {
            return false;
        };
        let mut indices = d.part_indices(part);
        let (Some(index), None) = (indices.next(), indices.next()) else {
            return false;
        };
        let Ok(Some((hops, x))) = self.lookup_in_doc(t, scope, name, 0, m) else {
            return false;
        };
        let group = self.elem(self.template_up(t, hops), x).component_type;
        group.plays(Role::Group)
            && (self.fixed_text(t, scope, index))
                .and_then(|text| text.trim().parse::<usize>().ok())
                .is_some_and(|k| k > 1)
    }

    /// How many entries list `x` of template `t` has, where it is written
    /// as text alone.
    pub(super) fn written_length(&self, t: TemplateId, x: ElemId) -> Option<usize> {
        let (el, d) = (self.elem(t, x), self.dast);
        let is_written = el.node != NodeId::NONE
            && d.kind(el.node) == NodeKind::Element
            && d.str(el.node) == "list"
            && d.attrs(el.node)
                .all(|a| matches!(d.attr_name(a), "name" | "type" | "hide" | "fixed"));
        if !is_written {
            return None;
        }
        let [text] = d.children(el.node) else {
            return None;
        };
        (d.kind(*text) == NodeKind::Text).then(|| {
            (crate::components::values::list::split_pieces(d.str(*text)).iter())
                .filter(|p| !p.trim().is_empty())
                .count()
        })
    }

    /// Whether every value slider `x` of template `t` takes is a place
    /// among `length`: whole numbers from 1 to it, each written.
    fn slides_within(&self, t: TemplateId, x: ElemId, length: usize) -> bool {
        let (el, d) = (self.elem(t, x), self.dast);
        if el.component_type.tag() != "slider"
            || el.node == NodeId::NONE
            || d.copy_kind(el.node).is_some()
            || d.attr_peek(el.node, "bindValueTo").is_some()
            || d.attr_peek(el.node, "type").is_some()
        {
            return false;
        }
        let whole = |name: &str| -> Option<usize> {
            let text = self.attr_text(d.attr_peek(el.node, name)?)?;
            text.trim().parse().ok()
        };
        whole("from").is_some_and(|k| k >= 1)
            && whole("to").is_some_and(|k| k <= length)
            && whole("step").is_some_and(|k| k >= 1)
    }

    /// Whether a button can write a value of number `x` of template `t`, one
    /// written as a number, that is no place among `length`: one written as
    /// anything but a place among them (`newValue="$j+3"`).
    fn button_writes_past(&self, t: TemplateId, x: ElemId, length: usize) -> bool {
        let (el, d) = (self.elem(t, x), self.dast);
        if !matches!(el.component_type.tag(), "number" | "integer" | "math")
            || !self.action_writes(t, x)
        {
            return false;
        }
        NodeId::below(d.len()).any(|n| {
            d.kind(n) == NodeKind::Element
                && d.str(n) == "updateValue"
                && d.attr_peek(n, "target").is_some_and(|a| {
                    matches!(d.attr_children(a), &[k] if d.kind(k) == NodeKind::Macro
                        && d.macro_path(k) == [el.name])
                })
                && d.attr_peek(n, "newValue").is_some_and(|a| {
                    !self
                        .attr_text(a)
                        .and_then(|text| text.trim().parse::<usize>().ok())
                        .is_some_and(|k| (1..=length).contains(&k))
                })
        })
    }

    /// A permanent info at reference `m`, planned as `r` from template
    /// `t`, when an index of it is read from an input: some values the
    /// reader enters name nothing, and the reference is a blank then. It
    /// is decided from the source at compile, from the start and for
    /// good (#3949, DIAGNOSTICS-2.2, ADR 0013).
    pub(in crate::compile) fn info_index_from_input(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        r: RefId,
        m: NodeId,
    ) {
        // A property of an entry is read through a component made for the
        // entry: the index is in what that one extends (#4378).
        let r = self.entry_read_of(t, scope, m).unwrap_or(r);
        if let Some(end) = self.written_end(ar, t, r) {
            ar.written_ends.insert(m, end);
        }
        let plan = &ar.refs[r.index()];
        let indices = plan
            .entries
            .iter()
            .map(|e| &e.index)
            .chain(plan.steps.iter().filter_map(|s| match s {
                Step::Iter(ip) | Step::Item(_, ip) => Some(ip),
                _ => None,
            }));
        let from_input = indices
            .flat_map(|ip| ip.terms.iter())
            .filter_map(|term| match term {
                IndexTerm::Cell(c, _) => Some(*c),
                _ => None,
            })
            .find(|&c| {
                // Where the path ends, which may be inside an iteration
                // or a branch it goes through (`$r[2][$r[1][1]]`).
                matches!(ar.refs[c.index()].steps.last(), Some(Step::Elem(_)))
                    && matches!(
                        self.ref_target(ar, t, c),
                        Ok((_, Some((rt, x)))) if self.reads_input(rt, x, 0)
                    )
            });
        // Into a list of a written length, an index every value of which
        // is a place in it has none; nor has one only buttons write, unless
        // one can write a place past them (#5181).
        let whole_index = match (&plan.entries[..], &plan.steps[..]) {
            ([entry], &[Step::Elem(x)]) => match entry.index.terms[..] {
                [IndexTerm::Cell(c, _)] => self
                    .written_length(self.template_up(t, plan.hops), x)
                    .zip(Some(c)),
                _ => None,
            },
            _ => None,
        };
        if let Some((length, c)) = whole_index
            && let Ok((_, Some((rt, x)))) = self.ref_target(ar, t, c)
        {
            if from_input.is_some() && self.slides_within(rt, x, length) {
                return;
            }
            if from_input.is_none() && self.button_writes_past(rt, x, length) {
                let message = format!(
                    "'${}' names nothing for some values of '${}', which a reader changes with a button: it shows a blank then",
                    self.dast.macro_written(m),
                    ar.ref_display(self.dast, c)
                );
                ar.warn(self.extend_mark(m), "doenet-i0054", &message);
                return;
            }
        }
        // A copy holds the point it was made with: where that is there, no
        // reader makes it missing (COPIES-1.5, #3949).
        if let Some(c) = from_input
            && self.copied_point_there(ar, t, plan, c)
            && self.in_copy_attr(m)
        {
            return;
        }
        let written = || self.dast.macro_written(m);
        // One written as an expression or a tag (`$l[round($s+3)]`,
        // `$l[<number>$i</number>]`), which the plan holds as a number of
        // its own: what its source reads.
        let d = self.dast;
        let from_input = from_input
            .map(|c| ar.ref_display(self.dast, c))
            // Or an entry of a list written with a reference to an input
            // there (`$mm[1]` of `<list>$mi 3</list>`, #4923).
            .or_else(|| {
                d.macro_parts(m)
                    .flat_map(|part| d.part_indices(part))
                    .flatten()
                    .copied()
                    .find(|&n| self.written_entry_reads_input(t, scope, n))
                    .map(|n| d.macro_written(n))
            })
            .or_else(|| {
                plan.entries
                    .iter()
                    .any(|e| {
                        e.index
                            .terms
                            .iter()
                            .any(|term| matches!(term, IndexTerm::Cell(..)))
                    })
                    .then(|| self.index_input(t, scope, m))
                    .flatten()
            });
        let message = match from_input {
            Some(c) => format!(
                "'${}' names nothing for some values of '${}', which a reader enters: it shows a blank then",
                written(),
                c
            ),
            // An index into a repeat or a list whose length is read from
            // an input: past the length a reader enters, it names nothing.
            None => {
                let rt = self.template_up(t, plan.hops);
                // The attributes a count follows: a repeat's, or what a
                // type whose count is structural declares (a sequence's).
                // Through a name path (`$sec1.r[1]`): from the last
                // element of the template the reference starts in.
                let lead = plan
                    .steps
                    .iter()
                    .take_while(|s| matches!(s, Step::Elem(_)))
                    .count();
                let steps = &plan.steps[lead.saturating_sub(1)..];
                let length = match (steps, plan.entries.is_empty()) {
                    // The first of a repeat for the list that a repeat
                    // around the reference is for: there while it is read.
                    ([Step::Elem(x), Step::Iter(ip), ..], _)
                        if ip.constant_value() == Some(1) && self.within_same_for(t, rt, *x) =>
                    {
                        None
                    }
                    // Into what an iteration holds that is counted by an
                    // input (`$r[1][2]` of a repeat of `$s`, #3798).
                    (
                        [
                            Step::Elem(x),
                            Step::Iter(_),
                            Step::Elem(y),
                            Step::Iter(_),
                            ..,
                        ],
                        _,
                    ) if self.length_from_input(rt, *x, REPEAT_COUNT_ATTRS).is_none() => (|| {
                        let Body::Repeat { template: it } = self.outlined(rt).elems[x.index()].body
                        else {
                            return None;
                        };
                        let (st, s) = self.copy_source(ar, it, *y)?;
                        let count = self.count_attrs(self.elem(st, s).component_type)?;
                        self.length_from_input(st, s, count)
                    })(
                    ),
                    ([Step::Elem(x), Step::Iter(_), ..], _) => self
                        .repeat_length_from_input(ar, rt, *x)
                        .or_else(|| self.entries_set_by_input(rt, *x)),
                    ([Step::Elem(x)], false) => self
                        .count_attrs(self.elem(rt, *x).component_type)
                        .and_then(|count| self.length_from_input(rt, *x, count))
                        .or_else(|| {
                            // A list holding one (`<list>1 <sequence
                            // length="$k"/></list>`): past its fixed
                            // entries (#3798).
                            let at = plan.entries.first()?.index.constant_value()?;
                            let (fixed, length) = self.list_counted_by_input(rt, *x)?;
                            (at > fixed as i64).then_some(length)
                        })
                        // The hide of an operator's result (`$c[2].hidden`).
                        .or_else(|| {
                            plan.then.filter(|then| then.hide)?;
                            self.results_counted_by_input(rt, *x, 0)
                        }),
                    // A property after an entry of a list operator's results
                    // (`$c[2].fixed`), whose count a reader sets through its
                    // operands (#5180).
                    ([Step::Elem(x), Step::Item(Collection::Items, ip)], true)
                        if ip.constant_value().is_some() && plan.prop.is_some() =>
                    {
                        self.results_counted_by_input(rt, *x, 0)
                    }
                    // One the plan reads off the operator itself (`$c[2].hidden`).
                    ([Step::Elem(x)], true)
                        if plan.prop.is_some()
                            && self.dast.macro_has_index(m)
                            && self.elem(rt, *x).component_type.live_len().is_some() =>
                    {
                        self.results_counted_by_input(rt, *x, 0)
                    }
                    // Past what a collect's group always holds (#3798).
                    ([Step::Elem(x), Step::Item(Collection::Gathered, ip)], true) => (|| {
                        let at = ip.constant_value()?;
                        if let Some((fixed, length)) = self.list_counted_by_input(rt, *x) {
                            return (at > fixed as i64).then_some(length);
                        }
                        // A collect from a repeat a reader counts: as few
                        // as none (#3798).
                        let el = self.elem(rt, *x);
                        if el.node == NodeId::NONE
                            || el.extend.is_some()
                            || self.dast.str(el.node) != "collect"
                        {
                            return None;
                        }
                        let (st, r) = self.attr_named(rt, *x, "from")?;
                        self.length_from_input(st, r, REPEAT_COUNT_ATTRS)
                    })(
                    ),
                    _ => None,
                };
                match (length, &plan.steps[..], plan.entries.is_empty()) {
                    // One an action reads: what it does then is the
                    // action's (#5179).
                    (Some(_), ..) if self.in_action_attr(m) => return,
                    // One a `copy` reads: the copy holds the value it was
                    // made with, which no reader makes missing (#3798).
                    (Some(_), ..) if self.in_copy_attr(m) => return,
                    // One of a choice there only while its list has it.
                    _ if self.dast.live_choice_macro(m).is_some() => return,
                    (Some(length), ..) => format!(
                        "'${}' names nothing while what it indexes is shorter, and its length is read from '${length}', which a reader enters: it shows a blank then",
                        written()
                    ),
                    // What a copy takes at the load has nothing there
                    // (DIAGNOSTICS-2.6).
                    _ if self.copied_entry_missing(t, scope, m) => format!(
                        "'${}' names nothing in the value copied, which is what a reader enters as it is at the start: it shows a blank",
                        written()
                    ),
                    // Past what one of the cases holds there.
                    _ if let Some(when) = self.some_case_is_shorter(t, scope, m) => {
                        format!("'${}' names nothing {when}", written())
                    }
                    // A math that is one number, whatever number a reader
                    // or the variant makes it.
                    (None, [Step::Elem(x)], false) if self.one_number_given(rt, *x) => format!(
                        "'${}' names nothing while what it indexes is one number: it shows a blank then",
                        written()
                    ),
                    // As many of a function's extrema as the formula a
                    // reader enters has.
                    (None, [Step::Elem(x)], false)
                        if plan
                            .prop
                            .as_ref()
                            .is_some_and(|p| super::entries::is_extrema(&p.name()))
                            && self.formula_from_input(rt, *x) =>
                    {
                        format!(
                            "'${}' names nothing while the function has fewer, and its formula is read from what a reader enters: it shows a blank then",
                            written()
                        )
                    }
                    // A property of the one picked, an option of which
                    // holds nothing: in every variant (#2854).
                    (None, [.., Step::Iface(c, path)], true)
                        if !path.is_empty()
                            && !self.choice(*c).reactive
                            && self.nothing_in_some(*c) =>
                    {
                        format!(
                            "'${}' names nothing while the option picked holds nothing: it shows a blank then",
                            written()
                        )
                    }
                    // A conditional with no `<else>`, which may show
                    // nothing (DIAGNOSTICS-2.9, #5180).
                    (None, [Step::Elem(_), Step::Iface(cid, path)], _)
                        if path.is_empty()
                            && self.choice(*cid).reactive
                            && self.choice(*cid).conditions.iter().all(|c| {
                                // One written `true` always shows its case.
                                c.is_some_and(|a| {
                                    self.attr_text(a).is_none_or(|text| {
                                        !text.trim().eq_ignore_ascii_case("true")
                                    })
                                })
                            })
                            && self.dast.macro_has_index(m) =>
                    {
                        format!(
                            "'${}' names nothing while no case is shown: it shows a blank then",
                            written()
                        )
                    }
                    // A list input's: as many as a reader enters.
                    // Or a list's that holds one (#5779).
                    (None, [Step::Elem(x), rest @ ..], no_entry)
                        if match rest {
                            [] => !no_entry && self.is_list_input(rt, *x),
                            [Step::Iter(at)] => {
                                at.constant_value().is_some()
                                    && self.list_of_a_list_input(ar, rt, *x)
                            }
                            _ => false,
                        } =>
                    {
                        format!(
                            "'${}' names nothing while a reader has entered fewer: it shows a blank then",
                            written()
                        )
                    }
                    // An entry of what a reader types in a math or a
                    // matrix input, or of a math that is it: the math
                    // typed may have none there.
                    // A coordinate by name of what a reader types in a math
                    // input, read where a blank is no operand: not through
                    // a math, nor in a condition (DIAGNOSTICS-2.9).
                    (None, [Step::Elem(x)], true)
                        if plan
                            .prop
                            .as_ref()
                            .is_some_and(|p| matches!(&*p.name(), "x" | "y" | "z"))
                            && match self.elem(rt, *x).component_type.tag() {
                                "mathInput" => !self.is_list_input(rt, *x),
                                "point" | "vector" => {
                                    self.shape_typed(rt, *x, 0) && !self.in_binding(m)
                                }
                                _ => false,
                            }
                            && !self.inside_when(m) =>
                    {
                        format!(
                            "'${}' names nothing while what a reader enters has nothing there: it shows a blank then",
                            written()
                        )
                    }
                    // The categories a tally finds, as many as the values
                    // of a list a reader decides the count of hold.
                    (None, [Step::Elem(x)], false)
                        if plan.prop.as_ref().is_some_and(|p| p.name() == "categories")
                            && self.tally_counted_by_input(rt, *x) =>
                    {
                        format!(
                            "'${}' names nothing while the values tallied hold fewer categories, and how many values there are is what a reader enters: it shows a blank then",
                            written()
                        )
                    }
                    // An entry of a response a reader enters or submits,
                    // or of the feedbacks shown for it.
                    (None, [Step::Elem(x)] | [Step::Elem(_), Step::Elem(x)], false)
                        if self.dast.macro_has_index(m)
                            && plan.prop.as_ref().is_some_and(|p| {
                                matches!(
                                    &*p.name(),
                                    "response"
                                        | "responseTexts"
                                        | "submitted"
                                        | "submittedTexts"
                                        | "_feedbacks[]"
                                )
                            })
                            && matches!(
                                self.elem(rt, *x).component_type.tag(),
                                "answer" | "choice" | "choiceInput" | "award" | "response"
                            )
                            && plan.entries.first().is_none_or(|e| {
                                e.index.constant_value().is_none_or(|k| {
                                    self.most_entered(rt, *x)
                                        .is_none_or(|most| k <= most as i64)
                                        && !self.always_entered(rt, plan, k)
                                })
                            }) =>
                    {
                        format!(
                            "'${}' names nothing while what a reader has entered has nothing there: it shows a blank then",
                            written()
                        )
                    }
                    // What a reader has chosen in a choice input that
                    // chooses several: as few as none (#5180).
                    (None, [Step::Elem(x)], false)
                        if self.dast.macro_has_index(m)
                            && plan.prop.as_ref().is_some_and(|p| {
                                matches!(&*p.name(), "selectedValues" | "selectedIndices")
                            })
                            && self.selects_multiple(rt, *x) =>
                    {
                        format!(
                            "'${}' names nothing while a reader has chosen fewer: it shows a blank then",
                            written()
                        )
                    }
                    // What a pattern's placeholders matched, where the
                    // math matched, the pattern or the parameters are what
                    // a reader enters: it may match fewer (#5180).
                    (None, [Step::Elem(x)], false)
                        if self.dast.macro_has_index(m)
                            && plan
                                .prop
                                .as_ref()
                                .is_some_and(|p| p.name() == "patternMatches")
                            && self.matches_from_input(rt, *x)
                            && !self.shown_while_it_holds(t, scope, rt, *x, m) =>
                    {
                        format!(
                            "'${}' names nothing while there are fewer matches, and what is matched is what a reader enters: it shows a blank then",
                            written()
                        )
                    }
                    // An entry of an item of a list that is what a reader
                    // types (`$k[1][5]` of `<list>$m 2</list>`, #5214).
                    (None, [Step::Elem(x)], false)
                        if plan
                            .prop
                            .is_some_and(|p| p.sel == PropSel::At(PropAt::List))
                            && plan.entries.len() > 1
                            && plan.entries[0]
                                .index
                                .constant_value()
                                .is_some_and(|k| self.item_shape_typed(rt, *x, k)) =>
                    {
                        format!(
                            "'${}' names nothing while what a reader enters has nothing there: it shows a blank then",
                            written()
                        )
                    }
                    // A matrix input has a first row and column always.
                    (None, [Step::Elem(x)], false)
                        if self.dast.macro_has_index(m)
                            && !self.copies_whole(m)
                            && self.shape_typed(rt, *x, 0)
                            && (self.elem(rt, *x).component_type.tag() != "matrixInput"
                                || plan
                                    .entries
                                    .iter()
                                    .any(|e| e.index.constant_value() != Some(1))) =>
                    {
                        format!(
                            "'${}' names nothing while what a reader enters has nothing there: it shows a blank then",
                            written()
                        )
                    }
                    _ => return,
                }
            }
        };
        ar.warn(self.extend_mark(m), "doenet-i0054", &message);
    }

    /// Whether reference `m` is written in a `bindValueTo`, which writes
    /// what it names rather than reading it for display.
    fn in_binding(&self, m: NodeId) -> bool {
        let d = self.dast;
        NodeId::below(d.len()).any(|n| {
            d.kind(n) == NodeKind::Element
                && d.attr_peek(n, "bindValueTo")
                    .is_some_and(|a| d.attr_children(a).contains(&m))
        })
    }

    /// Where a diagnostic at reference `m` is marked: an extend's
    /// reference at its element, which it makes.
    pub(in crate::compile) fn extend_mark(&self, m: NodeId) -> NodeId {
        let d = self.dast;
        NodeId::below(d.len())
            .find(|&n| {
                d.kind(n) == NodeKind::Element
                    && d.attr_peek(n, "extend")
                        .is_some_and(|a| d.attr_children(a).contains(&m))
            })
            .unwrap_or(m)
    }

    /// Whether choice input `x` of template `t` is written with
    /// `selectMultiple` on: a reader chooses as many as they like.
    fn selects_multiple(&self, t: TemplateId, x: ElemId) -> bool {
        let el = self.elem(t, x);
        let (d, node) = (self.dast, el.written());
        node != NodeId::NONE
            && el.component_type.tag().ends_with("hoiceInput")
            && d.attr_peek(node, "selectMultiple").is_some_and(|a| {
                !matches!(d.attr_children(a), &[k]
                    if d.kind(k) == NodeKind::Text && d.str(k).trim().eq_ignore_ascii_case("false"))
            })
    }

    /// Whether `<matchesPattern>` `x` of template `t` matches what a
    /// reader enters: its math, its pattern or its parameters read an
    /// input.
    fn matches_from_input(&self, t: TemplateId, x: ElemId) -> bool {
        let el = self.elem(t, x);
        let (d, node) = (self.dast, el.node);
        if node == NodeId::NONE || el.extend.is_some() || d.str(node) != "matchesPattern" {
            return false;
        }
        let scope = self.outlined(t).elems[x.index()].name_scope;
        let attr = |name| {
            d.attr_peek(node, name)
                .map_or(&[][..], |a| d.attr_children(a))
        };
        [d.children(node), attr("pattern"), attr("parameters")]
            .iter()
            .any(|nodes| self.reads_an_input(t, scope, nodes))
    }

    /// Whether reference `m`, in the scope of element `scope` of template
    /// `t`, is in the content of a `<case>` shown only while
    /// `<matchesPattern>` `x` of `rt` matches (`<case condition="$a">`): a
    /// reader never sees what it is otherwise (DIAGNOSTICS-2.9, #5180).
    fn shown_while_it_holds(
        &self,
        t: TemplateId,
        scope: ElemId,
        rt: TemplateId,
        x: ElemId,
        m: NodeId,
    ) -> bool {
        let d = self.dast;
        fn holds(d: &crate::dast::Dast, n: NodeId, m: NodeId, depth: u32) -> bool {
            n == m || depth < 64 && d.children(n).iter().any(|&k| holds(d, k, m, depth + 1))
        }
        NodeId::below(d.len()).any(|n| {
            d.kind(n) == NodeKind::Element
                && d.str(n) == "case"
                && d.attr(n, "condition")
                    .and_then(|a| self.single_macro(a))
                    .is_some_and(|c| {
                        matches!(d.macro_path(c), &[name]
                            if matches!(self.lookup_in_doc(t, scope, name, 0, c), Ok(Some((hops, e)))
                                if self.template_up(t, hops) == rt && e == x))
                    })
                && holds(d, n, m, 0)
        })
    }

    /// How many entries list `x` of template `t` has whatever a reader
    /// enters, and the reference by which an entry among them that is a
    /// sequence or a repeat reads its count from an input. None where no
    /// entry does, or where another's count isn't known from what is
    /// written (a reference among them, a count written as a value).
    ///
    /// A collect counts what the group its `from` names holds, and through
    /// the groups in it (#3798): an entry of another type than it collects
    /// counts too, so it errs toward fewer infos.
    fn list_counted_by_input(&self, t: TemplateId, x: ElemId) -> Option<(usize, String)> {
        let is_list = |ty: ComponentType| {
            ty.plays(Role::ItemList) || ty.live_len().is_some() || ty.list_item_type().is_some()
        };
        let (t, x, through_groups) = if is_list(self.elem(t, x).component_type) {
            (t, x, false)
        } else {
            let (gt, g) = self.collect_from_group(t, x)?;
            (gt, g, true)
        };
        let is_list = |ty: ComponentType| is_list(ty) || (through_groups && ty.plays(Role::Group));
        let mut fixed = 0;
        let mut length = None;
        let mut todo = vec![x];
        while let Some(x) = todo.pop() {
            let node = self.elem(t, x).node;
            if self.outlined(t).elems[x.index()].children.is_empty() && node != NodeId::NONE {
                // A typed list keeps what is written as its own (`5 $mi 7`).
                for &n in self.dast.children(node) {
                    match self.dast.kind(n) {
                        NodeKind::Text => fixed += self.words(self.dast.str(n)),
                        NodeKind::Macro => fixed += self.one_value_named(t, x, n)?,
                        _ => return None,
                    }
                }
                continue;
            }
            for c in &self.outlined(t).elems[x.index()].children {
                match c {
                    Child::Text(s) => fixed += self.words(self.dast.strings.get(*s)),
                    Child::Elem(k) => {
                        let ty = self.elem(t, *k).component_type;
                        if is_list(ty) {
                            todo.push(*k);
                        } else if matches!(
                            ty.structure_kind(),
                            Some(crate::components::StructureKind::Transparent { choice: Some(_) })
                        ) {
                            // As many as the case shown has, which a reader
                            // may decide, where its cases hold different counts.
                            match self.branch_counts(t, *k)? {
                                (n, true) => fixed += n,
                                (_, false) => length = Some(self.condition_from_input(t, *k)?),
                            }
                        } else if ty.structure_kind().is_some() || ty.def().structural.is_some() {
                            let count = self.count_attrs(ty)?;
                            length = Some(self.length_from_input(t, *k, count)?);
                        } else {
                            fixed += 1;
                        }
                    }
                    // One value a reference names whole (`$mi` of an
                    // input): one entry.
                    Child::Macro(id) => {
                        let m = self.outlined(t).ref_children[id.index()].node;
                        fixed += self.one_value_named(t, x, m)?;
                    }
                }
            }
        }
        Some((fixed, length?))
    }

    /// The input that sets how many entries element `x` of template `t`
    /// holds: a `<split>` of what one reads (`<split>$ti</split>`), or a
    /// list a list input writes, by its content or its `bindValueTo`
    /// (`<mathInput list bindValueTo="$l"/>`). A reader may leave it
    /// with none (DIAGNOSTICS-2.9, #5180).
    fn entries_set_by_input(&self, t: TemplateId, x: ElemId) -> Option<String> {
        let d = self.dast;
        let el = self.elem(t, x);
        if el.node == NodeId::NONE || el.extend.is_some() || d.kind(el.node) != NodeKind::Element {
            return None;
        }
        let tag = d.str(el.node);
        if tag == "split" {
            return self.input_read_by(t, el.name_scope, d.children(el.node));
        }
        // A list of points or vectors keeps an entry for each, whatever a
        // list input sets (interaction.md): one of maths, numbers or texts
        // takes the count typed.
        let typed = d
            .attr_peek(el.node, "type")
            .and_then(|a| self.attr_text(a))
            .map(|ty| ty.trim().to_ascii_lowercase());
        if tag != "list"
            || typed.is_some_and(|ty| !matches!(ty.as_str(), "math" | "number" | "text"))
        {
            return None;
        }
        let name = d.strings.get(el.name);
        for n in NodeId::below(d.len()) {
            if d.kind(n) != NodeKind::Element
                || !matches!(d.str(n), "mathInput" | "textInput")
                || d.attr_peek(n, "list").is_none()
            {
                continue;
            }
            let by = d.attr_peek(n, "bindValueTo").map(|a| d.attr_children(a));
            let writes = |nodes: &[NodeId]| {
                matches!(nodes, [m] if d.kind(*m) == NodeKind::Macro
                    && !d.macro_has_index(*m)
                    && matches!(d.macro_path(*m), [w] if d.strings.get(*w) == name))
            };
            if by.is_some_and(writes) || writes(d.children(n)) {
                let input = d.attr_peek(n, "name").and_then(|a| self.attr_text(a))?;
                return Some(input);
            }
        }
        None
    }

    /// The name of the first input `nodes` read whole (`$ti`), in scope
    /// `scope` of template `t`.
    fn input_read_by(&self, t: TemplateId, scope: ElemId, nodes: &[NodeId]) -> Option<String> {
        let d = self.dast;
        nodes.iter().find_map(|&m| {
            if d.kind(m) != NodeKind::Macro || d.macro_has_index(m) {
                return None;
            }
            let (hops, e) = self
                .lookup_in_doc(t, scope, d.macro_path(m)[0], 0, m)
                .ok()??;
            self.reads_input(self.template_up(t, hops), e, 0)
                .then(|| d.strings.get(d.macro_path(m)[0]).to_string())
        })
    }

    /// The input whose value sets how many results element `x` of template
    /// `t` gives: a count attribute it reads from one (`length="$n"`), or,
    /// for a list operator whose content is one reference, that of what
    /// the reference names, `depth` read through.
    fn results_counted_by_input(&self, t: TemplateId, x: ElemId, depth: u32) -> Option<String> {
        let el = self.elem(t, x);
        if let Some(count) = self.count_attrs(el.component_type)
            && let Some(length) = self.length_from_input(t, x, count)
        {
            return Some(length);
        }
        let d = self.dast;
        if depth >= 8
            || el.node == NodeId::NONE
            || el.extend.is_some()
            || d.kind(el.node) != NodeKind::Element
            || el.component_type.live_len().is_none()
        {
            return None;
        }
        let mut content = d
            .children(el.node)
            .iter()
            .copied()
            .filter(|&k| !(d.kind(k) == NodeKind::Text && d.str(k).trim().is_empty()));
        let (Some(k), None) = (content.next(), content.next()) else {
            return None;
        };
        if d.kind(k) != NodeKind::Macro || d.macro_path(k).len() != 1 || d.macro_has_index(k) {
            return None;
        }
        let (hops, e) = self
            .lookup_in_doc(t, el.name_scope, d.macro_path(k)[0], 0, k)
            .ok()??;
        self.results_counted_by_input(self.template_up(t, hops), e, depth + 1)
    }

    /// How many entries text written in a list makes.
    fn words(&self, text: &str) -> usize {
        text.split(|ch: char| ch.is_whitespace() || ch == ',')
            .filter(|w| !w.is_empty())
            .count()
    }

    /// One, where reference `m` in element `x` of template `t` names, whole,
    /// one value: an input, a number or a math. None for any other.
    fn one_value_named(&self, t: TemplateId, x: ElemId, m: NodeId) -> Option<usize> {
        let d = self.dast;
        if d.macro_has_index(m) {
            return None;
        }
        let &[name] = d.macro_path(m) else {
            return None;
        };
        let scope = self.elem(t, x).name_scope;
        let (hops, e) = self.lookup_in_doc(t, scope, name, 0, m).ok().flatten()?;
        let ty = self.elem(self.template_up(t, hops), e).component_type;
        (ty.is_input()
            || matches!(
                crate::components::PropType::Is(ty).value_kind(),
                Some(ValueKind::Number | ValueKind::Math)
            ))
        .then_some(1)
    }

    /// How many entries the first branch of conditional content `x` of
    /// template `t` writes, and whether every other does as many, an `else`
    /// not written holding none. None where a branch's count isn't known
    /// from what is written.
    fn branch_counts(&self, t: TemplateId, x: ElemId) -> Option<(usize, bool)> {
        let d = self.dast;
        let node = self.elem(t, x).node;
        if node == NodeId::NONE {
            return None;
        }
        let mut counts = Vec::new();
        let mut has_else = false;
        for &b in d.children(node) {
            match d.kind(b) {
                NodeKind::Element => {
                    // An `else`, which the parse makes a case with no
                    // condition.
                    has_else |= d.str(b) == "else" || d.attr_peek(b, "condition").is_none();
                    let mut n = 0;
                    for &c in d.children(b) {
                        n += match d.kind(c) {
                            NodeKind::Text => self.words(d.str(c)),
                            NodeKind::Macro => self.one_value_named(t, x, c)?,
                            NodeKind::Element => 1,
                            _ => return None,
                        };
                    }
                    counts.push(n);
                }
                NodeKind::Text if d.str(b).trim().is_empty() => {}
                _ => return None,
            }
        }
        if !has_else {
            counts.push(0);
        }
        let first = *counts.first()?;
        Some((first, counts.iter().all(|&n| n == first)))
    }

    /// The input, as written, that a case's `condition` of conditional
    /// content `x` of template `t` reads (`condition="$n > 2"`).
    fn condition_from_input(&self, t: TemplateId, x: ElemId) -> Option<String> {
        let d = self.dast;
        let el = self.elem(t, x);
        if el.node == NodeId::NONE {
            return None;
        }
        let cases = std::iter::once(el.node).chain(
            d.children(el.node)
                .iter()
                .copied()
                .filter(|&n| d.kind(n) == NodeKind::Element),
        );
        cases
            .filter_map(|n| d.attr_peek(n, "condition"))
            .flat_map(|a| d.attr_children(a).iter().copied())
            .filter(|&k| d.kind(k) == NodeKind::Macro)
            .find_map(|k| {
                let names = d.macro_path(k);
                let (hops, e) = self
                    .lookup_in_doc(t, el.name_scope, names[0], 0, k)
                    .ok()
                    .flatten()?;
                self.elem(self.template_up(t, hops), e)
                    .component_type
                    .is_input()
                    .then(|| d.macro_written(k).to_string())
            })
    }

    /// The input repeat `x` of template `t` reads its count from, or the
    /// repeat it is a copy of does (`<repeat copy="$sec1.r"/>`, a repeat in
    /// a copy of a section).
    fn repeat_length_from_input(
        &self,
        ar: &Arenas,
        mut t: TemplateId,
        mut x: ElemId,
    ) -> Option<String> {
        for _ in 0..16 {
            if let Some(length) = self.length_from_input(t, x, REPEAT_COUNT_ATTRS) {
                return Some(length);
            }
            let source = self.copy_source(ar, t, x)?;
            if source == (t, x) {
                return None;
            }
            (t, x) = source;
        }
        None
    }

    /// The text `nodes`, written in the scope of element `scope` of template
    /// `t`, hold for good: text, and references each to an element that is
    /// no input and writes literal text alone, no attribute but its name
    /// (`width="$neg px"` of `<number name="neg">-20</number>`). None where
    /// any piece is not fixed so.
    pub(in crate::compile) fn fixed_text(
        &self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> Option<String> {
        let d = self.dast;
        let mut out = String::new();
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Text => out.push_str(d.str(n)),
                NodeKind::Macro if !d.macro_has_index(n) => {
                    let &[name] = d.macro_path(n) else {
                        return None;
                    };
                    let (hops, e) = self.lookup_in_doc(t, scope, name, 0, n).ok().flatten()?;
                    let el = self.elem(self.template_up(t, hops), e);
                    if el.node == NodeId::NONE
                        || el.extend.is_some()
                        || el.component_type.is_input()
                        // A button's `<updateValue>` changes it.
                        || self.action_writes(self.template_up(t, hops), e)
                        // `fixed` keeps the text it writes.
                        || d.attrs(el.node).any(|a| !matches!(d.attr_name(a), "name" | "fixed"))
                    {
                        return None;
                    }
                    for &c in d.children(el.node) {
                        if d.kind(c) != NodeKind::Text {
                            return None;
                        }
                        out.push_str(d.str(c).trim());
                    }
                }
                _ => return None,
            }
        }
        Some(out)
    }

    /// What element `y` of template `t` is a copy of, by its `extend`, or
    /// `y` itself where it is no copy.
    fn copy_source(&self, ar: &Arenas, t: TemplateId, y: ElemId) -> Option<(TemplateId, ElemId)> {
        match self.elem(t, y).extend {
            Some(p) => self.static_target(ar, t, p),
            None => Some((t, y)),
        }
    }

    /// The group that collect `x` of template `t` is `from`, when it names
    /// it whole.
    fn collect_from_group(&self, t: TemplateId, x: ElemId) -> Option<(TemplateId, ElemId)> {
        let el = self.elem(t, x);
        if el.node == NodeId::NONE || el.extend.is_some() || self.dast.str(el.node) != "collect" {
            return None;
        }
        let (gt, g) = self.attr_named(t, x, "from")?;
        let group = self.elem(gt, g);
        (group.node != NodeId::NONE
            && group.extend.is_none()
            && self.dast.str(group.node) == "group")
            .then_some((gt, g))
    }

    /// The one element attribute `attr` of element `x` of template `t`
    /// names whole, by a name.
    /// The tag of the `<vector>` or `<matrix>` that matrix input `x` of
    /// template `t` is bound to, by `bindValueTo` or as the one reference
    /// it holds: its size is theirs, which can't change
    /// (matrixInput.bound-fixed-size, #5249). None for any other.
    pub(in crate::compile) fn matrix_input_fixed_bound(
        &self,
        t: TemplateId,
        x: ElemId,
    ) -> Option<&'static str> {
        let d = self.dast;
        let el = self.elem(t, x);
        if el.node == NodeId::NONE
            || d.kind(el.node) != NodeKind::Element
            || !d.str(el.node).eq_ignore_ascii_case("matrixInput")
        {
            return None;
        }
        let (bt, b) = match self.attr_named(t, x, "bindValueTo") {
            Some(at) => at,
            None => {
                let mut kids = d
                    .children(el.node)
                    .iter()
                    .filter(|&&k| !(d.kind(k) == NodeKind::Text && d.str(k).trim().is_empty()));
                let (Some(&k), None) = (kids.next(), kids.next()) else {
                    return None;
                };
                if d.kind(k) != NodeKind::Macro || d.macro_has_index(k) {
                    return None;
                }
                let &[name] = d.macro_path(k) else {
                    return None;
                };
                let (hops, e) = self
                    .lookup_in_doc(t, el.name_scope, name, 0, k)
                    .ok()
                    .flatten()?;
                (self.template_up(t, hops), e)
            }
        };
        // A copy written as a `<vector>` or a `<matrix>` is one too.
        let bound = self.elem(bt, b);
        if bound.node == NodeId::NONE {
            return None;
        }
        ["vector", "matrix"]
            .into_iter()
            .find(|tag| d.str(bound.node).eq_ignore_ascii_case(tag))
    }

    fn attr_named(&self, t: TemplateId, x: ElemId, attr: &str) -> Option<(TemplateId, ElemId)> {
        let d = self.dast;
        let el = self.elem(t, x);
        if el.node == NodeId::NONE || d.kind(el.node) != NodeKind::Element {
            return None;
        }
        let &[k] = d.attr_children(d.attr_peek(el.node, attr)?) else {
            return None;
        };
        if d.kind(k) != NodeKind::Macro || d.macro_has_index(k) {
            return None;
        }
        let &[name] = d.macro_path(k) else {
            return None;
        };
        let (hops, e) = self
            .lookup_in_doc(t, el.name_scope, name, 0, k)
            .ok()
            .flatten()?;
        Some((self.template_up(t, hops), e))
    }

    /// The one list that repeat `x` of template `t` is `for`, when it names
    /// it whole.
    fn for_named(&self, t: TemplateId, x: ElemId) -> Option<(TemplateId, ElemId)> {
        self.attr_named(t, x, "for")
    }

    /// Whether template `t` is inside a repeat `for` the same list as
    /// repeat `x` of template `rt`.
    fn within_same_for(&self, mut t: TemplateId, rt: TemplateId, x: ElemId) -> bool {
        let Some(list) = self.for_named(rt, x) else {
            return false;
        };
        while let Some((up, repeat)) = self.outlined(t).parent {
            if self.for_named(up, repeat) == Some(list) {
                return true;
            }
            t = up;
        }
        false
    }

    /// The input, as written, that the count of the list or the repeat
    /// reference `p` names whole is read from, as
    /// [`length_from_input`](Self::length_from_input) finds it.
    pub(in crate::compile) fn count_from_input(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<String> {
        let (rt, x) = self.static_target(ar, t, p)?;
        let ty = self.elem(rt, x).component_type;
        self.length_from_input(rt, x, self.count_attrs(ty)?)
    }

    /// The attributes that say how many items an element of type `ty` has:
    /// a repeat's, or what a type whose count is structural declares (a
    /// sequence's).
    pub(in crate::compile) fn count_attrs(
        &self,
        ty: ComponentType,
    ) -> Option<&'static [&'static str]> {
        match ty.structure_kind() {
            Some(crate::components::StructureKind::Repeat { .. }) => Some(REPEAT_COUNT_ATTRS),
            _ => Some(ty.def().structural?.when),
        }
    }

    /// The reference, as written, by which element `x` of template `t`
    /// reads its count from an input: one of its attributes `count`
    /// holding a reference to one (`length="$n"` of a `<mathInput
    /// name="n">`). None when none reads an input.
    /// Whether what is written at `nodes`, in the scope of element `scope`
    /// of template `t`, reads an input, by any chain of references: a
    /// reader changes it (DIAGNOSTICS-2.2). Follows a bounded number of
    /// references, and says no past them.
    pub(in crate::compile) fn reads_an_input(
        &self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> bool {
        self.reads_an_input_past(t, scope, nodes, InputWalk::Any)
    }

    /// [`Self::reads_an_input`], but a value a repeat or a sequence gives
    /// (`$n` of `valueName="n"`) is not followed: a reader may set how
    /// many there are, while each stays the value it is (a position read
    /// from one, DIAGNOSTICS-2.9).
    pub(in crate::compile) fn values_read_an_input(
        &self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> bool {
        self.reads_an_input_past(t, scope, nodes, InputWalk::Values)
    }

    /// [`Self::reads_an_input`], but a value an input is bound to
    /// (`$x` beside `<mathInput bindValueTo="$x"/>`) is the value it is
    /// written as, not the input (#5761).
    pub(in crate::compile) fn names_what_is_entered(
        &self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> bool {
        self.reads_an_input_past(t, scope, nodes, InputWalk::Entered)
    }

    /// Whether one of `nodes`, in the scope of element `scope` of template
    /// `t`, is a reference to a value an input is bound to, which a reader
    /// sets through the input (`vertices="($x,1) (0,0)"` beside
    /// `<mathInput bindValueTo="$x"/>`, DIAGNOSTICS-2.9), or a `<math>` or
    /// `<number>` whose content has one.
    pub(in crate::compile) fn names_a_value_an_input_sets(
        &self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> bool {
        let d = self.dast;
        nodes.iter().any(|&n| match d.kind(n) {
            NodeKind::Macro => matches!(d.macro_path(n), &[name]
                if matches!(self.lookup_in_doc(t, scope, name, 0, n), Ok(Some((hops, e)))
                    if self.bound_by_input(self.elem(self.template_up(t, hops), e)))),
            NodeKind::Element => {
                matches!(d.str(n), "math" | "number")
                    && d.copy_kind(n).is_none()
                    && (self.names_a_value_an_input_sets(t, scope, d.children(n))
                        // Or one an input is bound to itself.
                        || (self.outlined(t).elems.iter())
                            .any(|el| el.node == n && self.bound_by_input(el)))
            }
            _ => false,
        })
    }

    fn reads_an_input_past(
        &self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
        walk: InputWalk,
    ) -> bool {
        let d = self.dast;
        let values_only = walk == InputWalk::Values;
        let memo = &self.settled.input_reads;
        let mut seen: Vec<(TemplateId, ElemId)> = Vec::new();
        let mut cut_short = false;
        let mut todo: Vec<(TemplateId, ElemId, NodeId)> =
            nodes.iter().map(|&n| (t, scope, n)).collect();
        while let Some((t, scope, n)) = todo.pop() {
            match d.kind(n) {
                NodeKind::Element => {
                    if crate::components::ComponentType::from_tag(d.str(n))
                        .is_some_and(|ty| ty.is_input())
                    {
                        return true;
                    }
                    todo.extend(d.children(n).iter().map(|&c| (t, scope, c)));
                    for a in d.attrs(n) {
                        // A condition decides whether a value is there,
                        // not what it is: a case it hides says so itself.
                        if values_only && d.attr_name(a).eq_ignore_ascii_case("condition") {
                            continue;
                        }
                        // Where a sequence written there ends decides how
                        // many it gives, not what each is.
                        if values_only
                            && matches!(d.str(n), "sequence" | "repeatForSequence")
                            && ["to", "length"]
                                .iter()
                                .any(|c| d.attr_name(a).eq_ignore_ascii_case(c))
                        {
                            continue;
                        }
                        todo.extend(d.attr_children(a).iter().map(|&c| (t, scope, c)));
                    }
                }
                NodeKind::Macro => {
                    for part in d.macro_parts(n) {
                        for index in d.part_indices(part) {
                            todo.extend(index.iter().map(|&c| (t, scope, c)));
                        }
                    }
                    let Ok(Some((hops, e))) =
                        self.lookup_in_doc(t, scope, d.macro_path(n)[0], 0, n)
                    else {
                        continue;
                    };
                    let at = (self.template_up(t, hops), e);
                    let el = self.elem(at.0, e);
                    if el.component_type.is_input() {
                        // What a choice input offers, of which it has some
                        // whatever a reader chooses.
                        if self.names_choices_offered(el, d.macro_path(n)) {
                            continue;
                        }
                        // A slider whose literal settings give only
                        // numbers gives a value that stays one.
                        if values_only && self.gives_only_numbers(el) {
                            continue;
                        }
                        return true;
                    }
                    // A spreadsheet's cell, which a reader types in.
                    if self.typed_in_cell(el) {
                        return true;
                    }
                    // A list of values over a value (`<list>$i</list>`)
                    // holds that value's entries, not a count of its own
                    // (#5779); a list of points over one is read as before.
                    let of_values = crate::components::values::over_value::is_over_value_of_values(
                        el.component_type,
                    );
                    // One written for an attribute is what the attribute holds.
                    if values_only
                        && !of_values
                        && !d.is_written_for_attribute(el.node)
                        && self
                            .count_attrs(el.component_type)
                            .is_some_and(|c| !c.is_empty())
                    {
                        continue;
                    }
                    // A value an input's `bindValueTo` names whole is what a
                    // reader sets through the input (ATTRIBUTES, DIAGNOSTICS-2.9).
                    if walk == InputWalk::Any
                        && d.macro_path(n).len() == 1
                        && self.bound_by_input(el)
                    {
                        return true;
                    }
                    if el.node == NodeId::NONE || seen.contains(&at) {
                        continue;
                    }
                    match memo.borrow().get(&(at.0, at.1, walk)) {
                        Some(true) => return true,
                        Some(false) => continue,
                        None => {}
                    }
                    if seen.len() < 64 {
                        seen.push(at);
                        todo.push((at.0, el.name_scope, el.node));
                    } else {
                        cut_short = true;
                    }
                }
                _ => {}
            }
        }
        // Every element reached was walked to its end and reads no input:
        // a later walk that reaches one stops there.
        if !cut_short {
            let mut memo = memo.borrow_mut();
            for (t, e) in seen {
                memo.insert((t, e, walk), false);
            }
        }
        false
    }

    /// Whether `path` names what choice input `el` offers, not what a
    /// reader chooses in it (`$ci.choiceTexts`), where a choice is written
    /// in it, so it always offers one.
    fn names_choices_offered(&self, el: &Elem, path: &[StrId]) -> bool {
        let d = self.dast;
        el.component_type.tag() == "choiceInput"
            && matches!(path, [_, last]
                if matches!(d.strings.get(*last).trim(), "choiceTexts" | "choiceMaths" | "numChoices"))
            && el.node != NodeId::NONE
            && d.children(el.node)
                .iter()
                .any(|&c| d.kind(c) == NodeKind::Element && d.str(c) == "choice")
    }

    /// Whether element `el`, a value, is what some input's `bindValueTo`
    /// names whole (`<mathInput bindValueTo="$n"/>`): a reader sets it.
    /// So too one an element's attribute names whole where an input is
    /// bound to that attribute's prop (`<angle name="a" radians="$m"/>`
    /// and `<mathInput>$a.radians</mathInput>`): the input's change
    /// passes to it.
    pub(super) fn bound_by_input(&self, el: &Elem) -> bool {
        let d = self.dast;
        if el.node == NodeId::NONE
            || !matches!(
                d.str(el.node),
                "number" | "integer" | "math" | "text" | "boolean"
            )
        {
            return false;
        }
        let names = self.settled.bound_by_input.get_or_init(|| {
            let mut names = crate::fx::HashSet::default();
            let mut props = Vec::new();
            for n in NodeId::below(d.len()) {
                if d.kind(n) != NodeKind::Element
                    || !crate::components::ComponentType::from_tag(d.str(n))
                        .is_some_and(|ty| ty.is_input())
                {
                    continue;
                }
                // What it is bound to: `bindValueTo`, or a reference alone
                // as its content.
                let bound = match d.attr_peek(n, "bindValueTo") {
                    Some(a) => d.attr_children(a),
                    None => d.children(n),
                };
                let bound: Vec<NodeId> = bound
                    .iter()
                    .copied()
                    .filter(|&c| !(d.kind(c) == NodeKind::Text && d.str(c).trim().is_empty()))
                    .collect();
                let &[m] = &bound[..] else { continue };
                if d.kind(m) != NodeKind::Macro || d.macro_has_index(m) {
                    continue;
                }
                match d.macro_path(m) {
                    [name] => {
                        names.insert(*name);
                        // Bound to an angle, it changes the measure the
                        // angle is made from.
                        props.extend(["radians", "degrees"].map(|prop| (*name, prop)));
                    }
                    [name, prop] => props.push((*name, d.strings.get(*prop).trim())),
                    _ => {}
                }
            }
            // An element's attribute an input changes through its prop,
            // which names a value whole: that value.
            for (name, prop) in props {
                let name = d.strings.get(name).trim();
                let mut found = NodeId::below(d.len()).filter(|&x| {
                    d.kind(x) == NodeKind::Element
                        && d.attr_peek(x, "name").is_some_and(|a| {
                            matches!(d.attr_children(a), &[k]
                                if d.kind(k) == NodeKind::Text && d.str(k).trim() == name)
                        })
                });
                let (Some(x), None) = (found.next(), found.next()) else {
                    continue;
                };
                let Some(a) = d
                    .attrs(x)
                    .find(|&a| d.attr_name(a).eq_ignore_ascii_case(prop))
                else {
                    continue;
                };
                if let [m] = d.attr_children(a)
                    && d.kind(*m) == NodeKind::Macro
                    && !d.macro_has_index(*m)
                    && let [target] = d.macro_path(*m)
                {
                    names.insert(*target);
                }
            }
            names
        });
        names.contains(&el.name)
    }

    /// Whether `el` is a cell written in a `<spreadsheet>` that a reader can
    /// type in: neither it nor what holds it is written fixed or disabled.
    fn typed_in_cell(&self, el: &Elem) -> bool {
        let d = self.dast;
        if el.node == NodeId::NONE
            || d.kind(el.node) != NodeKind::Element
            || d.str(el.node) != "cell"
        {
            return false;
        }
        let held = |n: NodeId| {
            d.attrs(n)
                .any(|a| ["fixed", "disabled"].contains(&d.attr_name(a)))
        };
        let holds = |n: NodeId| {
            NodeId::below(d.len())
                .find(|&x| d.kind(x) == NodeKind::Element && d.children(x).contains(&n))
        };
        let mut at = el.node;
        while !held(at) {
            if d.str(at) == "spreadsheet" {
                return true;
            }
            match holds(at) {
                Some(x) => at = x,
                None => return false,
            }
        }
        false
    }

    /// Whether input element `el` gives only finite numbers, as its
    /// literal settings show (a `<slider>` of numbers, DIAGNOSTICS-2.9).
    fn gives_only_numbers(&self, el: &Elem) -> bool {
        let d = self.dast;
        if el.node == NodeId::NONE || d.kind(el.node) != NodeKind::Element {
            return false;
        }
        let written = |name: &str| {
            d.attr_peek(el.node, name)
                .map(|a| self.attr_text(a).unwrap_or_else(|| "$".into()))
        };
        crate::components::inputs::slider::values_taken(el.component_type, written)
            .is_some_and(|values| values.iter().all(|v| v.is_finite()))
    }

    pub(in crate::compile) fn length_from_input(
        &self,
        t: TemplateId,
        x: ElemId,
        count: &[&str],
    ) -> Option<String> {
        self.length_from_input_within(t, x, count, 0)
    }

    /// Whether element `x` of template `t` is a `<tally>` that declares no
    /// categories and tallies a list whose count is read from an input.
    fn tally_counted_by_input(&self, t: TemplateId, x: ElemId) -> bool {
        let el = self.elem(t, x);
        let d = self.dast;
        if el.component_type.tag() != "tally"
            || el.node == NodeId::NONE
            || d.kind(el.node) != NodeKind::Element
            || d.attr_peek(el.node, "categories").is_some()
        {
            return false;
        }
        d.children(el.node).iter().copied().any(|k| {
            d.kind(k) == NodeKind::Macro
                && !d.macro_has_index(k)
                && d.macro_path(k).len() == 1
                && self
                    .lookup_in_doc(t, el.name_scope, d.macro_path(k)[0], 0, k)
                    .ok()
                    .flatten()
                    .is_some_and(|(hops, e)| {
                        let lt = self.template_up(t, hops);
                        self.list_counted_by_input(lt, e).is_some()
                            || self
                                .count_attrs(self.elem(lt, e).component_type)
                                .and_then(|count| self.length_from_input(lt, e, count))
                                .is_some()
                    })
        })
    }

    /// Whether entry `k` of the response `plan` (in template `t`) reads is
    /// there whatever a reader enters: the answer's one response is a
    /// `<list isResponse>` of references, each to an input of one value
    /// (DIAGNOSTICS-2.9). It is a blank before a submission, as the
    /// response is (ANSWERS-1.2).
    fn always_entered(&self, t: TemplateId, plan: &RefPlan, k: i64) -> bool {
        let d = self.dast;
        let answer = plan.steps.iter().find_map(|s| match s {
            Step::Elem(x) if self.elem(t, *x).component_type.tag() == "answer" => {
                Some(self.elem(t, *x))
            }
            _ => None,
        });
        let Some(answer) = answer.filter(|a| a.node != NodeId::NONE) else {
            return false;
        };
        let (mut todo, mut lists) = (vec![answer.node], Vec::new());
        while let Some(n) = todo.pop() {
            for &c in d.children(n) {
                if d.kind(c) != NodeKind::Element {
                    continue;
                }
                match d.attr_peek(c, "isResponse") {
                    Some(_) => lists.push(c),
                    None => todo.push(c),
                }
            }
        }
        let &[list] = lists.as_slice() else {
            return false;
        };
        let one_value = |c: NodeId| {
            let &[name] = d.macro_path(c) else {
                return false;
            };
            !d.macro_has_index(c)
                && (self
                    .lookup_in_doc(t, answer.name_scope, name, 0, c)
                    .ok()
                    .flatten())
                .is_some_and(|(hops, e)| {
                    let up = self.template_up(t, hops);
                    matches!(
                        self.elem(up, e).component_type.tag(),
                        "mathInput" | "numberInput" | "textInput" | "booleanInput"
                    ) && !self.is_list_input(up, e)
                })
        };
        let mut entries = 0;
        for &c in d.children(list) {
            match d.kind(c) {
                NodeKind::Macro if one_value(c) => entries += 1,
                NodeKind::Text if d.str(c).trim().is_empty() => {}
                _ => return false,
            }
        }
        d.str(list) == "list" && (1..=entries).contains(&k)
    }

    /// The most entries a response or the feedbacks of element `x` of
    /// template `t` can come to, where they are bounded: an answer's or
    /// a choice input's choices, a choice's feedback codes and text. None:
    /// unbounded (a tuple typed). An index past it names nothing ever:
    /// no info.
    fn most_entered(&self, t: TemplateId, x: ElemId) -> Option<usize> {
        let el = self.elem(t, x);
        let d = self.dast;
        if el.node == NodeId::NONE || d.kind(el.node) != NodeKind::Element {
            return None;
        }
        match el.component_type.tag() {
            "choice" => {
                let codes = d
                    .attr_peek(el.node, "feedbackCodes")
                    .and_then(|a| self.attr_text(a))
                    .map_or(0, |v| v.split_whitespace().count());
                let text = d.attr_peek(el.node, "feedbackText").is_some() as usize;
                Some(codes + text)
            }
            "answer" | "choiceInput" => {
                let mut stack = vec![el.node];
                let mut choices = 0;
                while let Some(n) = stack.pop() {
                    for &k in d.children(n) {
                        if d.kind(k) == NodeKind::Element {
                            match d.str(k) {
                                "choice" => choices += 1,
                                // Another input's: unbounded.
                                "mathInput" | "textInput" | "matrixInput" | "booleanInput" => {
                                    return None;
                                }
                                _ => stack.push(k),
                            }
                        }
                    }
                }
                (choices > 0).then_some(choices)
            }
            _ => None,
        }
    }

    /// Whether reference `m` is written in an attribute of an action
    /// (`target`, `triggerWith`).
    /// Whether macro `m` is written in an element's `copy` attribute.
    pub(super) fn in_copy_attr(&self, m: NodeId) -> bool {
        let d = self.dast;
        NodeId::below(d.len()).any(|n| {
            d.kind(n) == NodeKind::Element
                && d.attr_peek(n, "copy")
                    .is_some_and(|a| d.attr_children(a).contains(&m))
        })
    }

    /// Whether reference `m` is in an attribute an action reads as it is done;
    /// what an action waits for (`triggerWhenObjectsClicked="$l[3]"`) isn't.
    fn in_action_attr(&self, m: NodeId) -> bool {
        let d = self.dast;
        NodeId::below(d.len()).any(|n| {
            d.kind(n) == NodeKind::Element
                && matches!(d.str(n), "updateValue" | "callAction" | "triggerSet")
                && d.attrs(n).any(|a| {
                    d.attr_children(a).contains(&m)
                        && !["triggerWhenObjectsClicked", "triggerWhenObjectsFocused"]
                            .iter()
                            .any(|w| d.attr_name(a).eq_ignore_ascii_case(w))
                })
        })
    }

    /// Whether an `<updateValue>` a reader clicks writes element `x` of
    /// template `t` (`target="$k"`): its value is the reader's to change,
    /// as an input's is (DIAGNOSTICS-2.9). Told by name, one written
    /// whole.
    pub(in crate::compile) fn action_writes(&self, t: TemplateId, x: ElemId) -> bool {
        let d = self.dast;
        let name = self.elem(t, x).name;
        if self.elem(t, x).node == NodeId::NONE {
            return false;
        }
        NodeId::below(d.len()).any(|n| {
            d.kind(n) == NodeKind::Element
                && d.str(n) == "updateValue"
                && d.attr_peek(n, "target").is_some_and(|a| {
                    d.attr_children(a).iter().any(|&k| {
                        d.kind(k) == NodeKind::Macro
                            && d.macro_path(k) == [name]
                            && !d.macro_has_index(k)
                    })
                })
        })
    }

    /// Whether a button decides how many points a reference among `nodes`,
    /// in the scope of element `scope` of template `t`, gives, by any chain
    /// of references in attributes: an `<updateValue>` that writes a value
    /// it counts by (`length="$n"`), or a `<callAction>` on what it gathers
    /// from, which writes no point of its own (DIAGNOSTICS-2.9, #5462).
    pub(in crate::compile) fn action_decides_points(
        &self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> bool {
        let d = self.dast;
        let mut todo: Vec<_> = nodes.iter().map(|&n| (t, scope, n)).collect();
        // Each reference once, by where it is written: a chain ends.
        let mut seen = 0;
        while let Some((t, scope, n)) = todo.pop() {
            seen += 1;
            if d.kind(n) != NodeKind::Macro || seen > 64 {
                continue;
            }
            let Ok(Some((hops, x))) = self.lookup_in_doc(t, scope, d.macro_path(n)[0], 0, n) else {
                continue;
            };
            let t = self.template_up(t, hops);
            let el = self.elem(t, x);
            if el.node == NodeId::NONE {
                continue;
            }
            let called = || {
                NodeId::below(d.len()).any(|k| {
                    d.kind(k) == NodeKind::Element
                        && d.str(k) == "callAction"
                        && d.attr_peek(k, "target").is_some_and(|a| {
                            matches!(*d.attr_children(a), [m] if d.kind(m) == NodeKind::Macro
                                && d.macro_path(m) == [el.name])
                        })
                })
            };
            let holds_a_point = || {
                let mut inside = d.children(el.node).to_vec();
                while let Some(k) = inside.pop() {
                    if d.kind(k) == NodeKind::Element {
                        if d.str(k) == "point" {
                            return true;
                        }
                        inside.extend(d.children(k));
                    }
                }
                false
            };
            if self.action_writes(t, x) || called() && !holds_a_point() {
                return true;
            }
            for a in d.attrs(el.node) {
                todo.extend((d.attr_children(a).iter()).map(|&k| (t, el.name_scope, k)));
            }
        }
        false
    }

    /// Whether element `x` of template `t` is an input of a list a reader
    /// enters (`<mathInput list>`).
    pub(in crate::compile) fn is_list_input(&self, t: TemplateId, x: ElemId) -> bool {
        let el = self.elem(t, x);
        el.component_type.is_input()
            && el.node != NodeId::NONE
            && self.dast.kind(el.node) == NodeKind::Element
            && self.dast.attr_peek(el.node, "list").is_some()
    }

    /// The first reference written in an index of macro `m` (in template
    /// `t`, scope `scope`), at any depth of the tags written there, that
    /// names what reads an input, as written without its `$`.
    fn index_input(&self, t: TemplateId, scope: ElemId, m: NodeId) -> Option<String> {
        let d = self.dast;
        let indices = |n: NodeId| {
            d.macro_parts(n)
                .flat_map(|part| d.part_indices(part).flatten().copied().collect::<Vec<_>>())
                .collect::<Vec<_>>()
        };
        let mut stack = indices(m);
        let mut seen = 0;
        while let Some(n) = stack.pop() {
            seen += 1;
            if seen > 256 {
                return None;
            }
            match d.kind(n) {
                NodeKind::Macro => {
                    let found = self
                        .lookup_in_doc(t, scope, d.macro_path(n)[0], 0, n)
                        .ok()
                        .flatten()
                        .is_some_and(|(hops, e)| self.reads_input(self.template_up(t, hops), e, 0));
                    if found {
                        return Some(d.macro_written(n));
                    }
                    stack.extend(indices(n));
                }
                NodeKind::Element => stack.extend(d.children(n).iter().copied()),
                _ => {}
            }
        }
        None
    }

    /// Whether reference `m` is what a `copy` attribute copies: a copy keeps
    /// the value it took once its source has none (SAVING-2.1).
    fn copies_whole(&self, m: NodeId) -> bool {
        let d = self.dast;
        NodeId::below(d.len()).any(|n| {
            d.kind(n) == NodeKind::Element
                && d.attr_peek(n, "copy")
                    .is_some_and(|a| d.attr_children(a).contains(&m))
        })
    }

    /// Whether node `m` is inside a `<when>`, where a blank is an operand.
    fn inside_when(&self, m: NodeId) -> bool {
        let d = self.dast;
        fn holds(d: &crate::dast::Dast, n: NodeId, m: NodeId, depth: u32) -> bool {
            n == m
                || depth < 64
                    && (d.children(n).iter().any(|&k| holds(d, k, m, depth + 1))
                        || (d.kind(n) == NodeKind::Element
                            && d.attrs(n).any(|a| {
                                d.attr_children(a)
                                    .iter()
                                    .any(|&k| holds(d, k, m, depth + 1))
                            })))
        }
        NodeId::below(d.len())
            .any(|n| d.kind(n) == NodeKind::Element && d.str(n) == "when" && holds(d, n, m, 0))
    }

    /// Whether element `x` of template `t` is an input, or a math or a
    /// number whose content reads one (`<number>$mi</number>`, an index
    /// written `round($s+3)`), `depth` read through.
    fn reads_input(&self, t: TemplateId, x: ElemId, depth: u32) -> bool {
        let el = self.elem(t, x);
        if el.component_type.is_input() {
            return true;
        }
        let d = self.dast;
        // An `<indexOf>` among what a reader can change may find nothing,
        // 0, which names nothing as an index (DIAGNOSTICS-2.9, #5180).
        if el.component_type.tag() == "indexOf" && el.node != NodeId::NONE {
            let target = d.attr_peek(el.node, "target").map(|a| d.attr_children(a));
            return self.reads_an_input(t, el.name_scope, d.children(el.node))
                || target.is_some_and(|nodes| self.reads_an_input(t, el.name_scope, nodes));
        }
        if depth >= 8
            || !matches!(el.component_type.tag(), "math" | "number" | "integer")
            || el.node == NodeId::NONE
            || d.kind(el.node) != NodeKind::Element
        {
            return false;
        }
        d.children(el.node).iter().copied().any(|k| {
            d.kind(k) == NodeKind::Macro
                && !d.macro_has_index(k)
                && self
                    .lookup_in_doc(t, el.name_scope, d.macro_path(k)[0], 0, k)
                    .ok()
                    .flatten()
                    .is_some_and(|(hops, e)| {
                        self.reads_input(self.template_up(t, hops), e, depth + 1)
                    })
        })
    }

    /// Whether the shape of element `x`'s value in template `t` is what a
    /// reader types: a math input's (not a list's) or a matrix input's,
    /// or a math whose content is one reference to one, `depth` maths
    /// read through.
    fn shape_typed(&self, t: TemplateId, x: ElemId, depth: u32) -> bool {
        let el = self.elem(t, x);
        match el.component_type.tag() {
            "mathInput" => !self.is_list_input(t, x),
            // Unless its size is fixed.
            "matrixInput" => {
                self.dast.kind(el.node) != NodeKind::Element
                    || self
                        .dast
                        .attr_peek(el.node, "showSizeControls")
                        .and_then(|a| self.attr_text(a))
                        .is_none_or(|v| !v.trim().eq_ignore_ascii_case("false"))
            }
            // A point or a vector whose coordinates are one reference to
            // what a reader types, written nowhere else (`coords="$mi"`).
            "point" | "vector" if depth < 8 => {
                let d = self.dast;
                if el.node == NodeId::NONE
                    || el.extend.is_some()
                    || d.kind(el.node) != NodeKind::Element
                    || ["x", "y", "z", "xs"]
                        .iter()
                        .any(|a| d.attr_peek(el.node, a).is_some())
                    || d.children(el.node)
                        .iter()
                        .any(|&k| !(d.kind(k) == NodeKind::Text && d.str(k).trim().is_empty()))
                {
                    return false;
                }
                let attr = match el.component_type.tag() {
                    "point" => "coords",
                    _ => "displacement",
                };
                let Some(a) = d.attr_peek(el.node, attr) else {
                    return false;
                };
                let [k] = d.attr_children(a) else {
                    return false;
                };
                d.kind(*k) == NodeKind::Macro
                    && d.macro_path(*k).len() == 1
                    && !d.macro_has_index(*k)
                    && self
                        .lookup_in_doc(t, el.name_scope, d.macro_path(*k)[0], 0, *k)
                        .ok()
                        .flatten()
                        .is_some_and(|(hops, e)| {
                            self.shape_typed(self.template_up(t, hops), e, depth + 1)
                        })
            }
            "math" if depth < 8 => {
                let d = self.dast;
                if el.node == NodeId::NONE || d.kind(el.node) != NodeKind::Element {
                    return false;
                }
                let mut content = d
                    .children(el.node)
                    .iter()
                    .copied()
                    .filter(|&k| !(d.kind(k) == NodeKind::Text && d.str(k).trim().is_empty()));
                let (Some(k), None) = (content.next(), content.next()) else {
                    return false;
                };
                if d.kind(k) != NodeKind::Macro
                    || d.macro_path(k).len() != 1
                    || d.macro_has_index(k)
                {
                    return false;
                }
                self.lookup_in_doc(t, el.name_scope, d.macro_path(k)[0], 0, k)
                    .ok()
                    .flatten()
                    .is_some_and(|(hops, e)| {
                        self.shape_typed(self.template_up(t, hops), e, depth + 1)
                    })
            }
            _ => false,
        }
    }

    /// The first reference written in attribute `a` of an element of
    /// template `t` in scope `scope` that names an input, as written
    /// (`horizontalAlign="$t"`), with the input's type and its node: what
    /// a reader enters reaches the attribute (DIAGNOSTICS-2.9).
    pub(in crate::compile) fn attr_input_elem_of(
        &self,
        t: TemplateId,
        scope: ElemId,
        a: AttrId,
    ) -> Option<(String, ComponentType, NodeId)> {
        let d = self.dast;
        d.attr_children(a)
            .iter()
            .copied()
            .filter(|&k| d.kind(k) == NodeKind::Macro)
            .find_map(|k| {
                let names = d.macro_path(k);
                let (hops, e) = self
                    .lookup_in_doc(t, scope, names[0], 0, k)
                    .ok()
                    .flatten()?;
                let el = self.elem(self.template_up(t, hops), e);
                let ty = el.component_type;
                ty.is_input()
                    .then(|| (format!("${}", d.macro_written(k)), ty, el.node))
            })
    }

    /// [`Self::length_from_input`], `depth` lists read through: a repeat
    /// `for` a sequence, or for another repeat, has as many as that has
    /// (#4642).
    fn length_from_input_within(
        &self,
        t: TemplateId,
        x: ElemId,
        count: &[&str],
        depth: u32,
    ) -> Option<String> {
        let d = self.dast;
        let el = self.elem(t, x);
        if el.node == NodeId::NONE || d.kind(el.node) != NodeKind::Element || depth > 32 {
            return None;
        }
        d.attrs(el.node)
            .filter(|&a| {
                count
                    .iter()
                    .any(|c| crate::dast::same_attr(c, d.attr_name(a)))
            })
            .flat_map(|a| d.attr_children(a).iter().map(move |&k| (a, k)))
            .filter(|&(_, k)| d.kind(k) == NodeKind::Macro)
            .find_map(|(a, k)| {
                let names = d.macro_path(k);
                let (hops, e) = self
                    .lookup_in_doc(t, el.name_scope, names[0], 0, k)
                    .ok()
                    .flatten()?;
                let ty = self.elem(self.template_up(t, hops), e).component_type;
                if ty.is_input()
                    || (d.attr_name(a) == "length"
                        && self.action_writes(self.template_up(t, hops), e))
                {
                    // A repeat for a text or a boolean a reader enters has
                    // one item, whatever it holds.
                    let one = d.attr_name(a) == "for"
                        && names.len() == 1
                        && matches!(
                            ty.default_prop()
                                .and_then(|n| ty.prop_type(n))
                                .and_then(|p| p.value_kind()),
                            Some(ValueKind::Text | ValueKind::Boolean)
                        );
                    return (!one).then(|| d.macro_written(k));
                }
                // The iterates of a function, as many as `numIterates`.
                if d.attr_name(a) == "for" && names.len() == 2 && ty.tag() == "functionIterates" {
                    let at = self.template_up(t, hops);
                    return self.length_from_input_within(at, e, &["numIterates"], depth + 1);
                }
                let (at, e) = (d.attr_name(a) == "for").then(|| self.for_named(t, x))??;
                let count = self.count_attrs(self.elem(at, e).component_type)?;
                self.length_from_input_within(at, e, count, depth + 1)
            })
    }

    /// The references of the `for` of the repeat `el`, planned from
    /// template `t` in `scope`, when its items are found as several
    /// references' are (REPEATS-2.1): several, or one that names a
    /// `<conditionalContent>` whole, whose items are those of the case
    /// shown, as they are beside other items (`for="$cc 5"`, #5047).
    pub(in crate::compile) fn several_refs_for(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        el: NodeId,
    ) -> Option<Vec<NodeId>> {
        let macros = crate::compile::stages::plan::refs_of_for(self.dast, el)?;
        if macros.len() > 1 {
            return Some(macros);
        }
        let n = ar.refs.len();
        let conditional = self
            .plan_ref_naming(ar, t, scope, macros[0])
            .ok()
            .filter(|p| ar.refs[p.index()].prop.is_none() && ar.refs[p.index()].entries.is_empty())
            .and_then(|p| self.static_target(ar, t, p))
            .is_some_and(|(rt, x)| {
                let row = self.elem(rt, x);
                let ty = row.component_type;
                ty.tag() == "conditionalContent"
                    // One object with no entries (`for="$ti"` of a text
                    // input, `for="$A"` of a point): one item, as among
                    // several references (REPEATS-2.1, #3825).
                    || (matches!(row.body, Body::Plain)
                        && ty.def().list.is_none()
                        && ty.handle_sel().is_none()
                        && ty.structure_kind().is_none()
                        && ty
                            .typing()
                            .is_some_and(|k| k.kind == crate::components::types::TypeKind::Object))
            });
        ar.truncate_refs(n);
        conditional.then_some(macros)
    }

    /// `plan_ref`, failing on a reference that names nothing. Once the
    /// names are final, the path is walked once and a later plan of the
    /// same reference from the same place is a copy of it
    /// ([`Arenas::freeze_walks`]).
    pub(in crate::compile) fn plan_ref_naming(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Result<RefId> {
        // One an earlier compile found an error on a tag names nothing, its
        // error reported already (#4594).
        if ar.naming_nothing.contains(&m) {
            return Ok(ar.push_ref(RefPlan::nothing(m)));
        }
        // What a copy's referent in another template writes: planned there,
        // and read through the paths.
        if let Some(at) = ar.written_at.remove(&m) {
            let planned = self.plan_ref_naming(ar, at.t, at.scope, m);
            ar.written_at.insert(m, at.clone());
            let mut p = planned?;
            for &path in at.paths.iter().rev() {
                p = self.rebase_ref_through(ar, path, p);
            }
            return Ok(p);
        }
        let key = (t, scope, m);
        let hit = ar
            .walks
            .as_ref()
            .and_then(|w| w.get(&key))
            .map(|walked| match walked {
                Ok(p) => Ok(*p),
                Err(e) => Err((**e).clone()),
            });
        if let Some(walked) = hit {
            let _s = crate::trace::tally("plan ref, walked");
            return match walked {
                Ok(p) => {
                    let plan = ar.walked_plan(p);
                    Ok(ar.push_ref(plan))
                }
                Err(e) => {
                    if !ar.walking.is_empty() {
                        // A cycle kept is this one's own: it is on the loop,
                        // and what walks here is not.
                        ar.failed_within = Some((e.to_string(), ar.walking.len()));
                    }
                    Err(e)
                }
            };
        }
        // A reference whose walk reaches itself again names itself through
        // a list's item (#4579): a cycle, not an endless walk.
        if let Some(first) = ar.walking.iter().position(|k| *k == key) {
            let e = Error::Cycle(format!(
                "${}",
                self.dast
                    .macro_path(m)
                    .iter()
                    .map(|&p| self.dast.strings.get(p))
                    .collect::<Vec<_>>()
                    .join(".")
            ));
            ar.failed_within = Some((e.to_string(), first));
            return Err(e);
        }
        ar.walking.push(key);
        ar.failed_within = None;
        let r = self.walk_ref(ar, t, scope, m);
        ar.walking.pop();
        let depth = ar.walking.len();
        // One that fails by the reference it passes through, or that leads
        // into a loop it is not on, names nothing: that reference is where
        // the error is (DIAGNOSTICS-2.4, NAMES-1.7).
        let r = match r {
            Err(e) => match ar.failed_within.take() {
                Some((said, first)) if said == e.to_string() => match &e {
                    Error::Cycle(_) if depth < first => Ok(self.nothing(ar, m)),
                    Error::Cycle(_) => {
                        ar.failed_within = Some((said, first));
                        Err(e)
                    }
                    Error::UnknownName(_) => Ok(self.nothing(ar, m)),
                    _ => Err(e),
                },
                _ => {
                    if depth > 0 {
                        ar.failed_within = Some((e.to_string(), 0));
                    }
                    Err(e)
                }
            },
            r => r,
        };
        if depth == 0
            && let Err(e) = &r
            && !matches!(e, Error::Cycle(_) | Error::CycleAt { .. })
        {
            self.index_reads_its_reader(ar, t, scope, m);
        }
        if ar.walks.is_some() {
            let walked = match &r {
                Ok(p) => {
                    ar.mark_walked(*p);
                    Ok(*p)
                }
                Err(e) => Err(Box::new(e.clone())),
            };
            if let Some(w) = &mut ar.walks {
                w.insert(key, walked);
            }
        }
        r
    }

    /// The walk [`plan_ref_naming`](Self::plan_ref_naming) caches: a
    /// reference's path, element by element, then its prop and entries.
    /// Whether reference `m`, written in template `t` under `scope`, is a
    /// name after an item that is a record (`$d.P`, CHOICES-1.5).
    fn through_record(&self, t: TemplateId, scope: ElemId, m: NodeId) -> bool {
        let d = self.dast;
        let names = d.macro_path(m);
        if names.len() < 2 || self.settled.records.is_empty() {
            return false;
        }
        let doc = if d.has_source_docs() {
            d.source_doc(m)
        } else {
            0
        };
        matches!(
            self.lookup_in_doc(t, scope, names[0], doc, m),
            Ok(Some((hops, e0)))
                if e0 == ElemId::new(0)
                    && self.settled.records.contains_key(&self.template_up(t, hops))
        )
    }

    /// The `<select>` reference `m`, one name with no index (`$s`), names
    /// whole, with its template: of several picks too.
    pub(in crate::compile) fn select_named(
        &self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<(TemplateId, ElemId)> {
        let d = self.dast;
        let &[name] = d.macro_path(m) else {
            return None;
        };
        if d.macro_has_index(m) {
            return None;
        }
        let doc = if d.has_source_docs() {
            d.source_doc(m)
        } else {
            0
        };
        let (hops, e) = self.lookup_in_doc(t, scope, name, doc, m).ok()??;
        let rt = self.template_up(t, hops);
        (self.outlined(rt).elems[e.index()].component_type.tag() == "select").then_some((rt, e))
    }

    /// The element that the first `parts` parts of reference `m` name, or
    /// what they name in the first branch of a choice that holds it, with
    /// its template. What reading them alone reports is dropped: it is the
    /// reference's, already said or not.
    fn head_target(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
        parts: usize,
    ) -> Option<(TemplateId, ElemId)> {
        let (said, unnamed) = (ar.warnings.len(), ar.naming_nothing.clone());
        // Its plan is dropped after: no branch reads it whole.
        let planned = ar.refs.len();
        let head = (self.walk_ref_upto(ar, t, scope, m, Some(parts)).ok())
            .filter(|head| ar.refs[head.index()].prop.is_none());
        let target = head.and_then(|head| {
            let in_branch = || {
                let plan = &ar.refs[head.index()];
                let Some(Step::Iface(cid, path)) = plan.steps.last() else {
                    return None;
                };
                let &[id] = &path[..] else { return None };
                (self.choice(*cid).branches.iter())
                    .find_map(|&b| Some((b, self.names().entry(b, ROOT_SCOPE, id)?)))
            };
            self.static_target(ar, t, head).or_else(in_branch)
        });
        ar.truncate_refs(planned);
        ar.warnings.truncate(said);
        ar.naming_nothing = unnamed;
        target
    }

    /// `$so.P` or `$so.P.x`, where `P` is an item of the sort, shuffle, list
    /// or collect `so`, made there by a repeat or a select: the error that
    /// suggests the index alone (LISTS-2.3, #5139). None for any other
    /// reference.
    fn item_named_after(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<Error> {
        let names = self.dast.macro_path(m);
        (1..names.len()).find_map(|parts| {
            let (rt, x) = self.head_target(ar, t, scope, m, parts)?;
            let el = &self.outlined(rt).elems[x.index()];
            let ty = el.component_type;
            let named = match el.body {
                Body::Plain => {
                    self.is_collection(rt, x)
                        && !ty.is_input()
                        && !ty.plays(Role::Group)
                        && self.item_made_named(rt, &self.written_children(rt, x), names[parts], 0)
                }
                Body::Collect { .. } => self.gathers_named(ar, rt, x, names[parts]),
                _ => false,
            };
            named.then(|| self.collection_lacks(m, parts, rt, x, ""))
        })
    }

    /// Whether element `x` of template `t` is a collection: it lists items,
    /// or is a `<list>`, `<sort>` or `<shuffle>` of any type.
    fn is_collection(&self, t: TemplateId, x: ElemId) -> bool {
        let ty = self.outlined(t).elems[x.index()].component_type;
        ty.lists_items()
            || ty.plays(Role::ItemList)
            || matches!(&*self.written_tag(t, x), "sort" | "shuffle" | "list")
    }

    /// The children of element `e` of template `t`, or, of one that keeps
    /// none in its outline (a sort), the elements written in it.
    fn written_children(&self, t: TemplateId, e: ElemId) -> Vec<Child> {
        let out = self.outlined(t);
        let el = &out.elems[e.index()];
        if !el.children.is_empty() || el.node == NodeId::NONE {
            return el.children.to_vec();
        }
        let kids = self.dast.children(el.node);
        (out.elems.iter().enumerate())
            .filter(|(_, c)| c.node != NodeId::NONE && kids.contains(&c.node))
            .map(|(i, _)| Child::Elem(ElemId::from_index(i)))
            .collect()
    }

    /// Whether collect `x` of template `t` gathers a component named `name`.
    fn gathers_named(&self, ar: &mut Arenas, t: TemplateId, x: ElemId, name: StrId) -> bool {
        let text = |n: StrId| self.dast.strings.get(n).trim();
        self.gathered_members(ar, t, x).is_some_and(|found| {
            found.iter().any(|&(ft, f)| {
                let n = self.elem(ft, f).name;
                n != StrId::NONE && text(n) == text(name)
            })
        })
    }

    /// Whether `name` is that of a component a repeat, a select or a
    /// conditional among `children` of template `t` makes, through a repeat
    /// or a choice in it and groups.
    fn item_made_named(
        &self,
        t: TemplateId,
        children: &[Child],
        name: StrId,
        depth: usize,
    ) -> bool {
        let written = self.dast.strings.get(name).trim();
        let within = |b: TemplateId| {
            let out = self.outlined(b);
            let named = |c: &Child| match c {
                Child::Elem(x) => {
                    let n = out.elems[x.index()].name;
                    n != StrId::NONE && self.dast.strings.get(n).trim() == written
                }
                _ => false,
            };
            out.children.iter().any(named)
                || self.item_made_named(b, &out.children, name, depth + 1)
        };
        depth < 16
            && children.iter().any(|c| {
                let Child::Elem(x) = c else { return false };
                let el = &self.outlined(t).elems[x.index()];
                match el.body {
                    Body::Repeat { template } => within(template),
                    Body::Choice(cid) => self.choice(cid).branches.iter().any(|&b| within(b)),
                    _ => {
                        el.component_type.plays(Role::Group)
                            && self.item_made_named(t, &el.children, name, depth + 1)
                    }
                }
            })
    }

    /// `$l.x`, a prop the items of collection `l` have and it lacks: the
    /// error that suggests an index, in the items' spelling (LISTS-2.3,
    /// #5139); also where a conditional shows `l`, named in it (`$dd.l.x`)
    /// or the one thing it holds (`$dd.x`). None for any other reference.
    fn items_prop_after(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<Error> {
        let d = self.dast;
        let (&prop, head) = d.macro_path(m).split_last()?;
        if head.is_empty() || d.macro_has_index(m) {
            return None;
        }
        let parts = head.len();
        let (mut rt, mut x) = self.head_target(ar, t, scope, m, parts)?;
        if let Body::Choice(cid) = self.outlined(rt).elems[x.index()].body {
            // The item of a repeat's iteration, one of several: a name none
            // of them has (#4719).
            if self.choice(cid).by_iteration {
                let lacks = |&b: &TemplateId| {
                    let e = self.single_child(b)?;
                    let held = self.settled.item_held_as.get(&(b, e)).copied();
                    let ty = held.unwrap_or(self.outlined(b).elems[e.index()].component_type);
                    (!ty.computes_entries() && ty.named_prop(d.strings.get(prop).trim()).is_none())
                        .then_some(ty)
                };
                let types: Option<Vec<_>> = self.choice(cid).branches.iter().map(lacks).collect();
                if let Some(ty) = types.and_then(|types| crate::components::types::join(&types)) {
                    return Some(Error::UnknownProp {
                        name: d.macro_written(m).rsplit_once('.')?.0.into(),
                        tag: ty.tag().into(),
                        prop: d.strings.get(prop).trim().into(),
                    });
                }
            }
            (rt, x) = (self.choice(cid).branches.iter())
                .find_map(|&b| Some((b, self.single_child(b)?)))
                .filter(|&(b, x)| self.is_collection(b, x))?;
        }
        let ty = self.outlined(rt).elems[x.index()].component_type;
        // A group has errors of its own.
        if ty.plays(Role::Group) {
            return None;
        }
        let spelled = self.item_spelled(ar, rt, x, ty, d.strings.get(prop).trim())?;
        Some(self.collection_lacks(m, parts, rt, x, &spelled))
    }

    /// The error of a name after an entry of a list of values
    /// (`$l[2].bogus`) no component of the entry's type has; None for any
    /// other reference (#4378).
    fn entry_lacks(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<Error> {
        let d = self.dast;
        let [name, after] = d.macro_path(m) else {
            return None;
        };
        let after = d.strings.get(*after).trim();
        let mut parts = d.macro_parts(m);
        let (head, last) = (parts.next()?, parts.next()?);
        if d.part_indices(head).count() != 1 || d.part_indices(last).next().is_some() {
            return None;
        }
        // A list made from a component (`<list extend="$a[2]"/>` of an atom)
        // holds that, not an entry of its own type (#5320).
        let (hops, le) = self.lookup_in_doc(t, scope, *name, 0, m).ok().flatten()?;
        let list = self.outlined(self.template_up(t, hops)).elems[le.index()].written();
        let of_an_item = |a: &str| {
            (d.attr_peek(list, a)).is_some_and(|a| {
                (d.attr_children(a).iter())
                    .any(|&n| d.kind(n) == NodeKind::Macro && d.macro_has_index(n))
            })
        };
        if list == NodeId::NONE || ["extend", "copy"].into_iter().any(of_an_item) {
            return None;
        }
        let (_, ty) = self.entry_with_type(ar, t, scope, m, 1)?;
        if ty.resolve_prop(after).is_some() || ty.prop_type(after).is_some() {
            return None;
        }
        Some(Error::UnknownProp {
            name: d.macro_written(m).split('.').next()?.into(),
            tag: ty.tag().into(),
            prop: after.into(),
        })
    }

    fn walk_ref(&self, ar: &mut Arenas, t: TemplateId, scope: ElemId, m: NodeId) -> Result<RefId> {
        if let Some(&(x, i)) = self.settled.entry_rows.get(&(t, scope, m)) {
            return self.plan_from(ar, t, x, m, i);
        }
        match self.walk_ref_upto(ar, t, scope, m, None) {
            Err(e @ (Error::PathTooDeep(_) | Error::UnknownProp { .. })) => self
                .walk_value_text(ar, t, scope, m)
                .map(Ok)
                .or_else(|| self.walk_entry_coordinate(ar, t, scope, m, None))
                .or_else(|| self.walk_entry_hide(ar, t, scope, m).map(Ok))
                .or_else(|| self.walk_entry_words(ar, t, scope, m).map(Ok))
                .or_else(|| self.walk_entry_prop(ar, t, scope, m).map(Ok))
                .unwrap_or_else(|| {
                    Err(self
                        .item_named_after(ar, t, scope, m)
                        .or_else(|| self.items_prop_after(ar, t, scope, m))
                        .or_else(|| self.entry_lacks(ar, t, scope, m))
                        .unwrap_or(e))
                }),
            Err(e @ Error::CollectionHasNoProp { .. }) => {
                Err(self.item_named_after(ar, t, scope, m).unwrap_or(e))
            }
            Err(e @ Error::UnknownName(_)) => {
                Err(self.items_prop_after(ar, t, scope, m).unwrap_or(e))
            }
            Ok(r)
                if self.entry_reads_itself(ar, t, r, m)
                    || self.reads_its_collect(ar, t, r, m)
                    || self.indexes_its_holder(ar, t, r, m) =>
            {
                Err(Error::CycleAt {
                    label: format!("${}", self.dast.macro_written(m)),
                    marks: vec![m],
                    boxes: Vec::new(),
                })
            }
            other => other,
        }
    }

    /// Whether reference `m` (`$mm[1]`), one name and a literal index,
    /// names an entry of a list whose children write it as a reference
    /// that reads an input (`<list>$mi 3</list>`, #4923).
    fn written_entry_reads_input(&self, t: TemplateId, scope: ElemId, m: NodeId) -> bool {
        let d = self.dast;
        if m == NodeId::NONE || !d.is_macro(m) {
            return false;
        }
        let (&[name], Some(part)) = (d.macro_path(m), d.macro_parts(m).next()) else {
            return false;
        };
        let k = match d.part_indices(part).collect::<Vec<_>>()[..] {
            [[c]] if d.kind(*c) == NodeKind::Text => match d.str(*c).trim().parse::<usize>() {
                Ok(k) if k >= 1 => k - 1,
                _ => return false,
            },
            _ => return false,
        };
        let Ok(Some((hops, e))) = self.lookup_in_doc(t, scope, name, 0, m) else {
            return false;
        };
        let lt = self.template_up(t, hops);
        let el = self.elem(lt, e);
        if el.node == NodeId::NONE
            || !(el.component_type.plays(Role::ItemList) || el.component_type.lists_entries())
        {
            return false;
        }
        let mut at = 0;
        for &c in d.children(el.node) {
            match d.kind(c) {
                NodeKind::Text => at += d.str(c).split_whitespace().count(),
                NodeKind::Macro if at == k => {
                    return !d.macro_has_index(c)
                        && d.macro_path(c).len() == 1
                        && self
                            .lookup_in_doc(lt, el.name_scope, d.macro_path(c)[0], 0, c)
                            .ok()
                            .flatten()
                            .is_some_and(|(h, x)| self.reads_input(self.template_up(lt, h), x, 0));
                }
                NodeKind::Macro | NodeKind::Element => at += 1,
                _ => {}
            }
            if at > k {
                return false;
            }
        }
        false
    }

    /// Whether node `m` is written inside element `node`, at any depth.
    pub(in crate::compile) fn written_within(&self, node: NodeId, m: NodeId) -> bool {
        node != NodeId::NONE && m != NodeId::NONE && written_within(self.dast, node, m)
    }

    /// The cycle reference `m`, written in an attribute, makes where its
    /// first name is an element written around it (an option's
    /// `selectWeight="$b.x"` of select `b`, a math input's
    /// `prefillLatex="$a.latex"`): what the element is made from reads
    /// it (NAMES-1.7, #5129).
    pub(in crate::compile) fn cycle_through_holder(
        &self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<Error> {
        let d = self.dast;
        let &first = d.macro_path(m).first()?;
        let (hops, e) = self.lookup_in_doc(t, scope, first, 0, m).ok().flatten()?;
        let node = self.elem(self.template_up(t, hops), e).node;
        (node != NodeId::NONE && written_within(d, node, m)).then(|| Error::CycleAt {
            label: format!("${}", d.macro_written(m)),
            marks: vec![m],
            boxes: Vec::new(),
        })
    }

    /// Whether reference `m` (planned as `r`) indexes, by its first name,
    /// a select, a conditional or a group it is written in (`$s[1]` in
    /// one of `s`'s options): what it names is among what holds it, so it
    /// reads itself, an error in every variant and case (NAMES-1.7,
    /// #5132).
    fn indexes_its_holder(&self, ar: &Arenas, t: TemplateId, r: RefId, m: NodeId) -> bool {
        let d = self.dast;
        let plan = &ar.refs[r.index()];
        let (Some(Step::Elem(x)), true) = (plan.steps.first(), plan.steps.len() >= 2) else {
            return false;
        };
        if !d
            .macro_parts(m)
            .next()
            .is_some_and(|p| d.part_indices(p).next().is_some())
        {
            return false;
        }
        let xt = self.template_up(t, plan.hops);
        let Some(el) = self.outlined(xt).elems.get(x.index()) else {
            return false;
        };
        if el.node == NodeId::NONE {
            return false;
        }
        // A repeat indexed in its own attributes (`for="$d[1]"`): its
        // iterations are made from them (#5129).
        if matches!(el.body, Body::Repeat { .. }) {
            return d.attrs(el.node).any(|a| {
                d.attr_children(a)
                    .iter()
                    .any(|&n| n == m || written_within(d, n, m))
            });
        }
        let holder = matches!(el.body, Body::Choice(_)) || el.component_type.plays(Role::Group);
        holder && written_within(d, el.node, m)
    }

    /// Whether reference `m` (planned as `r`), an item of a collect by an
    /// index (`$ps[1]`), is written inside one of the components the
    /// collect gathers: it reads the collect, which reads it, a cycle
    /// whichever entry it names (NAMES-1.7, #5188).
    fn reads_its_collect(&self, ar: &mut Arenas, t: TemplateId, r: RefId, m: NodeId) -> bool {
        let plan = &ar.refs[r.index()];
        let [.., Step::Elem(c), Step::Item(Collection::Gathered, _)] = &plan.steps[..] else {
            return false;
        };
        let c = *c;
        let Ok((_, Some((rt, _)))) = self.ref_target(ar, t, r) else {
            return false;
        };
        if !matches!(
            self.outlined(rt).elems.get(c.index()).map(|el| &el.body),
            Some(Body::Collect { .. })
        ) {
            return false;
        }
        let Some(found) = self.gathered_members(ar, rt, c) else {
            return false;
        };
        found.iter().any(|&(ft, f)| {
            let node = self.elem(ft, f).node;
            node != NodeId::NONE && written_within(self.dast, node, m)
        })
    }

    /// What an entry of a `<sort>` or `<shuffle>` of bare literals with no
    /// written `type` reads (`$s[2].text` of `<sort>3 1 2</sort>`, #4378):
    /// a math, as such an operator reads its text, a number where every
    /// piece is one, which a property after it reads alike. None for any
    /// other reference: an operand from a reference or an element is
    /// typed where it is planned.
    pub(in crate::compile) fn literal_entry_kind(
        &self,
        ar: &Arenas,
        t: TemplateId,
        r: RefId,
    ) -> Option<ValueKind> {
        let plan = &ar.refs[r.index()];
        if plan.entries.len() != 1
            || !matches!(
                plan.prop,
                Some(RefProp {
                    sel: PropSel::At(PropAt::List),
                    ..
                })
            )
        {
            return None;
        }
        let Some(&Step::Elem(e)) = plan.steps.last() else {
            return None;
        };
        let rt = self.template_up(t, plan.hops);
        let el = &self.outlined(rt).elems[e.index()];
        if !el.component_type.reads_literals_as_math()
            || el.extend.is_some()
            || el.cloned
            || el.node == NodeId::NONE
            || el.source() != NodeId::NONE
            || self.dast.attr_peek(el.node, "type").is_some()
            || self.dast.children(el.node).is_empty()
        {
            return None;
        }
        // Its pieces bare literals, or maths, numbers and lists of them
        // written as components (#4502): a math, each, as it sorts them.
        let d = self.dast;
        let kids = &self.outlined(rt).elems;
        let maths = d.children(el.node).iter().all(|&c| match d.kind(c) {
            NodeKind::Text => true,
            NodeKind::Element => el.children.iter().any(|ch| match ch {
                Child::Elem(x) => {
                    let row = &kids[x.index()];
                    row.node == c
                        && row.extend.is_none()
                        && (matches!(
                            crate::components::PropType::Is(row.component_type).value_kind(),
                            Some(ValueKind::Math | ValueKind::Number)
                        ) || matches!(
                            row.component_type.list_entry(),
                            Some(EntryKind::Math | EntryKind::Number)
                        ))
                }
                _ => false,
            }),
            _ => false,
        });
        maths.then_some(ValueKind::Math)
    }

    /// Whether element row `el` is written in the source with nothing but
    /// text as its content (or none, a `<sequence>`): no element, no
    /// reference, and no copy or extend of another.
    fn written_text_only(&self, el: &Elem) -> bool {
        let d = self.dast;
        el.extend.is_none()
            && !el.cloned
            && el.children.iter().all(|c| matches!(c, Child::Text(_)))
            // A sort keeps no children in its outline: its written ones.
            && (el.node == NodeId::NONE
                || d.children(el.node)
                    .iter()
                    .all(|&c| matches!(d.kind(c), NodeKind::Text)))
    }

    /// What gives entry `k` (1 the first) of typed list `e` of template
    /// `t` holding plain words and at least one collect whose source says
    /// what it gathers: the collect, where the component it gathers there
    /// writes no `hide`, or none for a word of the list's own text. None
    /// for anything else.
    fn gathered_entry(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        k: i64,
    ) -> Option<Option<ElemId>> {
        let d = self.dast;
        let el = self.outlined(t).elems[e.index()].clone();
        if !crate::components::values::list::holds_sources(el.component_type)
            || el.extend.is_some()
            || el.cloned
            || el.node == NodeId::NONE
            || el.source() != NodeId::NONE
        {
            return None;
        }
        let mut k = usize::try_from(k).ok()?.checked_sub(1)?;
        // Whether entry `k` is a word, and whether a collect is written.
        let (mut word, mut collects) = (false, false);
        for &c in d.children(el.node) {
            match d.kind(c) {
                NodeKind::Text => {
                    let text = d.str(c);
                    if !text
                        .chars()
                        .all(|ch| ch.is_alphanumeric() || ch.is_whitespace())
                    {
                        return None;
                    }
                    let n = text.split_whitespace().count();
                    if k < n {
                        word = true;
                    }
                    k = k.saturating_sub(n);
                }
                NodeKind::Element => {
                    let x = el.children.iter().find_map(|ch| match ch {
                        Child::Elem(x) if self.outlined(t).elems[x.index()].node == c => Some(*x),
                        _ => None,
                    })?;
                    if !matches!(self.outlined(t).elems[x.index()].body, Body::Collect { .. }) {
                        return None;
                    }
                    let members = self.gathered_members(ar, t, x)?;
                    collects = true;
                    if word {
                        continue;
                    }
                    if k < members.len() {
                        let (mt, me) = members[k];
                        let member = &self.outlined(mt).elems[me.index()];
                        if member.node == NodeId::NONE || d.attr_peek(member.node, "hide").is_some()
                        {
                            return None;
                        }
                        return Some(Some(x));
                    }
                    k -= members.len();
                }
                _ => return None,
            }
        }
        (word && collects).then_some(None)
    }

    /// The reference that gives the `k`-th entry of typed list row `el`,
    /// written in place with nothing but numbers and references, each naming
    /// one component that is no list or group, or, with `props`, one number
    /// or math of one: its plan, the entry's source (#4378).
    fn referenced_entry(
        &self,
        ar: &mut Arenas,
        rt: TemplateId,
        el: &Elem,
        k: i64,
        props: bool,
    ) -> Option<RefId> {
        let d = self.dast;
        if !crate::components::values::list::holds_sources(el.component_type)
            || el.extend.is_some()
            || el.cloned
            || el.node == NodeId::NONE
            || el.source() != NodeId::NONE
        {
            return None;
        }
        let mut macros = Vec::new();
        for &c in d.children(el.node) {
            match d.kind(c) {
                NodeKind::Text => {
                    // Numbers apart from the references beside them.
                    let text = d.str(c);
                    let kids = d.children(el.node);
                    let apart = (kids.first() == Some(&c) || text.starts_with(char::is_whitespace))
                        && (kids.last() == Some(&c) || text.ends_with(char::is_whitespace));
                    let words = text.split_whitespace();
                    if !apart || !words.clone().all(|w| w.parse::<f64>().is_ok()) {
                        return None;
                    }
                    macros.extend(words.map(|_| None));
                }
                NodeKind::Macro => macros.push(Some(c)),
                _ => return None,
            }
        }
        let scope = el.name_scope;
        let mut plans = Vec::with_capacity(macros.len());
        for n in macros {
            let Some(n) = n else {
                plans.push(None);
                continue;
            };
            let p = self.plan_ref_naming(ar, rt, scope, n).ok()?;
            let plan = &ar.refs[p.index()];
            if props
                && plan.prop.is_some()
                && plan.entries.is_empty()
                && plan.then.is_none()
                && matches!(
                    self.ref_value_kind(ar, rt, p),
                    Some(ValueKind::Math | ValueKind::Number)
                )
            {
                plans.push(Some(p));
                continue;
            }
            if plan.prop.is_some()
                || !plan.entries.is_empty()
                || plan.then.is_some()
                || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            {
                return None;
            }
            let Some(&Step::Elem(x)) = plan.steps.last() else {
                return None;
            };
            let ty = self.outlined(self.template_up(rt, plan.hops)).elems[x.index()].component_type;
            if crate::components::values::list::holds_sources(ty)
                || ty.reads_literals_as_math()
                || ty.live_len().is_some()
                || ty.plays(Role::Group)
                || ty.lists_items()
                // One value, one entry: no list (a `<sequence>`'s).
                || !matches!(
                    crate::components::PropType::Is(ty).value_kind(),
                    Some(ValueKind::Math | ValueKind::Number | ValueKind::Text | ValueKind::Boolean)
                )
            {
                return None;
            }
            plans.push(Some(p));
        }
        let k = usize::try_from(k).ok()?.checked_sub(1)?;
        plans.get(k).copied().flatten()
    }

    /// The text or LaTeX of the entry `r` names of a list that a reference
    /// gives (`$l[1].text` of `<list name="l">$n 2</list>`), where the list
    /// writes no display setting: what the reference names shows, by its own
    /// (LISTS-1.5).
    fn text_of_referenced_entry(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        r: RefId,
        name: &str,
    ) -> Option<RefId> {
        let plan = &ar.refs[r.index()];
        let ([only], Some(&Step::Elem(e))) = (&plan.entries[..], plan.steps.last()) else {
            return None;
        };
        let (k, hops) = (only.index.constant_value()?, plan.hops);
        if !matches!(plan.prop?.sel, PropSel::At(PropAt::List))
            || !matches!(
                self.ref_value_kind(ar, t, r),
                Some(ValueKind::Math | ValueKind::Number)
            )
        {
            return None;
        }
        let rt = self.template_up(t, hops);
        let row = &self.outlined(rt).elems[e.index()];
        if (crate::document::DISPLAY_SETTINGS.iter())
            .any(|s| self.dast.attr_peek(row.node, s).is_some())
        {
            return None;
        }
        let of = self.referenced_entry(ar, rt, row, k, true)?;
        if ar.refs[of.index()].prop.is_none() {
            let ty = self.ref_type_of_plan(ar, rt, of)?;
            ar.refs[of.index()].prop = Some(RefProp::named(ty, name)?);
        } else {
            ar.refs[of.index()].then = Some(ValueText {
                latex: name == "latex",
                ..ValueText::TEXT
            });
        }
        ar.refs[of.index()].hops += hops;
        Some(of)
    }

    /// The component type a whole-element plan `p` of template `t` names.
    fn ref_type_of_plan(&self, ar: &Arenas, t: TemplateId, p: RefId) -> Option<ComponentType> {
        let plan = &ar.refs[p.index()];
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return None;
        };
        Some(self.outlined(self.template_up(t, plan.hops)).elems[x.index()].component_type)
    }

    /// Whether a `<sort>` or `<shuffle>` row `el` holds, written in it,
    /// only text and components none of which, nor any inside them,
    /// writes `hide`: each entry it shows, from one of them, is shown
    /// (#4502).
    fn sorts_unhidden(&self, el: &Elem) -> bool {
        let d = self.dast;
        fn unhidden(d: &crate::dast::Dast, n: NodeId) -> bool {
            d.children(n).iter().all(|&c| match d.kind(c) {
                NodeKind::Text => true,
                // A collection or an extend brings components from
                // elsewhere, with their own hides.
                NodeKind::Element => {
                    d.attr_peek(c, "hide").is_none()
                        && d.attr_peek(c, "extend").is_none()
                        && !d.str(c).eq_ignore_ascii_case("collect")
                        && unhidden(d, c)
                }
                _ => false,
            })
        }
        el.component_type.reads_literals_as_math()
            && el.extend.is_none()
            && !el.cloned
            && el.node != NodeId::NONE
            && el.source() == NodeId::NONE
            && unhidden(d, el.node)
    }

    /// Whether ordered list `e` of template `t` reads the own `hide` of
    /// every entry (#2982, #4502). Each operand is one of:
    /// - an element whose `hide`, and whatever hides it there, the list
    ///   reads: no list, repeat, collection or choice, alone or in
    ///   `<group>`s;
    /// - a typed list whose entries are its element children, or its text;
    /// - a bare reference by names to either, which takes its source's own
    ///   `hide` (INHERITANCE-2.4); not to an input or an answer, whose
    ///   reference is its value.
    ///
    /// Elsewhere (a repeat's items, a collection's, an indexed reference)
    /// an entry's `hide` after an index stays refused, not read as false.
    fn hides_known(&self, ar: &mut Arenas, t: TemplateId, e: ElemId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        let children = el.children.clone();
        if !children.is_empty() {
            return children.iter().all(|c| match c {
                Child::Text(_) => true,
                Child::Elem(k) => {
                    self.plain_operand(t, *k, 0)
                        || self.typed_list_known(t, *k)
                        || self.repeat_operand(t, *k)
                }
                Child::Macro(_) => false,
            });
        }
        // References alone: the outline keeps none of a sort's children,
        // its written ones are read where they are.
        let d = self.dast;
        let (node, scope) = (el.node, el.name_scope);
        if node == NodeId::NONE || el.source() != NodeId::NONE || el.extend.is_some() || el.cloned {
            return false;
        }
        let mut any = false;
        for &c in d.children(node) {
            match d.kind(c) {
                NodeKind::Text => {}
                NodeKind::Macro if self.ref_operand_known(ar, t, scope, c) => any = true,
                _ => return false,
            }
        }
        any
    }

    /// Whether element `k` of template `t` is a repeat whose iterations
    /// each hold components that hide by their own `hide` alone
    /// ([`Self::plain_operand`]), each one operand hidden also where the
    /// repeat is, as an ordered list reads them (`path_hides`, #4178).
    fn repeat_operand(&self, t: TemplateId, k: ElemId) -> bool {
        let el = &self.outlined(t).elems[k.index()];
        let Body::Repeat { template } = el.body else {
            return false;
        };
        let kids = &self.outlined(template).children;
        !el.cloned
            && el.extend.is_none()
            && kids.iter().any(|c| matches!(c, Child::Elem(_)))
            && kids.iter().all(|c| match c {
                Child::Elem(x) => self.plain_operand(template, *x, 0),
                Child::Text(s) => self.dast.strings.get(*s).trim().is_empty(),
                Child::Macro(_) => false,
            })
    }

    /// Whether element `k` of template `t` hides by its own `hide` alone,
    /// or in `<group>`s that do: no typed or capped list, repeat,
    /// collection or choice ([`Self::hides_known`]).
    fn plain_operand(&self, t: TemplateId, k: ElemId, depth: usize) -> bool {
        let el = &self.outlined(t).elems[k.index()];
        if !matches!(el.body, Body::Plain)
            || crate::components::values::list::holds_sources(el.component_type)
            || el.component_type.live_len().is_some()
            || el.extend.is_some()
            || el.cloned
        {
            return false;
        }
        if !el.component_type.plays(crate::components::Role::Group) {
            return true;
        }
        depth < 8
            && el.children.iter().all(|c| match c {
                Child::Elem(x) => self.plain_operand(t, *x, depth + 1),
                Child::Text(s) => self.dast.strings.get(*s).trim().is_empty(),
                Child::Macro(_) => false,
            })
    }

    /// Whether element `k` of template `t` is a typed list whose entries'
    /// own hides are known (#4502): its children all text, which hides
    /// by nothing, or all elements with no group, list, repeat or choice
    /// of their own, its `k`-th entry its `k`-th child.
    fn typed_list_known(&self, t: TemplateId, k: ElemId) -> bool {
        let el = &self.outlined(t).elems[k.index()];
        if !matches!(el.body, Body::Plain)
            || !crate::components::values::list::holds_sources(el.component_type)
            || el.component_type.live_len().is_some()
            || el.extend.is_some()
            || el.cloned
        {
            return false;
        }
        let elems = el
            .children
            .iter()
            .filter(|c| matches!(c, Child::Elem(_)))
            .count();
        // Its written children: the outline keeps no text beside elements.
        let d = self.dast;
        if el.node != NodeId::NONE
            && !d.children(el.node).iter().all(|&c| match d.kind(c) {
                NodeKind::Text => elems == 0 || d.str(c).trim().is_empty(),
                NodeKind::Element => true,
                _ => false,
            })
        {
            return false;
        }
        el.children.iter().all(|c| match c {
            Child::Text(s) => elems == 0 || self.dast.strings.get(*s).trim().is_empty(),
            Child::Elem(x) => {
                self.plain_operand(t, *x, 0)
                    && !self.outlined(t).elems[x.index()]
                        .component_type
                        .plays(crate::components::Role::Group)
            }
            Child::Macro(_) => false,
        })
    }

    /// Whether `$ref` child `id` of ordered list `e` names, by a path of
    /// names alone, a component whose own `hide` is its entry's (#4502),
    /// or a typed list whose entries' are known.
    fn ref_operand_known(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        node: NodeId,
    ) -> bool {
        let d = self.dast;
        if d.macro_parts(node)
            .any(|p| d.part_indices(p).next().is_some())
        {
            return false;
        }
        let Ok(r) = self.plan_ref_naming(ar, t, scope, node) else {
            return false;
        };
        let plan = &ar.refs[r.index()];
        let Some(&Step::Elem(target)) = plan.steps.last() else {
            return false;
        };
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || plan.then.is_some()
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return false;
        }
        let rt = self.template_up(t, plan.hops);
        let ty = self.outlined(rt).elems[target.index()].component_type;
        // A bare reference to an input, an answer, an award or a choice is its value
        // (REFERENCES-1.3), which the sort doesn't hide.
        if ty.bare_reference_is_value() {
            return false;
        }
        let group = ty.plays(crate::components::Role::Group);
        (self.plain_operand(rt, target, 0) && !group) || self.typed_list_known(rt, target)
    }

    /// A path too deep that ends on `hide` or `hidden` after an entry of a
    /// list of values (`$s[1].hide`, `$ml[1].hidden`, #4378) the list
    /// made from its own text: such an entry has no `hide` attribute, so
    /// its `hide` is false, and it is hidden where the list is, so its
    /// `hidden` is the list's (LISTS-1.4). None for anything else: an
    /// entry that is a component is reached as that component, and one
    /// from a component or a reference among a list's children stays
    /// refused, not read as false. So is its `styleNumber` the list's,
    /// which it is drawn in (LISTS-1.4, #3163).
    fn walk_entry_hide(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<RefId> {
        let d = self.dast;
        let names = d.macro_path(m);
        let last_part = d.macro_parts(m).last()?;
        let name = d.strings.get(*names.last()?).trim();
        if names.len() < 2
            || d.part_indices(last_part).next().is_some()
            || !matches!(name, "hide" | "hidden" | "styleNumber")
        {
            return None;
        }
        // What an entry the list makes from its text has of the list.
        let style = name == "styleNumber";
        let of_list = style || name == "hidden";
        let r = self
            .walk_ref_upto(ar, t, scope, m, Some(names.len() - 1))
            .ok()?;
        let plan = &ar.refs[r.index()].clone();
        // An entry of a list of values: an entry that is a component has
        // its own path, no list prop.
        if plan.entries.is_empty()
            || plan.then.is_some()
            || !matches!(
                plan.prop,
                Some(RefProp {
                    sel: PropSel::At(PropAt::List),
                    ..
                })
            )
        {
            return None;
        }
        let Some(&Step::Elem(e)) = plan.steps.last() else {
            return None;
        };
        let rt = self.template_up(t, plan.hops);
        // Its entries made from its own text alone (`<sequence>`,
        // `<mathList>1 2</mathList>`, `<sort>2 1</sort>`): an entry from
        // a component or a reference keeps that one's hide, which this
        // doesn't read.
        let row = &self.outlined(rt).elems[e.index()];
        let list_ty = row.component_type;
        // Any other entry may have a style of its own, and one past the
        // last has none.
        let past = self.past_written_text(row, &plan.entries);
        if style && !past && !self.is_text_entry(rt, e, &plan.entries) {
            return None;
        }
        if row.extend.is_some() {
            let k = plan.entries[0].index.constant_value()?;
            return (plan.entries.len() == 1)
                .then(|| self.copied_entry_hide(ar, plan, (rt, e), k, name, m))?;
        }
        // A typed list holding one ordered list alone: its entries are
        // that list's, each at its place (#4378).
        if let Some((x, list)) = self.sole_ordered_list(rt, row) {
            if !self.hides_known(ar, rt, x) || plan.entries.len() != 1 {
                return None;
            }
            plan.entries[0].index.constant_value()?;
            let plan = &mut ar.refs[r.index()];
            *plan.steps.last_mut()? = Step::Elem(x);
            plan.prop = Some(RefProp::of(list, PropSel::At(PropAt::List)));
            plan.node = m;
            plan.then = Some(ValueText {
                latex: false,
                boolean: false,
                number: false,
                hide: false,
                entry_hide: Some(if name == "hidden" {
                    EntryHide::Hidden
                } else {
                    EntryHide::Own
                }),
                words: None,
                whether: None,
            });
            return Some(r);
        }
        // An entry a collect written in this list gives, where its source
        // says what it gathers (`<textList><collect hide .../> r</textList>`,
        // #2982): the gathered component's, of no hide of its own unless
        // it writes one, which isn't read here, and hidden where the
        // collect is (INHERITANCE-2.4); or a word of the list's text
        // beside it, hidden with the list.
        if !list_ty.def().flags.takes_no_whole_write
            && let [only] = &plan.entries[..]
            && let Some(k) = only.index.constant_value()
            && let Some(x) = self.gathered_entry(ar, rt, e, k)
        {
            // A word of the list's own text beside: hidden with the list.
            let x = x.unwrap_or(e);
            let ty = self.outlined(rt).elems[x.index()].component_type;
            let hidden = RefProp::named(ty, "hidden")?;
            let plan = &mut ar.refs[r.index()];
            plan.node = m;
            if name == "hidden" {
                *plan.steps.last_mut()? = Step::Elem(x);
                plan.entries.clear();
                plan.prop = Some(hidden);
            } else {
                plan.then = Some(ValueText {
                    latex: false,
                    boolean: false,
                    number: false,
                    hide: true,
                    entry_hide: None,
                    words: None,
                    whether: None,
                });
            }
            return Some(r);
        }
        // An entry a list written in this one makes from its text: no
        // hide of its own, and hidden with that list (LISTS-2.7). Not an
        // ordered list's, whose entries the run places.
        if !list_ty.def().flags.takes_no_whole_write
            && let [only] = &plan.entries[..]
            && let Some(k) = only.index.constant_value()
            && let Some(k) = usize::try_from(k).ok().and_then(|k| k.checked_sub(1))
            && let Some(&WrittenEntry::TextOf(x)) =
                self.authored_entries(rt, e).as_ref().and_then(|a| a.get(k))
        {
            let ty = self.outlined(rt).elems[x.index()].component_type;
            let hidden = RefProp::named(ty, if style { name } else { "hidden" })?;
            let plan = &mut ar.refs[r.index()];
            plan.node = m;
            if of_list {
                *plan.steps.last_mut()? = Step::Elem(x);
                plan.entries.clear();
                plan.prop = Some(hidden);
            } else {
                plan.then = Some(ValueText {
                    latex: false,
                    boolean: false,
                    number: false,
                    hide: true,
                    entry_hide: None,
                    words: None,
                    whether: None,
                });
            }
            return Some(r);
        }
        // Entries an operator computes (a `<cumulativeSum>`'s): no source's
        // hide, as a list's own text's.
        let computed = !list_ty.reads_literals_as_math()
            && !crate::components::values::list::holds_sources(list_ty)
            && row.extend.is_none()
            && !row.cloned;
        // An entry of a list that orders components as the run decides (a
        // `<sort>`'s, a `<shuffle>`'s): its own hide and its hidden are
        // the list's cells for that entry (#2982).
        if !self.sorts_unhidden(row)
            && crate::components::ListShape::new(list_ty, None).own_hides()
            && plan.entries.len() == 1
            && plan.entries[0].index.constant_value().is_some()
            && self.hides_known(ar, rt, e)
        {
            let plan = &mut ar.refs[r.index()];
            plan.node = m;
            plan.then = Some(ValueText {
                latex: false,
                boolean: false,
                number: false,
                hide: false,
                entry_hide: Some(if name == "hidden" {
                    EntryHide::Hidden
                } else {
                    EntryHide::Own
                }),
                words: None,
                whether: None,
            });
            return Some(r);
        }
        if !self.written_text_only(row) && !self.sorts_unhidden(row) && !computed {
            // A typed list of references each to one component: entry
            // `k` is the `k`-th one's, its own hide and hidden.
            // Planned where the list is: this reference's own template.
            if plan.hops != 0 {
                return None;
            }
            let k = plan.entries[0].index.constant_value()?;
            let target = self.referenced_entry(ar, rt, row, k, false)?;
            let ty = self.ref_type_of_plan(ar, t, target)?;
            let prop = RefProp::named(ty, name)?;
            let plan = &mut ar.refs[target.index()];
            plan.prop = Some(prop);
            plan.node = m;
            return Some(target);
        }
        let list = self.elem(rt, e).component_type;
        let hidden = RefProp::named(list, if style { name } else { "hidden" })?;
        let plan = &mut ar.refs[r.index()];
        plan.node = m;
        // Past the end there is no entry for the list's to be.
        // Nor is there one past the results an operator has for now
        // (`$c[2].hidden`, #4378): where nothing in the document writes
        // `hide`, an entry there is is not hidden.
        let unhidden = || {
            let d = self.dast;
            !NodeId::below(d.len()).any(|n| d.attr_peek(n, "hide").is_some())
        };
        if of_list && !past && !(computed && !style && unhidden()) {
            plan.entries.clear();
            plan.prop = Some(hidden);
        } else {
            plan.then = Some(ValueText {
                latex: false,
                boolean: false,
                number: false,
                hide: true,
                entry_hide: None,
                words: None,
                whether: None,
            });
        }
        Some(r)
    }

    /// Whether the one index of `entries` is a literal past the last word of
    /// `row`, a list, a sort or a shuffle written with text alone.
    fn past_written_text(&self, row: &Elem, entries: &[EntryIndex]) -> bool {
        let [only] = entries else { return false };
        let Some(k) = only.index.constant_value() else {
            return false;
        };
        let ty = row.component_type;
        if !(crate::components::values::list::holds_sources(ty) || ty.reads_literals_as_math())
            || row.node == NodeId::NONE
            || !self.written_text_only(row)
        {
            return false;
        }
        let d = self.dast;
        let text: String = d.children(row.node).iter().map(|&c| d.str(c)).collect();
        let n = crate::components::values::list::split_pieces(&text).len();
        n > 0 && usize::try_from(k).is_ok_and(|k| k > n)
    }

    /// Whether the one index of `entries` names an entry that list `e` of
    /// template `t` makes from its own text, or a list written in it from
    /// its text.
    fn is_text_entry(&self, t: TemplateId, e: ElemId, entries: &[EntryIndex]) -> bool {
        let row = &self.outlined(t).elems[e.index()];
        let [only] = entries else { return false };
        let k = (only.index.constant_value())
            .and_then(|k| usize::try_from(k).ok())
            .and_then(|k| k.checked_sub(1));
        let Some(k) = k.filter(|_| row.extend.is_none() && !row.cloned) else {
            return false;
        };
        if self.written_text_only(row) && row.node != NodeId::NONE {
            let d = self.dast;
            let text: String = d.children(row.node).iter().map(|&c| d.str(c)).collect();
            return k < crate::components::values::list::split_pieces(&text).len();
        }
        (self.authored_entries(t, e))
            .is_some_and(|all| matches!(all.get(k), Some(WrittenEntry::TextOf(_))))
    }

    /// A path too deep that ends on `functionSymbols`, or on an index into
    /// it, after an entry a list made from its own text
    /// (`$l[1].functionSymbols[1]`, #2987): a math that writes none, so the
    /// default's, `f, g`. None for a list that writes its own, an entry
    /// that isn't known to be a math, or an index that names neither.
    fn walk_entry_words(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<RefId> {
        let d = self.dast;
        let names = d.macro_path(m);
        let last = d.macro_parts(m).last()?;
        if names.len() < 2 || d.strings.get(*names.last()?).trim() != "functionSymbols" {
            return None;
        }
        let r = self
            .walk_ref_upto(ar, t, scope, m, Some(names.len() - 1))
            .ok()?;
        let kind = self
            .ref_value_kind(ar, t, r)
            .or_else(|| self.literal_entry_kind(ar, t, r));
        let plan = &ar.refs[r.index()];
        let of_list = plan
            .prop
            .is_some_and(|p| p.sel == PropSel::At(PropAt::List));
        if kind != Some(ValueKind::Math) || !of_list || plan.entries.len() != 1 {
            return None;
        }
        let &Step::Elem(e) = plan.steps.last()? else {
            return None;
        };
        let el = &self.outlined(self.template_up(t, plan.hops)).elems[e.index()];
        if !self.written_text_only(el) || d.attr_peek(el.node, "functionSymbols").is_some() {
            return None;
        }
        let mut indices = d.part_indices(last);
        let (k, text) = match (indices.next(), indices.next()) {
            (None, _) => (0, "f, g"),
            (Some(i), None) => {
                let display = Written(d, m);
                let index = self.plan_entry_index(ar, t, scope, i, display).ok()?;
                match index.constant_value()? {
                    1 => (1, "f"),
                    2 => (2, "g"),
                    _ => return None,
                }
            }
            _ => return None,
        };
        ar.entry_words[k] = Some(ar.intern_literal(d, text));
        let plan = &mut ar.refs[r.index()];
        plan.node = m;
        plan.then = Some(ValueText {
            latex: false,
            boolean: false,
            number: false,
            hide: false,
            entry_hide: None,
            words: Some(k as u8),
            whether: None,
        });
        Some(r)
    }

    /// The `<sort>` or `<shuffle>` that is all typed list row `el` of
    /// template `t` holds, and its type.
    fn sole_ordered_list(&self, t: TemplateId, el: &Elem) -> Option<(ElemId, ComponentType)> {
        let d = self.dast;
        if !crate::components::values::list::holds_sources(el.component_type)
            || el.cloned
            || el.node == NodeId::NONE
            || el.source() != NodeId::NONE
        {
            return None;
        }
        let [Child::Elem(x)] = el.children[..] else {
            return None;
        };
        let mut written = d.children(el.node).iter().filter(|&&c| match d.kind(c) {
            NodeKind::Text => !d.str(c).trim().is_empty(),
            _ => true,
        });
        if written.next().is_none() || written.next().is_some() {
            return None;
        }
        let ty = self.outlined(t).elems[x.index()].component_type;
        crate::components::ListShape::new(ty, None)
            .own_hides()
            .then_some((x, ty))
    }

    /// The own `hide` of the component `p` of template `t` names whole, or
    /// that gives the one entry of a list it names (`$l[2]`, #4444): what a
    /// copy of it takes. None where no component gives it, whose copy is
    /// not hidden, or that isn't known here.
    pub(in crate::compile) fn own_hide_of(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<RefId> {
        let mut plan = ar.refs[p.index()].clone();
        if plan.names_nothing() || plan.then.is_some() {
            return None;
        }
        if plan.entries.is_empty() {
            // A property holds a value, not the component.
            if plan.prop.is_some() {
                return None;
            }
            plan.prop = self.prop_named(ar, t, p, "hide").ok()?;
            plan.prop?;
            return Some(ar.push_ref(plan));
        }
        let [entry] = &plan.entries[..] else {
            return None;
        };
        let k = entry.index.constant_value()?;
        if plan.prop.map(|prop| prop.sel) != Some(PropSel::At(PropAt::List)) {
            return None;
        }
        let Some(&Step::Elem(e)) = plan.steps.last() else {
            return None;
        };
        let rt = self.template_up(t, plan.hops);
        let row = &self.outlined(rt).elems[e.index()];
        if row.extend.is_some() && !row.cloned {
            return self.copied_entry_hide(ar, &plan, (rt, e), k, "hide", plan.node);
        }
        // One of a list that orders components as the run decides.
        if !self.sorts_unhidden(row)
            && crate::components::ListShape::new(row.component_type, None).own_hides()
        {
            if !self.hides_known(ar, rt, e) {
                return None;
            }
            plan.then = Some(ValueText {
                latex: false,
                boolean: false,
                number: false,
                hide: false,
                entry_hide: Some(EntryHide::Own),
                words: None,
                whether: None,
            });
            return Some(ar.push_ref(plan));
        }
        let at = usize::try_from(k).ok()?.checked_sub(1)?;
        match self
            .authored_entries(rt, e)
            .and_then(|entries| entries.into_iter().nth(at))
        {
            Some(WrittenEntry::Component(x)) => {
                let of = self.outlined(rt).elems[x.index()].component_type;
                *plan.steps.last_mut()? = Step::Elem(x);
                plan.prop = Some(RefProp::named(of, "hide")?);
                plan.entries.clear();
                Some(ar.push_ref(plan))
            }
            Some(WrittenEntry::TextOf(_)) => None,
            // Planned where the list is: this reference's own template.
            None if plan.hops == 0 => {
                let target = self.referenced_entry(ar, rt, row, k, false)?;
                let of = self.ref_type_of_plan(ar, t, target)?;
                ar.refs[target.index()].prop = Some(RefProp::named(of, "hide")?);
                Some(target)
            }
            None => None,
        }
    }

    /// `hide` or `hidden` after entry `k` of list `at` (its template and
    /// element), reached by `plan`, a copy or extend of a list of values
    /// that writes nothing in it: the own `hide` of the component written
    /// at that place in the list it copies (INHERITANCE-2.4, #3015).
    /// `hidden` is that too where nothing hides the copy: neither it, what
    /// is around it nor the lists it copies write a `hide`. None for
    /// anything else.
    fn copied_entry_hide(
        &self,
        ar: &mut Arenas,
        plan: &RefPlan,
        at: (TemplateId, ElemId),
        k: i64,
        name: &str,
        m: NodeId,
    ) -> Option<RefId> {
        let d = self.dast;
        let elems_only = |p: &RefPlan| p.steps.iter().all(|s| matches!(s, Step::Elem(_)));
        let writes_no_hide = |n: NodeId| n != NodeId::NONE && d.attr_peek(n, "hide").is_none();
        if !elems_only(plan) {
            return None;
        }
        let ((mut t, mut e), mut hops) = (at, plan.hops);
        let ty = self.outlined(t).elems[e.index()].component_type;
        if name == "hidden" {
            // What is around the copy, up to the document.
            if self.outlined(t).parent.is_some() {
                return None;
            }
            let mut x = self.outlined(t).elems[e.index()].name_scope;
            while x != ROOT_SCOPE {
                let el = &self.outlined(t).elems[x.index()];
                if !matches!(el.body, Body::Plain)
                    || el.extend.is_some()
                    || el.cloned
                    || !writes_no_hide(el.node)
                    || d.str(el.node).eq_ignore_ascii_case("setup")
                {
                    return None;
                }
                x = el.name_scope;
            }
        }
        for _ in 0..32 {
            let el = &self.outlined(t).elems[e.index()];
            if el.component_type != ty || (name == "hidden" && !writes_no_hide(el.node)) {
                return None;
            }
            let Some(p) = el.extend else {
                let k = usize::try_from(k).ok()?.checked_sub(1)?;
                let WrittenEntry::Component(x) = *self.authored_entries(t, e)?.get(k)? else {
                    return None;
                };
                let of = self.outlined(t).elems[x.index()].component_type;
                return Some(ar.push_ref(RefPlan {
                    hops,
                    node: m,
                    ..RefPlan::made(
                        hops,
                        vec![Step::Elem(x)],
                        Some(RefProp::named(of, "hide")?),
                        RefDisplay::Written,
                    )
                }));
            };
            // Content of its own gives entries of its own.
            if el.cloned
                || el.node == NodeId::NONE
                || el.source() != NodeId::NONE
                || d.children(el.node)
                    .iter()
                    .any(|&c| d.kind(c) != NodeKind::Text || !d.str(c).trim().is_empty())
            {
                return None;
            }
            let source = &ar.refs[p.index()];
            if source.prop.is_some() || source.then.is_some() || !elems_only(source) {
                return None;
            }
            hops += source.hops;
            (t, e) = self.static_target(ar, t, p)?;
        }
        None
    }

    /// Whether `m`, planned as `r`, reads a property of the point it is
    /// written in as an entry of its list (`$pl[1].y` in the first point of
    /// `pl`): an index reads the entry it names, which is made from `m`
    /// (NAMES-1.7, #4431). A property of the point by its name reads only
    /// what that property is made from, and a label is no part of it.
    fn entry_reads_itself(&self, ar: &Arenas, t: TemplateId, r: RefId, m: NodeId) -> bool {
        let d = self.dast;
        let plan = &ar.refs[r.index()];
        let [Step::Elem(list), Step::Item(Collection::ListPoints, k)] = &plan.steps[..] else {
            return false;
        };
        if plan.hops > 0 || plan.prop.is_none() {
            return false;
        }
        let mut items = Vec::new();
        self.entries_within(t, *list, 0, &mut items);
        let at = k.constant_value().and_then(|k| usize::try_from(k - 1).ok());
        let Some(&WrittenEntry::Component(x)) = at.and_then(|at| items.get(at)) else {
            return false;
        };
        let el = self.elem(t, x);
        if el.node == NodeId::NONE {
            return false;
        }
        let mut inside = d.children(el.node).to_vec();
        for name in ["x", "y", "z", "xs", "coords"] {
            if let Some(a) = d.attr_peek(el.node, name) {
                inside.extend(d.attr_children(a));
            }
        }
        while let Some(n) = inside.pop() {
            if n == m {
                return true;
            }
            if d.kind(n) == NodeKind::Element && !d.str(n).eq_ignore_ascii_case("label") {
                inside.extend(d.children(n));
            }
        }
        false
    }

    /// A path too deep that ends on a property after an entry, by a
    /// literal index, of a list of values written in place
    /// (`$nl[2].fixed`, `$nlFixed[1].anchor`, LISTS-1.4, #3508): an entry
    /// a reference among the list's content gives is that component, its
    /// property that one's, but for a hold flag (`fixed`, `fixLocation`)
    /// the list writes true, which fills in its entries'; an entry of the
    /// list's own text has the list's hold flags. None for anything else.
    fn walk_entry_prop(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<RefId> {
        let d = self.dast;
        let names = d.macro_path(m);
        let mut parts = d.macro_parts(m).rev();
        let (last_part, before) = (parts.next()?, parts.next()?);
        let name = d.strings.get(*names.last()?).trim();
        // An index, and then the property alone, after the list's name.
        if names.len() != 2
            || d.part_indices(last_part).next().is_some()
            || d.part_indices(before).count() != 1
        {
            return None;
        }
        let r = self
            .walk_ref_upto(ar, t, scope, m, Some(names.len() - 1))
            .ok()?;
        let mut plan = ar.refs[r.index()].clone();
        let ([only], None, Some(&Step::Elem(mut e))) =
            (&plan.entries[..], plan.then.as_ref(), plan.steps.last())
        else {
            return None;
        };
        if !matches!(
            plan.prop,
            Some(RefProp {
                sel: PropSel::At(PropAt::List),
                ..
            })
        ) || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let k = usize::try_from(only.index.constant_value()?)
            .ok()?
            .checked_sub(1)?;
        let mut rt = self.template_up(t, plan.hops);
        // An extend with no content of its own, which does not write the property,
        // has its source's entries (INHERITANCE-2.4, #4378).
        for _ in 0..8 {
            let row = &self.outlined(rt).elems[e.index()];
            let bare = row.node != NodeId::NONE
                && d.kind(row.node) == NodeKind::Element
                && crate::components::values::list::holds_sources(row.component_type)
                && d.attr_peek(row.node, name).is_none()
                && (d.children(row.node).iter())
                    .all(|&c| d.kind(c) == NodeKind::Text && d.str(c).trim().is_empty());
            // As written: read before the extends are planned too.
            let from = (bare.then(|| d.attr_peek(row.node, "extend")).flatten())
                .and_then(|a| <&[NodeId; 1]>::try_from(d.attr_children(a)).ok())
                .filter(|[n]| d.kind(*n) == NodeKind::Macro)
                .and_then(|&[n]| self.plan_ref_naming(ar, rt, row.name_scope, n).ok());
            let Some(from) = from else {
                break;
            };
            let from = &ar.refs[from.index()];
            let (None, [], None, Some(&Step::Elem(x))) =
                (from.prop, &from.entries[..], &from.then, from.steps.last())
            else {
                break;
            };
            let at = self.template_up(rt, from.hops);
            if !from.steps.iter().all(|s| matches!(s, Step::Elem(_)))
                || self.outlined(at).elems[x.index()].component_type != row.component_type
            {
                break;
            }
            plan.hops += from.hops;
            plan.steps = from.steps.clone();
            (rt, e) = (at, x);
        }
        (ar.refs[r.index()].hops, ar.refs[r.index()].steps) = (plan.hops, plan.steps.clone());
        let row = &self.outlined(rt).elems[e.index()];
        // Past the end, no entry to have it: a blank, and the error a value
        // past the end is.
        if self.past_written_text(row, &plan.entries)
            && RefProp::named(self.made_row_type(rt, e)?, name).is_some()
        {
            let plan = &mut ar.refs[r.index()];
            plan.node = m;
            plan.then = Some(ValueText {
                latex: false,
                boolean: false,
                number: false,
                hide: true,
                entry_hide: None,
                words: None,
                whether: None,
            });
            return Some(r);
        }
        // How an entry shows, where its list says: not its component's alone
        // to answer (LISTS-1.5), so its own row does (`Settled::entry_rows`).
        let mut settings = crate::document::DISPLAY_SETTINGS.iter();
        if settings.clone().any(|s| s.eq_ignore_ascii_case(name))
            && row.node != NodeId::NONE
            && settings.any(|s| d.attr_peek(row.node, s).is_some())
        {
            return None;
        }
        // A sort's or a shuffle's entry: its row, whose flags are the
        // operand's its order puts there (#4430, #2982).
        if row.component_type.resolve_prop("componentOrder").is_some() {
            if !["fixed", "fixLocation", "draggable", "styleNumber"]
                .iter()
                .any(|f| f.eq_ignore_ascii_case(name))
            {
                return None;
            }
            // Each of its own words is fixed as the sort is, whichever the
            // order puts there.
            if ["fixed", "fixLocation"]
                .iter()
                .any(|f| f.eq_ignore_ascii_case(name))
                && self.written_text_only(row)
            {
                let prop = RefProp::named(row.component_type, name)?;
                let plan = &mut ar.refs[r.index()];
                plan.entries.clear();
                plan.prop = Some(prop);
                plan.node = m;
                return Some(r);
            }
            // The rows' type is its operands', read as the build reads
            // the prop on a row, by its name.
            if !self.orders_single_operands(ar, rt, e) {
                return None;
            }
            let prop = RefProp::named(self.sorted_rows_type(ar, rt, e)?, name)?;
            let mut steps = plan.steps.clone();
            steps.push(Step::Item(
                Collection::Items,
                IndexPlan::constant(i64::try_from(k).ok()? + 1),
            ));
            return Some(ar.push_ref(RefPlan {
                then: None,
                hops: plan.hops,
                steps,
                prop: Some(prop),
                entries: Vec::new(),
                display: plan.display.clone(),
                node: m,
            }));
        }
        // An entry of a numeric operator's results (a `<cumulativeSum>`'s):
        // its row's prop the build makes, its operator's display settings
        // and style, fixed, anchored at the origin (#4176).
        let list_ty = row.component_type;
        if !crate::components::values::list::holds_sources(list_ty)
            && !list_ty.reads_literals_as_math()
            && row.extend.is_none()
            && !row.cloned
            && row.source() == NodeId::NONE
        {
            let made = crate::components::ListShape::new(list_ty, None).entry_row()?;
            let made = if list_ty.row_as_math(made) {
                Role::MathValue.ty()
            } else {
                made
            };
            let prop = RefProp::named(made, name)?;
            // A prop the build makes there, or its parts (an anchor's);
            // any other stays refused.
            let ports: Vec<usize> = match prop.sel.parts() {
                [] => vec![made.prop_index(name)?],
                parts => parts.iter().map(|&p| usize::from(p)).collect(),
            };
            if !ports
                .iter()
                .all(|&pi| made.made_row_prop(list_ty, pi).is_some())
            {
                return None;
            }
            let mut steps = plan.steps.clone();
            steps.push(Step::Item(
                Collection::Items,
                IndexPlan::constant(i64::try_from(k).ok()? + 1),
            ));
            return Some(ar.push_ref(RefPlan {
                then: None,
                hops: plan.hops,
                steps,
                prop: Some(prop),
                entries: Vec::new(),
                display: plan.display.clone(),
                node: m,
            }));
        }
        if row.extend.is_some()
            || row.cloned
            || row.node == NodeId::NONE
            || row.source() != NodeId::NONE
            || !crate::components::values::list::holds_sources(row.component_type)
        {
            return None;
        }
        let hold = ["fixed", "fixLocation"]
            .iter()
            .any(|h| h.eq_ignore_ascii_case(name));
        // What the list writes of a hold flag: literally true fills in its
        // entries'; anything else is not read here.
        let list_writes = match d.attr_peek(row.node, name) {
            None => Some(false),
            Some(a) => match self.attr_text(a) {
                Some(text)
                    if text.trim().is_empty() || text.trim().eq_ignore_ascii_case("true") =>
                {
                    Some(true)
                }
                Some(text) if text.trim().eq_ignore_ascii_case("false") => Some(false),
                _ => None,
            },
        };
        // The list's own prop, from the entry's plan.
        let list_prop = |ar: &mut Arenas| {
            let prop = RefProp::named(list_ty, name)?;
            let plan = &mut ar.refs[r.index()];
            plan.entries.clear();
            plan.prop = Some(prop);
            plan.node = m;
            Some(r)
        };
        // The pieces of its content in order, each one entry: a reference
        // to one component, or a word of its text.
        enum Piece {
            Ref(NodeId),
            Text,
            Written(NodeId),
        }
        let mut pieces = Vec::new();
        for &c in d.children(row.node) {
            match d.kind(c) {
                NodeKind::Text => {
                    let text = d.str(c);
                    if text.contains(['(', ')', '[', ']', '{', '}']) {
                        return None;
                    }
                    let words = text
                        .split(|ch: char| ch.is_whitespace() || ch == ',')
                        .filter(|w| !w.is_empty())
                        .count();
                    pieces.extend((0..words).map(|_| Piece::Text));
                }
                NodeKind::Macro => pieces.push(Piece::Ref(c)),
                // A value written as a component is one entry, read where
                // the path is walked in full.
                NodeKind::Element
                    if ["number", "math", "text", "boolean"]
                        .iter()
                        .any(|tag| d.str(c).eq_ignore_ascii_case(tag)) =>
                {
                    pieces.push(Piece::Written(c))
                }
                _ => return None,
            }
        }
        match pieces.get(k)? {
            // That component, where the list writes no hold of its own.
            &Piece::Written(c) => {
                if hold && list_writes? {
                    return list_prop(ar);
                }
                let x = self.elem_children(rt, e).into_iter();
                let mut x = x.filter(|x| self.outlined(rt).elems[x.index()].node == c);
                let x = x.next()?;
                let prop = RefProp::named(self.outlined(rt).elems[x.index()].component_type, name)?;
                let mut plan = plan.clone();
                plan.steps.push(Step::Elem(x));
                plan.entries.clear();
                plan.prop = Some(prop);
                plan.node = m;
                Some(ar.push_ref(plan))
            }
            Piece::Text if hold => list_prop(ar),
            // Of the row the list makes for it: where it is drawn, which
            // the list keeps where none of it is a reference (#4378).
            Piece::Text
                if ["anchor", "anchorX", "anchorY", "draggable"]
                    .iter()
                    .any(|a| a.eq_ignore_ascii_case(name))
                    && !pieces.iter().any(|p| matches!(p, Piece::Ref(_))) =>
            {
                let prop = RefProp::named(self.made_row_type(rt, e)?, name)?;
                let mut plan = plan.clone();
                plan.steps.push(Step::Item(
                    Collection::Items,
                    IndexPlan::constant(i64::try_from(k).ok()? + 1),
                ));
                plan.entries.clear();
                plan.prop = Some(prop);
                plan.node = m;
                Some(ar.push_ref(plan))
            }
            Piece::Text => None,
            Piece::Ref(_) if hold && list_writes? => list_prop(ar),
            &Piece::Ref(n) => {
                // Each piece before must be one entry: a reference to one
                // component that is no list.
                for piece in &pieces[..k] {
                    if let &Piece::Ref(b) = piece {
                        let q = self.plan_ref_naming(ar, rt, row.name_scope, b).ok()?;
                        self.one_component(ar, rt, q)?;
                    }
                }
                let q = self.plan_ref_naming(ar, rt, row.name_scope, n).ok()?;
                let ty = self.one_component(ar, rt, q)?;
                let prop = RefProp::named(ty, name)?;
                // A plan of its own: the content's is kept as walked.
                let mut plan = ar.refs[q.index()].clone();
                // Read from this reference's template.
                if plan.hops != 0 || rt != t {
                    return None;
                }
                plan.prop = Some(prop);
                plan.node = m;
                Some(ar.push_ref(plan))
            }
        }
    }

    /// The type of the rows of sort or shuffle `e` of template `t`: its
    /// operands' where one type of component, else its entries'.
    pub(crate) fn sorted_rows_type(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<ComponentType> {
        use crate::compile::api::ValueKind as K;
        use crate::components::EntryKind;
        let ty = self.outlined(t).elems[e.index()].component_type;
        // As the sort's mode decides its entries (`sort::mode_of`).
        let kind = match self
            .operands_type(ar, t, e)
            .and_then(|o| crate::components::PropType::Is(o).value_kind())
        {
            Some(K::Number) => EntryKind::Number,
            Some(K::Text) => EntryKind::Text,
            Some(K::Boolean) => EntryKind::Boolean,
            Some(K::Point) => EntryKind::Point,
            Some(K::Math) => EntryKind::Math,
            _ => return crate::components::ListShape::new(ty, None).entry_row(),
        };
        Some(crate::components::entry_row_type(kind))
    }

    /// Whether every operand written in sort or shuffle `e` of template
    /// `t` is one entry: a component written there or named whole, none a
    /// list, or an entry of a list by a literal index (`$l[1]`), as the
    /// build makes each row's flags its operand's (`operand_flags`).
    pub(crate) fn orders_single_operands(&self, ar: &mut Arenas, t: TemplateId, e: ElemId) -> bool {
        let row = self.outlined(t).elems[e.index()].clone();
        if row.node == NodeId::NONE || row.extend.is_some() || row.cloned {
            return false;
        }
        self.single_entries(ar, t, row.name_scope, row.node, 0)
    }

    /// Whether every child of `node`, written in template `t` in scope
    /// `scope`, is one entry: a component written there, none a list, a
    /// reference to an entry of a list by a literal index (`$l[1]`) or to
    /// one component, or a reference to a list whole whose own children
    /// are such entries (`$l2` of `<list>$l[1] $l[2]</list>`, #3844), as
    /// the build makes each row's flags its operand's (`operand_flags`).
    /// False where there are none.
    fn single_entries(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        node: NodeId,
        depth: usize,
    ) -> bool {
        let d = self.dast;
        if depth > 8 {
            return false;
        }
        let mut any = false;
        for &n in d.children(node) {
            let one = match d.kind(n) {
                NodeKind::Text if d.str(n).trim().is_empty() => continue,
                NodeKind::Element => ComponentType::from_tag(d.str(n)).is_some_and(|ty| {
                    ty.entry_row().is_none() && !ty.plays(Role::Group) && !ty.lists_items()
                }),
                NodeKind::Macro => {
                    let Ok(q) = self.plan_ref_naming(ar, t, scope, n) else {
                        return false;
                    };
                    let plan = &ar.refs[q.index()];
                    let entry = match (&plan.entries[..], plan.steps.last()) {
                        ([one], _) => {
                            plan.then.is_none()
                                && one.index.constant_value().is_some()
                                && matches!(
                                    plan.prop.as_ref().map(|rp| rp.sel),
                                    Some(PropSel::At(PropAt::List))
                                )
                        }
                        ([], Some(Step::Item(Collection::Items | Collection::ListPoints, ip))) => {
                            plan.prop.is_none() && ip.constant_value().is_some()
                        }
                        _ => false,
                    };
                    entry
                        || self.one_component(ar, t, q).is_some()
                        || self.lists_written(ar, t, q, depth)
                }
                _ => false,
            };
            if !one {
                return false;
            }
            any = true;
        }
        any
    }

    /// Whether plan `q` of template `t` names a list whole, in the same
    /// template, whose entries are components written in it or single
    /// entries its references name ([`Self::single_entries`]).
    fn lists_written(&self, ar: &mut Arenas, t: TemplateId, q: RefId, depth: usize) -> bool {
        let plan = &ar.refs[q.index()];
        let (None, [], None, Some(&Step::Elem(e))) =
            (&plan.prop, &plan.entries[..], &plan.then, plan.steps.last())
        else {
            return false;
        };
        if plan.hops != 0 || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return false;
        }
        let row = self.outlined(t).elems[e.index()].clone();
        if row.node == NodeId::NONE || row.extend.is_some() || row.cloned {
            return false;
        }
        let ty = row.component_type;
        (crate::components::values::list::holds_sources(ty)
            || crate::components::values::list::is_list(ty))
            && self.single_entries(ar, t, row.name_scope, row.node, depth + 1)
    }

    /// The one type of the operands written in sort or shuffle `e` of
    /// template `t`, components written there or named whole by
    /// references, none a list. None where they differ or are entries or
    /// values written as text.
    pub(crate) fn operands_type(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<ComponentType> {
        let d = self.dast;
        let row = self.outlined(t).elems[e.index()].clone();
        if row.node == NodeId::NONE || row.extend.is_some() || row.cloned {
            return None;
        }
        let mut ty = None;
        for &n in d.children(row.node) {
            let one = match d.kind(n) {
                NodeKind::Text if d.str(n).trim().is_empty() => continue,
                NodeKind::Element => ComponentType::from_tag(d.str(n))?,
                NodeKind::Macro => {
                    let q = self.plan_ref_naming(ar, t, row.name_scope, n).ok()?;
                    self.one_component(ar, t, q)?
                }
                _ => return None,
            };
            if ty.is_some_and(|ty| ty != one) {
                return None;
            }
            ty = Some(one);
        }
        ty
    }

    /// The type of the one component plan `q` of template `t` names whole,
    /// where that is no list, group or collection: one entry of a list.
    fn one_component(&self, ar: &Arenas, t: TemplateId, q: RefId) -> Option<ComponentType> {
        let plan = &ar.refs[q.index()];
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || plan.then.is_some()
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let ty = self.ref_type_of_plan(ar, t, q)?;
        (!(crate::components::values::list::holds_sources(ty)
            || ty.reads_literals_as_math()
            || ty.live_len().is_some()
            || ty.plays(Role::Group)
            || ty.lists_items()
            || ty.lists_entries()))
        .then_some(ty)
    }

    /// A path too deep that ends on a coordinate's name after an entry
    /// that is a math (`$b[1].x` of a list of maths), or after a math's
    /// `value` (`$m.value.x`): the entry of that value it names, as `$m.x`
    /// of a math is (NAMES-1.3, PROPERTIES-1.3, #4378); an error where the
    /// entry is written without it. None where the path before it is
    /// neither. Of the first `upto` names of the path, all with none.
    fn walk_entry_coordinate(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
        upto: Option<usize>,
    ) -> Option<Result<RefId>> {
        let d = self.dast;
        let names = d.macro_path(m);
        let names = &names[..upto.unwrap_or(names.len())];
        let (&name, before) = names.split_last()?;
        let k = named_entry(d.strings.get(name).trim())?;
        // The parts before it, an index somewhere among them.
        let parts: Vec<_> = d.macro_parts(m).take(names.len()).collect();
        let (&last, rest) = parts.split_last()?;
        let indexed = |part| d.part_indices(part).next().is_some();
        let of_value = before.len() > 1
            && matches!(
                d.strings.get(*before.last()?).trim(),
                "value" | "immediateValue"
            );
        if before.is_empty()
            || indexed(last)
            || !of_value && !rest.iter().any(|&part| indexed(part))
        {
            return None;
        }
        // An entry's `value` is the entry (`$l[2].value.x`).
        let value_of_entry = matches!(rest, [.., entry, value]
            if of_value && !indexed(*value) && indexed(*entry))
            && d.strings.get(*before.last()?).trim() == "value";
        let before = &before[..before.len() - usize::from(value_of_entry)];
        // A plan dropped reads nothing: it would be a use of what it names.
        let planned = ar.refs.len();
        let r = self
            .walk_ref_upto(ar, t, scope, m, Some(before.len()))
            .ok()?;
        let plan = &ar.refs[r.index()];
        // An entry of the component's own value: one of another property's
        // list (an eigenvalue) may be a number.
        let own = (plan.prop.as_ref()).is_some_and(|p| Some(p.sel) == p.of.default_sel());
        if !(own && !plan.entries.is_empty()
            || of_value && !value_of_entry && plan.entries.is_empty())
            || self.ref_value_kind(ar, t, r) != Some(ValueKind::Math)
        {
            ar.truncate_refs(planned);
            return None;
        }
        // What is written there, where the path is by names and literal
        // indices.
        let at: Option<Vec<usize>> = (plan.entries.iter())
            .map(|e| usize::try_from(e.index.constant_value()?).ok())
            .collect();
        if let (Some([first, inside @ ..]), [Step::Elem(e)]) = (at.as_deref(), &plan.steps[..])
            && let up = self.template_up(t, plan.hops)
            && let Some(n) = self.written_item_entries(ar, up, *e, *first, inside)
            && IndexPlan::constant(k).entry_in(n).is_none()
        {
            let before = d.macro_written(m);
            let before = before.rsplit_once('.').map_or("", |(b, _)| b);
            let error = Error::NoEntry {
                display: before.to_string(),
                entry: k,
                referent: format!("${before}"),
                has: crate::error::Holds::Entries(n),
            };
            if let Err(error) = self.at_reference(ar, m, Err(error)) {
                return Some(Err(error));
            }
        }
        // Of a math's `value` itself: as `$m.value[1]` is checked.
        let plan = &ar.refs[r.index()];
        if let (Some([]), [Step::Elem(e)]) = (at.as_deref(), &plan.steps[..])
            && let (up, e) = (self.template_up(t, plan.hops), *e)
            && let Some(n) = self.written_entries(ar, up, e)
        {
            let written = d.macro_written(m);
            let written = written.rsplit_once('.').map_or("", |(value, _)| value);
            let checked = self.entry_written(&IndexPlan::constant(k), n, up, e, written);
            if let Err(error) = self.unless_it_changes(ar, m, (up, e), checked) {
                return Some(Err(error));
            }
        }
        let plan = &mut ar.refs[r.index()];
        plan.entries.push(EntryIndex {
            index: IndexPlan::constant(k),
            width: EntryIndex::COORDINATE,
        });
        plan.node = m;
        Some(Ok(r))
    }

    /// A path too deep that ends on names of a math's or a number's
    /// own (`$Q.x.latex`, `$Q.x.latex.text`, `$Q.x.value`), a number's
    /// `number`, or a boolean's text (`$bl[3].text`, `$q[2].number`,
    /// #4378): the path before them, then
    /// its value's text or LaTeX (PROPERTIES-1.3, #4417). A point has no `latex` or `text` prop of its own: `$Q.latex`
    /// is its coordinates' (#2987). None where the path before them is no
    /// math, number or text, or a name after a text is no text's.
    fn walk_value_text(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<RefId> {
        let d = self.dast;
        let names = d.macro_path(m);
        let parts: Vec<_> = d.macro_parts(m).collect();
        let trailing = names
            .iter()
            .zip(&parts)
            .rev()
            .take_while(|&(&n, &part)| {
                d.part_indices(part).next().is_none()
                    && matches!(
                        d.strings.get(n).trim(),
                        "latex" | "text" | "value" | "number" | "math" | "isNumber"
                    )
            })
            .count();
        for k in 1..=trailing.min(names.len().saturating_sub(1)) {
            let upto = Some(names.len() - k);
            let walked = self.walk_ref_upto(ar, t, scope, m, upto).ok();
            let Some(r) = walked.or_else(|| {
                (self.walk_entry_coordinate(ar, t, scope, m, upto)).and_then(Result::ok)
            }) else {
                continue;
            };
            // The path before them names a prop, or is a point.
            let bare = ar.refs[r.index()].prop.is_none();
            // A prop that is a component whose prop of a name after it no
            // reference names: none is read (an atom's `orbitalDiagram`
            // has no `value`, orbitalDiagram.no-value, #5588).
            if let Some(rp) = &ar.refs[r.index()].prop
                && let Some(crate::components::PropType::Is(of)) = rp.of.prop_type(&rp.name())
                && names[names.len() - k..].iter().any(|&n| {
                    of.prop_index(d.strings.get(n).trim())
                        .is_some_and(|i| of.prop_defs()[i].unnamed)
                })
            {
                return None;
            }
            if bare && k != names.len() - 1 {
                return None;
            }
            if let [name] = names[names.len() - k..]
                && let name @ ("text" | "latex") = d.strings.get(name).trim()
                && let Some(of) = self.text_of_referenced_entry(ar, t, r, name)
            {
                ar.refs[of.index()].node = m;
                return Some(of);
            }
            let own = self.text_of_math_value(ar, r, &names[names.len() - k..]);
            if let Some((of, sel, as_is)) = own {
                let plan = &mut ar.refs[r.index()];
                plan.prop = Some(RefProp::of(of, sel));
                if as_is {
                    plan.node = m;
                    return Some(r);
                }
            }
            let kind = self
                .ref_value_kind(ar, t, r)
                .or_else(|| self.literal_entry_kind(ar, t, r))?;
            if bare {
                // A point named directly: its default prop, its
                // coordinates; or an item of a repeat over a list of
                // values, the value it is (#4378).
                let plan = &ar.refs[r.index()];
                let Some(Step::Elem(e)) = plan.steps.last() else {
                    return None;
                };
                if !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
                    return None;
                }
                let ty = self.elem(self.template_up(t, plan.hops), *e).component_type;
                let item = [Role::Value, Role::MathValue].iter().any(|&r| ty.plays(r));
                // Its text and LaTeX would round by none of its entry's
                // display settings, so they stay refused.
                let rounds = names[names.len() - k..]
                    .iter()
                    .any(|&n| matches!(d.strings.get(n).trim(), "text" | "latex"));
                if kind != ValueKind::Point && (!item || rounds) {
                    return None;
                }
                let prop = RefProp::named(ty, ty.def().default_prop?)?;
                ar.refs[r.index()].prop = Some(prop);
            }
            let of_text = match kind {
                // A point's coordinates are the tuple of them.
                ValueKind::Math | ValueKind::Number | ValueKind::Point | ValueKind::Boolean => {
                    false
                }
                ValueKind::Text => true,
                _ => return None,
            };
            let boolean = kind == ValueKind::Boolean;
            let as_text = |latex| ValueText {
                latex,
                boolean,
                number: false,
                hide: false,
                entry_hide: None,
                words: None,
                whether: None,
            };
            let mut text = of_text.then_some(as_text(false));
            for &n in &names[names.len() - k..] {
                match (d.strings.get(n).trim(), text) {
                    // A math's or a number's value is itself; a text's
                    // value or text is itself.
                    ("value", _) | ("text", Some(_)) => {}
                    // A number's number is itself (#4378).
                    // So is its math, which shows it as it does.
                    ("number" | "math", None) if kind == ValueKind::Number => {}
                    // A math's number, as a math.
                    ("number", None) if kind == ValueKind::Math => {
                        text = Some(ValueText {
                            latex: false,
                            boolean: false,
                            number: true,
                            hide: false,
                            entry_hide: None,
                            words: None,
                            whether: None,
                        })
                    }
                    // Whether a math or a number is one, last (#4176).
                    ("isNumber", None)
                        if matches!(kind, ValueKind::Math | ValueKind::Number)
                            && Some(&n) == names.last() =>
                    {
                        text = Some(ValueText {
                            whether: Some(Whether::Number),
                            ..as_text(false)
                        })
                    }
                    // A boolean has no LaTeX (#4378).
                    ("latex", None) if !boolean => text = Some(as_text(true)),
                    ("text", None) => text = Some(as_text(false)),
                    // A text has no LaTeX.
                    _ => return None,
                }
            }
            let plan = &mut ar.refs[r.index()];
            plan.node = m;
            // Read as it is where the path before them is a text.
            plan.then = text.filter(|_| !of_text);
            return Some(r);
        }
        None
    }

    /// What `names`, `text` or `latex` after the `value` that `r` names, are
    /// of, where that value holds math, which its number doesn't
    /// (`$m.value.text`): the component's own text or LaTeX (`true`), shown
    /// by its settings, or, for an input, whose own is what was typed, its
    /// expression, whose text or LaTeX they are.
    fn text_of_math_value(
        &self,
        ar: &Arenas,
        r: RefId,
        names: &[StrId],
    ) -> Option<(ComponentType, PropSel, bool)> {
        let plan = &ar.refs[r.index()];
        let rp = plan.prop.as_ref()?;
        if !plan.entries.is_empty() || rp.name() != "value" {
            return None;
        }
        let expr = rp.of.resolve_prop("expr")?;
        let after: Vec<&str> = (names.iter())
            .map(|&n| self.dast.strings.get(n).trim())
            .filter(|&n| n != "value")
            .collect();
        let own = match after[..] {
            ["text"] | ["text", "text"] => "text",
            ["latex"] | ["latex", "text"] => "latex",
            _ => return None,
        };
        let shown = (rp.of.response().is_none())
            .then(|| rp.of.resolve_prop(own))
            .flatten();
        Some(match shown {
            Some(sel) => (rp.of, sel, true),
            None => (rp.of, expr, false),
        })
    }

    fn walk_ref_upto(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
        upto: Option<usize>,
    ) -> Result<RefId> {
        self.walk_ref_from(ar, t, scope, m, upto, None)
    }

    /// The property the name at place `i` of reference `m` reads of element
    /// `x` of template `t`, as `$x.prop` written there would: what `$cc.x`
    /// reads in a branch whose one component is `x` (#4514).
    pub(in crate::compile) fn plan_prop_of(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        x: ElemId,
        m: NodeId,
        i: usize,
    ) -> Result<RefId> {
        self.walk_ref_from(ar, t, ROOT_SCOPE, m, Some(i + 1), Some((x, i - 1)))
    }

    /// Reference `m` from the element its name at place `i` stands for in
    /// template `t`, `x`, the index after that name included.
    pub(in crate::compile) fn plan_from(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        x: ElemId,
        m: NodeId,
        i: usize,
    ) -> Result<RefId> {
        self.walk_ref_from(ar, t, ROOT_SCOPE, m, None, Some((x, i)))
    }

    /// [`Self::plan_from`] of its names before place `upto` alone.
    pub(in crate::compile) fn plan_part_from(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        x: ElemId,
        m: NodeId,
        i: usize,
        upto: usize,
    ) -> Result<RefId> {
        self.walk_ref_from(ar, t, ROOT_SCOPE, m, Some(upto), Some((x, i)))
    }

    /// The entry reference `m` reads a property of, through the component
    /// made for that entry ([`Settled::entry_rows`], #4378).
    fn entry_read_of(&self, t: TemplateId, scope: ElemId, m: NodeId) -> Option<RefId> {
        let (x, _) = self.settled.entry_rows.get(&(t, scope, m))?;
        self.elem(t, *x).extend
    }

    /// Reference `m` up to its first `upto` names.
    pub(in crate::compile) fn plan_names(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
        upto: usize,
    ) -> Result<RefId> {
        self.walk_ref_upto(ar, t, scope, m, Some(upto))
    }

    /// Walk the path of reference `m` up to name `upto`. `from`, when
    /// given, is the element the name at that place stands for, with no
    /// index after it: the walk starts there.
    fn walk_ref_from(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
        upto: Option<usize>,
        from: Option<(ElemId, usize)>,
    ) -> Result<RefId> {
        let _s = crate::trace::tally("plan ref");
        let d = self.dast;
        let g = crate::trace::tally("parts");
        let display = Written(d, m);
        let names = d.macro_path(m);
        let first = from.map_or(0, |(_, i)| i);
        let names = &names[first..upto.unwrap_or(names.len())];
        let parts: Vec<_> = d.macro_parts(m).skip(first).take(names.len()).collect();
        drop(g);
        let g = crate::trace::tally("lookup");
        // The document the reference is written in (NAMES-1.6).
        let doc = if d.has_source_docs() {
            d.source_doc(m)
        } else {
            0
        };
        let own_child = match from {
            Some((x, _)) => Some(x),
            None => self.owners_child(ar, t, scope, m, names[0]),
        };
        let mut through = None;
        let (hops, e0) = match own_child {
            Some(x) => (0, x),
            None => {
                let found = self.lookup_in_doc(t, scope, names[0], doc, m)?;
                through = self.name_in_source_iteration(ar, t, scope, m, names[0], found)?;
                match &through {
                    Some((hops, _, _, x)) => (*hops, *x),
                    None => found.ok_or_else(|| self.unknown_name(m, names[0]))?,
                }
            }
        };
        // Written in the content of a copy written in the source, beside
        // the clones the copy holds, a reference doesn't see them: it
        // looks from outside the copy (NAMES-1.4).
        let (hops, e0) = {
            let els = &self.outlined(t).elems;
            let written = |x: ElemId| {
                let el = &els[x.index()];
                el.node != NodeId::NONE && el.source() == NodeId::NONE && !el.cloned
            };
            if hops == 0
                && own_child.is_none()
                && through.is_none()
                && !self.settled.attr_owner.contains_key(&m)
                && scope != ROOT_SCOPE
                && written(scope)
                && els[e0.index()].cloned
                && els[e0.index()].node == NodeId::NONE
                && self.names().id_of(d, names[0]).is_some_and(
                    |id| matches!(self.names().at_id(t, scope, id), NameHit::One(x) if x == e0),
                )
            {
                self.lookup_in_doc(t, els[scope.index()].name_scope, names[0], doc, m)?
                    .ok_or_else(|| Error::UnknownName(d.strings.get(names[0]).into()))?
            } else {
                (hops, e0)
            }
        };
        let mut cur_t = match &through {
            Some((_, _, it, _)) => *it,
            None => self.template_up(t, hops),
        };
        // A case's name alone names nothing: it is no component
        // (REFERENCES-1.9), whatever it tells about its condition.
        if names.len() == 1
            && self.outlined(cur_t).elems[e0.index()]
                .component_type
                .plays(Role::CaseCondition)
        {
            return Err(Error::UnknownName(d.strings.get(names[0]).into()));
        }
        drop(g);
        let path = crate::trace::tally("path");
        // Most paths are one step: no room for more is reserved.
        let mut steps = match through {
            Some((_, mut steps, ..)) => {
                steps.push(Step::Elem(e0));
                steps
            }
            None => vec![Step::Elem(e0)],
        };
        let mut at = At::Elem(e0);
        // A name after an item that is a record (`$d.P`) names that
        // component of the iteration the item stands for (CHOICES-1.5).
        // The list of components a literal index last picked an item of,
        // and that item: what props the item has is the list's type's
        // (#4719).
        let mut item_of: Option<(TemplateId, ElemId, ElemId)> = None;
        let mut hops = hops;
        if e0 == ElemId::new(0)
            && let Some(record) = self.settled.records.get(&cur_t)
        {
            // Read whole it is the iteration's components, as `$t[k]` is;
            // an index into it isn't read yet.
            if d.part_indices(parts[0]).next().is_some() {
                return Err(Error::Unsupported(format!(
                    "'${display}' reads whole an item that holds several components; name one, as $d.P"
                )));
            }
            steps = record.steps.iter().map(|s| s.shifted(hops)).collect();
            hops += record.hops;
            cur_t = record.body;
            at = At::Iteration;
        }
        // A name after an item of several references that hold several
        // components each (`$d.P`): every kind of item must declare it,
        // with one type (CHOICES-1.5); reading it is not done yet.
        if e0 == ElemId::new(0)
            && matches!(at, At::Elem(_))
            && let Some(set) = self.settled.record_sets.get(&cur_t)
        {
            if parts.len() == 1 || d.part_indices(parts[0]).next().is_some() {
                return Err(Error::Unsupported(format!(
                    "'${display}' reads whole an item that holds several components; name one, as $d.P"
                )));
            }
            let name = d.strings.get(names[1]).trim();
            let mut first: Option<ComponentType> = None;
            for (k, &(st, se)) in set.sources.iter().enumerate() {
                let Some(x) = self.child_named(st, se, names[1])? else {
                    return Err(Error::NameMissingInBranch {
                        written: format!("${display}").into(),
                        choice: "the items of <repeat for>".into(),
                        name: name.into(),
                        reason: format!(
                            "the items of reference {} of the `<repeat>`'s `for` have no `{name}`, so what it names would change with the item. Give each one, or use a name every item has.",
                            k + 1
                        ).into(),
                        mark: m,
                        args: Box::new(vec![
                            ("reference", format!("${display}")),
                            ("name", name.to_string()),
                            ("kind", "name".to_string()),
                            ("branch", "someItem".to_string()),
                            ("hasName", "other".to_string()),
                            ("container", "repeat".to_string()),
                        ]),
                    });
                };
                let ty = self.outlined(st).elems[x.index()].component_type;
                match first {
                    None => first = Some(ty),
                    Some(f) if f != ty => {
                        return Err(Error::NameTypeChangesWithBranch {
                            args: Box::new(crate::diagnostics::type_change_args(
                                &format!("${display}"),
                                name,
                                "item",
                                "<repeat>",
                                ("tags", "firstType", f.tag(), "secondType", ty.tag()),
                            )),
                            written: format!("${display}").into(),
                            choice: "the items of <repeat for>".into(),
                            name: name.into(),
                            reason: format!(
                                "`{name}` is a `<{}>` in the items of one reference of the `<repeat>`'s `for` and a `<{}>` in another's, so its type would change with the item. Use the same type, or different names.",
                                f.tag(),
                                ty.tag(),
                            ).into(),
                            mark: m,
                        });
                    }
                    Some(_) => {}
                }
            }
            return Err(Error::Unsupported(format!(
                "'${display}': a name after an item of several references, each holding several components, is not read yet"
            )));
        }
        let mut prop = None;
        let mut entries: Vec<EntryIndex> = Vec::new();
        // Whether the prop is an entry a math holds (`$m[2]`), which a
        // further index reads inside.
        let mut held_entry = false;
        // Whether an index took a coordinate of an entry of a list of points.
        let mut point_entry = false;
        // Past an interface name only props follow, and names inside it,
        // which lengthen its path (`$cc.h.P`).
        let mut after_iface = false;
        // A field of an answer's responses written with an index
        // (`$a.submittedResponses.r[2].mi`): the answer it is of, whether
        // it reads the submitted copy, and the length of the path to the
        // answer; the path after it is walked as a reference from the
        // answer is, and its input's response read at the end (ANSWERS-1.2).
        let mut responses_from: Option<(TemplateId, ElemId, bool, usize)> = None;
        // `$x` naming a component inside a choice's branches, which the
        // name table registers at the choice (CHOICES-1.5): `$cc.x`.
        // An index in its first part reads into what it stands for.
        let mut bare_index = false;
        // How many of the names are read already.
        let mut read = 0;
        // `$x[1]` of a collection every case names.
        if from.is_none()
            && let Body::Choice(cid) = self.outlined(cur_t).elems[e0.index()].body
            && self.choice(cid).reactive
            && d.part_indices(parts[0]).next().is_some()
            && let el = self.outlined(cur_t).elems[e0.index()].name
            && (el == StrId::NONE || self.names().id_of(d, el) != self.names().id_of(d, names[0]))
            && let Ok((step, ..)) = self.iface_step(cid, d.strings.get(names[0]), display)
        {
            steps.push(step);
            if let Some(p) = self.index_each_case(ar, t, scope, hops, &steps, m, first, display)? {
                return Ok(p);
            }
            steps.pop();
        }
        // One to what a case holds, by the name made for it, names a
        // conditional there itself, not a name in its cases.
        let whole = self.dast.case_lists().is_some_and(|c| c.reads_whole(m));
        let bare = (from.is_none() || ar.from_inside) && !whole;
        if bare && let Some((b, x, n)) = self.bare_inner(cur_t, e0, names, &parts, &mut steps) {
            cur_t = b;
            at = At::Elem(x);
            after_iface = true;
            read = n;
        } else if bare
            && let Some((tpl, x)) =
                self.bare_iface(ar, cur_t, e0, m, names, &parts, &display, &mut steps)?
        {
            cur_t = tpl;
            at = At::Elem(x);
            after_iface = true;
            bare_index = d.part_indices(parts[0]).next().is_some();
        }
        // Whether the last interface step is through a select of one option.
        let mut iface_single = false;
        'parts: for (i, &part) in parts.iter().enumerate() {
            // The element the walk starts at is what the first name and any
            // index after it stand for.
            if i == 0 && from.is_some() && ar.index_given.is_none() || i < read {
                continue;
            }
            // An index after an interface name: read by the index loop.
            let mut index_after_iface = i == 0 && bare_index;
            // An element outlined as a box (an earlier compile's, or one
            // outlining could not read) has no props, children or items: a
            // path through it ends at it, and reads as undefined when built
            // (ADR 0027). A box made in place keeps what outlining made of
            // it, so the path goes on, the same in every stage and order
            // (ADR 0031), and the build reads what is under a box as
            // undefined.
            if let At::Elem(e) = at
                && (self.outlined(cur_t).elems[e.index()]
                    .component_type
                    .plays(Role::Refused)
                    || self.select_of_nothing(ar, cur_t, e))
            {
                break;
            }
            // A group holding only a reference stands for what it names
            // (LISTS-2.4, #3853): an index, or a name the group has no
            // prop of (`$g.numItems`, `$g[1]`, `$g.P.x`), reads there.
            if let At::Elem(e) = at
                && !after_iface
                && prop.is_none()
                && (if i == 0 {
                    d.part_indices(part).next().is_some()
                } else {
                    let ty = self.outlined(cur_t).elems[e.index()].component_type;
                    ar.prop_sel(d, ty, names[i]).is_none()
                })
                && let Some(x) = self.through_group_of_one_ref(ar, cur_t, e, &mut steps)?
            {
                at = x;
                // To a select with no options, in error.
                if let At::Elem(x) = x
                    && self.select_of_nothing(ar, cur_t, x)
                {
                    break;
                }
            }
            // `$l[k].value[j]`: an entry's value is the entry, so the
            // indices after it index inside the entry, as `$l[k][j]`
            // (LISTS-2.3, #4378).
            let entry_value = i > 0
                && d.strings.get(names[i]).trim() == "value"
                && d.part_indices(part).next().is_some()
                && !entries.is_empty()
                && matches!(
                    prop,
                    Some(RefProp {
                        sel: PropSel::At(PropAt::List),
                        ..
                    })
                );
            if i > 0 && !entry_value {
                let name = d.strings.get(names[i]);
                // `$s[k].x` of a sort of points: the point's coordinate
                // (LISTS-2.3, #4313).
                if let Some(RefProp {
                    sel: PropSel::At(PropAt::List),
                    ..
                }) = prop
                    && entries.last().is_some_and(|x| x.width == 2)
                    && let Some(j) = point_coord(name)
                    && i + 1 == parts.len()
                {
                    entries.push(EntryIndex {
                        index: IndexPlan::constant(j),
                        width: 1,
                    });
                    break;
                }
                // `$r[1].fixed`, `$s[1].numItems`: after an index, a name
                // that names nothing there is a property of the item, when
                // the item is one component (LISTS-2.3).
                match at {
                    At::Iteration
                        if self.child_named(cur_t, ROOT_SCOPE, names[i])?.is_none()
                            && let Some(x) = self.one_elem(cur_t)
                            && (names_prop(
                                self.outlined(cur_t).elems[x.index()].component_type,
                                name,
                            ) || name.trim() == "value"
                                && self.item_itself(cur_t).is_some()
                                // A conditional or a select, read after as
                                // one written there is (#4514).
                                || matches!(
                                    self.outlined(cur_t).elems[x.index()].body,
                                    Body::Choice(_)
                                )) =>
                    {
                        steps.push(Step::Elem(x));
                        at = At::Elem(x);
                    }
                    // `$r[1].hide` of an iteration of several is its own,
                    // which nothing sets: a component's that writes none,
                    // there where the iteration is (LISTS-2.4).
                    At::Iteration
                        if name.trim() == "hide"
                            && self.child_named(cur_t, ROOT_SCOPE, names[i])?.is_none()
                            && let Some(x) = self.unhidden_component(cur_t) =>
                    {
                        steps.push(Step::Elem(x));
                        at = At::Elem(x);
                    }
                    At::SelectPick(cid)
                        if self.iface_step(cid, name, display).is_err()
                            && let def = self.choice(cid)
                            && !def.branches.is_empty()
                            && def.branches.iter().all(|&b| self.one_elem(b).is_some())
                            && self
                                .branches_type(&def.branches)
                                // Read through the choice's interface, which
                                // carries only a type it can copy.
                                .is_some_and(|ty| {
                                    names_prop(ty, name) && ty.copyable() && !ty.symbolic()
                                }) =>
                    {
                        let b = def.branches[0];
                        let x = self.one_elem(b).expect("each option holds one");
                        steps.push(Step::Iface(cid, Box::new([])));
                        cur_t = b;
                        at = At::Elem(x);
                        after_iface = true;
                    }
                    _ => {}
                }
                // `$g.v` of `<group extend="$r[2]" name="g"/>`: a name the
                // copy has no component or prop of is the iteration's, its
                // value or index (REFERENCES-1.10, #3811).
                if let At::Elem(e) = at
                    && !after_iface
                    && let Some((it, iter_steps)) =
                        self.iteration_extended(ar, cur_t, e, names[i], &steps)?
                {
                    // The extend's steps are read from the group's
                    // template, `hops` up from where this is written: its
                    // iteration positions and index cells are as many
                    // levels further (the nightly input of 12-29).
                    steps = iter_steps
                        .iter()
                        .map(|s| shift_cells(ar, &s.shifted(hops), hops))
                        .collect();
                    cur_t = it;
                    at = At::Iteration;
                }
                // What follows an element's name is read from its type,
                // body or children, as outlining made them.
                if let At::Elem(e) = at
                    && !after_iface
                {
                    self.outlined_elem(cur_t, e)?;
                }
                // An answer's responses, reached by name (ANSWERS-1.2).
                if let At::Elem(e) = at
                    && !after_iface
                    && let Some(record) = response_names(name)
                    && self.outlined(cur_t).elems[e.index()]
                        .component_type
                        .def()
                        .machinery
                        == Some(Machinery::Answer)
                {
                    // `$a.submittedResponse[2]`: an entry of the one
                    // response, a list held as one math (#3668), read
                    // inside its handle as a math's entry is.
                    if !record.0 && i + 1 == parts.len() && d.part_indices(part).next().is_some() {
                        // A choice input that selects several: the text of
                        // the choice at that place, live or as submitted
                        // (#4551), the answer's own.
                        let several = self.records_list(ar, cur_t, e);
                        let (x, sel) = if several {
                            let ty = self.outlined(cur_t).elems[e.index()].component_type;
                            (
                                e,
                                ty.resolve_prop("response").expect("an answer's response"),
                            )
                        } else {
                            self.response_at(ar, cur_t, e, record, &[], display)?
                        };
                        if x != e {
                            steps.push(Step::Elem(x));
                        }
                        let x_ty = self.outlined(cur_t).elems[x.index()].component_type;
                        let several_seq = several
                            .then(|| {
                                x_ty.shape().sequence_position(if record.1 {
                                    "submittedTexts"
                                } else {
                                    "responseTexts"
                                })
                            })
                            .flatten();
                        // A list of texts: its entries, one cell each, live
                        // or as submitted (#3668).
                        let entry_seq = self
                            .settled
                            .entry_responses
                            .get(&(cur_t, x))
                            .and_then(|items| {
                                // Of booleans, the boolean entries.
                                let booleans = items.first().is_some_and(|&q| {
                                    self.ref_value_kind(ar, cur_t, q) == Some(ValueKind::Boolean)
                                });
                                let name = match (booleans, record.1) {
                                    (false, true) => "submittedEntries",
                                    (false, false) => "responseEntries",
                                    (true, true) => "submittedFlags",
                                    (true, false) => "responseFlags",
                                };
                                x_ty.shape().sequence_position(name)
                            })
                            .or(several_seq);
                        // A text has no entries, and an entry's entry is
                        // none: an error at the reference (NAMES-1.3).
                        let textual = entry_seq.is_none() && self.response_is_text(ar, cur_t, e, x);
                        if textual || d.part_indices(part).count() > 1 {
                            return Err(Error::NotIndexable(display.to_string()));
                        }
                        let (sel, width) = match entry_seq {
                            Some(s) => (PropSel::At(PropAt::Sequence(s)), 1),
                            None => (sel, EntryIndex::IN_HANDLE),
                        };
                        prop = Some(RefProp::of(x_ty, sel));
                        for expr in d.part_indices(part) {
                            let index = self.plan_entry_index(ar, t, scope, expr, display)?;
                            entries.push(EntryIndex { index, width });
                        }
                        at = At::Elem(x);
                        break;
                    }
                    if d.part_indices(part).next().is_some() {
                        return Err(Error::ResponsesByIndex {
                            path: display.to_string(),
                            record: name.to_string(),
                        });
                    }
                    // A field is the path to the input, every name after
                    // the record (`.sec1.m`), with no index.
                    let field: &[StrId] = if record.0 { &names[i + 1..] } else { &[] };
                    if !record.0 && i + 1 != parts.len() {
                        return Err(Error::PathTooDeep(display.to_string()));
                    }
                    if record.0
                        && parts[i + 1..]
                            .iter()
                            .any(|&p| d.part_indices(p).next().is_some())
                    {
                        // `$a.currentResponses.mi[2]`: an entry of a value
                        // it records from outside it
                        // (`<considerAsResponses>$mi`), the field the
                        // reference written there (#3706), read inside its
                        // handle. A text has no entries.
                        let (&last, before) = parts.split_last().expect("a part after the record");
                        if before[i + 1..]
                            .iter()
                            .all(|&p| d.part_indices(p).next().is_none())
                            && let Ok((x, sel)) =
                                self.response_at(ar, cur_t, e, record, &names[i + 1..], display)
                            && x != e
                            && self.records_outside(cur_t, e, x)
                        {
                            if d.part_indices(last).count() > 1 {
                                return Err(Error::NotIndexable(display.to_string()));
                            }
                            let index = d.part_indices(last).next().expect("an index");
                            let index = self.plan_entry_index(ar, t, scope, index, display)?;
                            // The input it records, of one value.
                            let one = self
                                .settled
                                .value_responses
                                .get(&(cur_t, e))
                                .into_iter()
                                .flatten()
                                .find(|&&(_, r)| r == x)
                                .and_then(|&(p, _)| self.static_target(ar, cur_t, p))
                                .or_else(|| {
                                    let made = self.settled.answer_responses.get(&(cur_t, e))?;
                                    let &((hops, i), _) = made.iter().find(|(_, r)| *r == x)?;
                                    Some((self.template_up(cur_t, hops), i))
                                })
                                .is_some_and(|(it, i)| self.holds_one_entry(ar, it, i));
                            if one || index.constant_value().is_some_and(|k| k < 1) {
                                return Err(Error::NoResponse(display.to_string()));
                            }
                            if self.response_is_text(ar, cur_t, e, x) {
                                // A choice input selecting several, live: the
                                // text of the choice it selects at that
                                // place, read from the input (#3706).
                                let Some((ty, path, vsel)) = (!record.1)
                                    .then(|| self.several_choices_named(ar, cur_t, e, x))
                                    .flatten()
                                    .filter(|_| steps.iter().all(|s| matches!(s, Step::Elem(_))))
                                else {
                                    return Err(Error::NoResponse(display.to_string()));
                                };
                                steps = path;
                                prop = Some(RefProp::of(ty, vsel));
                                entries.push(EntryIndex { index, width: 1 });
                                at = At::Elem(match steps.last() {
                                    Some(&Step::Elem(c)) => c,
                                    _ => unreachable!("a path of elements"),
                                });
                                break;
                            }
                            steps.push(Step::Elem(x));
                            let x_ty = self.outlined(cur_t).elems[x.index()].component_type;
                            prop = Some(RefProp::of(x_ty, sel));
                            entries.push(EntryIndex {
                                index,
                                width: EntryIndex::IN_HANDLE,
                            });
                            at = At::Elem(x);
                            break;
                        }
                        // Its responses not yet made: planned again once
                        // they are, as `response_at` says.
                        if !self.settled.answers_outlined {
                            return Err(Error::NoResponse(display.to_string()));
                        }
                        // One the answer reads from outside it, by its path
                        // (`$r[1].mi`, ANSWERS-2.1).
                        if let Some(x) = self.response_by_path(ar, (cur_t, e), m, i + 1) {
                            let ty = self.outlined(cur_t).elems[x.index()].component_type;
                            let name = if record.1 { "submitted" } else { "response" };
                            let sel = ty
                                .resolve_prop(name)
                                .ok_or_else(|| Error::NoResponse(display.to_string()))?;
                            steps.push(Step::Elem(x));
                            at = At::Elem(x);
                            prop = Some(RefProp::of(ty, sel));
                            break;
                        }
                        responses_from = Some((cur_t, e, record.1, steps.len()));
                        continue;
                    }
                    let (x, sel) = self.response_at(ar, cur_t, e, record, field, display)?;
                    // What a line response is now, the line itself, so a line
                    // can be made from it (TYPES-2.1, #4481).
                    if !record.1
                        && x != e
                        && let Some((p, _)) = self.object_response(ar, cur_t, x)
                        && ar.refs[p.index()].hops == 0
                        && steps.iter().all(|s| matches!(s, Step::Elem(_)))
                        && let Some(&Step::Elem(line)) = ar.refs[p.index()].steps.last()
                    {
                        steps = ar.refs[p.index()].steps.clone();
                        at = At::Elem(line);
                        break;
                    }
                    if x != e {
                        steps.push(Step::Elem(x));
                    }
                    at = At::Elem(x);
                    prop = Some(RefProp::of(
                        self.outlined(cur_t).elems[x.index()].component_type,
                        sel,
                    ));
                    break;
                }
                // A spreadsheet's cells by address (ADR 0134): `$s.cellB3`,
                // `$s.cells[3][2]`, `$s.rows[3][2]`, `$s.columns[2][3]`,
                // `$s.row3[2]`, `$s.columnB[3]`: the place of its grid at that
                // row and column, read as a cell.
                if let At::Elem(e) = at
                    && !after_iface
                    && let sheet_ty = self.outlined(cur_t).elems[e.index()].component_type
                    && let Some(sheet) =
                        crate::components::containers::spreadsheet::placement::Sheet::of(sheet_ty)
                    && sheet_ty.prop_index(name).is_none()
                    && let Some((address, read_as)) = GridAddress::of(name)
                        .map(|a| (a, None))
                        .or_else(|| GridAddress::read_as(name).map(|(a, r)| (a, Some(r))))
                {
                    let mut indices = Vec::new();
                    for expr in d.part_indices(part) {
                        indices.push(self.plan_index(ar, t, scope, expr, display)?);
                    }
                    let unindexed = indices.is_empty();
                    // A whole row or column an index names (`$s.rows[$n]`,
                    // #3367), where a copy reads it as cells: the reference
                    // ends at that index of the grid.
                    let line = (indices.len() == 1
                        && matches!(address, GridAddress::Rows | GridAddress::Columns)
                        && (read_as != Some(ReadAs::Point) && ar.whole_grid
                            || read_as == Some(ReadAs::Point) && ar.whole_points)
                        && i + 1 == parts.len())
                    .then(|| indices[0].clone());
                    let placed = address.place(indices);
                    // A whole row, column, range or grid, where a copy
                    // reads it as cells: the reference ends at the grid,
                    // and the copy reads the address from it.
                    let whole = placed.is_none()
                        && (read_as != Some(ReadAs::Point) && ar.whole_grid
                            || read_as == Some(ReadAs::Point) && ar.whole_points)
                        && (unindexed || line.is_some())
                        && i + 1 == parts.len();
                    if placed.is_none() && !whole {
                        return Err(Error::UnsupportedFor {
                            reason: "cells",
                            message: format!(
                                "'${display}': a spreadsheet's whole row, column or range"
                            ),
                        });
                    }
                    // Its grid, or its referent's for a linked extend, which
                    // is the spreadsheet again (REFERENCES-1.9).
                    let grid_of = |x: ElemId| {
                        self.outlined(cur_t).elems[x.index()]
                            .children
                            .iter()
                            .find_map(|c| match c {
                                Child::Elem(k)
                                    if self.outlined(cur_t).elems[k.index()].component_type
                                        == sheet.grid =>
                                {
                                    Some(*k)
                                }
                                _ => None,
                            })
                    };
                    let mut grid = grid_of(e);
                    let mut sheet_e = e;
                    for _ in 0..16 {
                        if grid.is_some() {
                            break;
                        }
                        let el = &self.outlined(cur_t).elems[sheet_e.index()];
                        let Some(p) = el
                            .extend
                            .filter(|_| el.copy == crate::dast::CopyKind::Extend)
                        else {
                            break;
                        };
                        match self.static_target(ar, t, p) {
                            Some((rt, re)) if rt == cur_t => {
                                sheet_e = re;
                                grid = grid_of(re);
                            }
                            _ => break,
                        }
                    }
                    let grid = grid.ok_or_else(|| {
                        Error::NoGridYet(format!(
                            "'${display}': a cell of a spreadsheet whose grid isn't known where it is written"
                        ))
                    })?;
                    if whole {
                        steps.push(Step::Elem(grid));
                        at = At::Elem(grid);
                        if let Some(line) = line {
                            steps.push(Step::Iter(line));
                        }
                        break;
                    }
                    let (row, col) = placed.expect("a place");
                    let Body::Repeat { template: rows } =
                        self.outlined(cur_t).elems[grid.index()].body
                    else {
                        return Err(Error::Internal("a spreadsheet's grid is a repeat".into()));
                    };
                    let item = ElemId::from_index(0);
                    let Body::Repeat { template: cols } =
                        self.outlined(rows).elems[item.index()].body
                    else {
                        return Err(Error::Internal("a spreadsheet's row is a repeat".into()));
                    };
                    steps.push(Step::Elem(grid));
                    steps.push(Step::Iter(row));
                    steps.push(Step::Elem(item));
                    steps.push(Step::Iter(col));
                    steps.push(Step::Elem(item));
                    cur_t = cols;
                    at = At::Elem(item);
                    // An evaluated cell (#2970): the place's text once its
                    // formula is computed, its `text`, or that as a number.
                    // A point in a cell: the place's text read as a point.
                    if read_as == Some(ReadAs::Point) {
                        if parts.len() > i + 1 {
                            return Err(Error::Unsupported(format!(
                                "'${display}': a name after a point in a cell"
                            )));
                        }
                        let place_ty = self.outlined(cols).elems[item.index()].component_type;
                        prop = Some(RefProp::named(place_ty, "point").ok_or_else(|| {
                            Error::Internal("a spreadsheet's place has its point".into())
                        })?);
                        break;
                    }
                    if read_as == Some(ReadAs::Evaluated) {
                        let place_ty = self.outlined(cols).elems[item.index()].component_type;
                        let field = match names.get(i + 1).map(|&n| d.strings.get(n).trim()) {
                            None => "evaluated",
                            Some(f) if f.eq_ignore_ascii_case("text") => "evaluated",
                            Some(f) if f.eq_ignore_ascii_case("number") => "evaluatedNumber",
                            Some(_) => {
                                return Err(Error::Unsupported(format!(
                                    "'${display}': an evaluated cell's property other than its text or number"
                                )));
                            }
                        };
                        if parts.len() > i + 2
                            || parts
                                .get(i + 1)
                                .is_some_and(|&p| d.part_indices(p).next().is_some())
                        {
                            return Err(Error::Unsupported(format!(
                                "'${display}': more after an evaluated cell's text or number"
                            )));
                        }
                        prop = Some(RefProp::named(place_ty, field).ok_or_else(|| {
                            Error::Internal("a spreadsheet's place has its evaluated text".into())
                        })?);
                        break;
                    }
                    continue;
                }
                // `$g.x` of a group holding one conditional, select, group or
                // extend alone, or a reference to one: the group stands for it
                // (LISTS-2.4), and the name is read after it.
                while let At::Elem(e) = at
                    && !after_iface
                    && prop.is_none()
                    && self.child_named(cur_t, e, names[i])?.is_none()
                    && let Some(x) = self.one_stood_for(ar, cur_t, e, names[i])
                    && let el = &self.outlined(cur_t).elems[x.index()]
                    && (matches!(el.body, Body::Choice(_))
                        || el.component_type.plays(Role::Group)
                        // Or an extend of a list that holds the name (#3853).
                        || self.extended_child_named(ar, cur_t, x, names[i])?.is_some())
                {
                    steps.push(Step::Elem(x));
                    at = At::Elem(x);
                    if let Some(x) = self.through_group_of_one_ref(ar, cur_t, x, &mut steps)? {
                        at = x;
                    }
                }
                // `$cc.slope`, `$s.slope`: a name no branch carries, which
                // the choice has no prop of, is a prop of the one component
                // every branch holds, all of one type, read through the
                // choice's interface (REFERENCES-1.2, #4514), as `$g.slope`
                // of a group of one is.
                if let At::Elem(e) = at
                    && !after_iface
                    && let Body::Choice(cid) = self.outlined(cur_t).elems[e.index()].body
                    // A group made from a choice reads names in its
                    // branches alone (CHOICES-1.5, NAMES-1.3).
                    && {
                        let node = self.outlined(cur_t).elems[e.index()].node;
                        node == NodeId::NONE
                            || d.kind(node) != NodeKind::Element
                            || d.str(node) != "group"
                    }
                    && self.outlined(cur_t).elems[e.index()]
                        .component_type
                        .prop_index(name)
                        .is_none()
                    && !crate::components::derived::of_every_type(name)
                    && let def = self.choice(cid)
                    && (def.reactive || def.num_to_select == Some(1))
                    && self.iface_step(cid, name, display).is_err()
                    && !def.branches.is_empty()
                    && def.branches.iter().all(|&b| self.one_elem(b).is_some())
                    && self
                        .branches_type(&def.branches)
                        .is_some_and(|ty| names_prop(ty, name) && ty.copyable() && !ty.symbolic())
                {
                    let b = def.branches[0];
                    let x = self.one_elem(b).expect("each branch holds one");
                    if !def.reactive {
                        steps.push(Step::Item(Collection::Picks, IndexPlan::constant(1)));
                    }
                    steps.push(Step::Iface(cid, Box::new([])));
                    cur_t = b;
                    at = At::Elem(x);
                    after_iface = true;
                }
                let choice_here = match at {
                    At::Elem(e) if !after_iface => {
                        match self.outlined(cur_t).elems[e.index()].body {
                            Body::Choice(cid)
                                if (self.outlined(cur_t).elems[e.index()]
                                    .component_type
                                    .prop_index(name)
                                    .is_none()
                                    || self.counts_what_it_shows(cur_t, e, name)
                                        && self.iface_step(cid, name, display).is_ok())
                                    && !crate::components::derived::of_every_type(name) =>
                            {
                                Some(cid)
                            }
                            _ => None,
                        }
                    }
                    At::SelectPick(cid) => Some(cid),
                    _ => None,
                };
                // A name in a `<setup>` among the branches is the choice's own,
                // not one a branch gives (#3899).
                let beside = match at {
                    At::Elem(e) => self.child_named(cur_t, e, names[i])?.is_some(),
                    _ => false,
                };
                if let Some(cid) = choice_here
                    && !(beside && self.iface_step(cid, name, display).is_err())
                {
                    if matches!(at, At::Elem(_)) && !self.choice(cid).reactive {
                        // `$s.x` is `$s[1].x` when the select picks one option.
                        // Of one that picks several, `x` is a property of
                        // the collection, which has none (LISTS-2.3).
                        if let At::Elem(e) = at
                            && self.choice(cid).num_to_select != Some(1)
                        {
                            return Err(self.collection_lacks(m, first + i, cur_t, e, name));
                        }
                        steps.push(Step::Item(
                            Collection::Picks,
                            IndexPlan {
                                terms: vec![IndexTerm::Const(1)],
                            },
                        ));
                    }
                    let picked = matches!(at, At::SelectPick(_))
                        && d.part_indices(parts[i - 1]).next().is_some();
                    // A name inside a choice in a branch: the element made
                    // for it.
                    if let Some((id, n)) = self.inner_name(cid, &names[i..], &parts[i..])
                        && let Some(&b) = self.choice(cid).branches.first()
                        && let Some(x) = self.names().entry(b, ROOT_SCOPE, id)
                    {
                        steps.push(Step::Iface(cid, Box::new([id])));
                        cur_t = b;
                        at = At::Elem(x);
                        after_iface = true;
                        read = i + n;
                        continue;
                    }
                    // A response of an answer in a branch: the element made
                    // for it once the answers have theirs.
                    if self.response_in_branches(cid, &names[i..]) {
                        return Err(if self.settled.answers_outlined {
                            self.response_in_branches_refused(ar, cid, first + i, &names[i..], m)
                        } else {
                            Error::NoResponse(display.to_string())
                        });
                    }
                    if let Some(error) = self.inner_name_refused(cid, &names[i..], &parts[i..], m) {
                        return Err(error);
                    }
                    let further = i + 1 < names.len() || d.part_indices(parts[i]).next().is_some();
                    let found = self.iface_step(cid, name, display);
                    let (step, tpl, x) = match found.map(|at| self.ordered_step(at, m, further)) {
                        Ok(found) => found,
                        Err(e) => {
                            return Err(self
                                .after_branches_of_several(ar, cid, first + i, None, picked, m)
                                .unwrap_or(e));
                        }
                    };
                    // A property some branch's component lacks: a warning
                    // here, decided at load, and a blank while that branch
                    // shows (LISTS-2.4, #4514). After an index into the
                    // picks it is an error (CHOICES-1.5).
                    if let Some(lacking) = self
                        .branch_prop(cid, name)
                        .and_then(|p| p.lacked.as_deref())
                        && matches!(&step, Step::Iface(_, path)
                            if self.names().text(path[0]).starts_with('.'))
                    {
                        let branch = if self.choice(cid).reactive {
                            "case"
                        } else {
                            "option"
                        };
                        if picked {
                            return Err(Error::NameMissingInBranch {
                                written: format!("${}", d.macro_written(m)).into(),
                                choice: self
                                    .elem_label(self.choice(cid).at.0, self.choice(cid).at.1),
                                name: name.trim().into(),
                                reason: format!(
                                    "what some {branch} holds has no `{}`, so what it names would change with the pick. Use a property that what every {branch} holds has.",
                                    name.trim()
                                ).into(),
                                mark: m,
                                args: Box::default(),
                            });
                        }
                        let container = {
                            let (t, e) = self.choice(cid).at;
                            &self.outlined(t).elems[e.index()]
                        };
                        let named = container.name != StrId::NONE;
                        ar.warn_with(
                            m,
                            "doenet-w0192",
                            &format!(
                                "`${0}`: the component in some {branch} has no property `{1}`, so it gives a blank there. For a value from each, give every {branch} a component that has `{1}`.",
                                d.macro_written(m),
                                name.trim(),
                            ),
                            Vec::from([
                                ("reference", format!("${}", d.macro_written(m))),
                                ("lackingType", lacking.to_string()),
                                ("hasName", named.to_string()),
                                (
                                    "container",
                                    if named {
                                        d.strings.get(container.name).trim().to_string()
                                    } else {
                                        container.component_type.tag().to_string()
                                    },
                                ),
                                ("property", name.trim().to_string()),
                                ("branch", branch.to_string()),
                            ]),
                        );
                    }
                    // A select of one option: each pick is that option, so
                    // a select in it is the same in every pick, and an
                    // index after its name picks from it (#3894).
                    iface_single =
                        !self.choice(cid).reactive && self.choice(cid).branches.len() == 1;
                    steps.push(step);
                    cur_t = tpl;
                    at = At::Elem(x);
                    after_iface = true;
                    // An index reads into the component the interface
                    // name stands for, in whichever branch is chosen
                    // (#3894): not yet into a choice or a repeat there.
                    if d.part_indices(part).next().is_none() {
                        continue;
                    }
                    // A choice there that stands for one value of one type
                    // with entries in every case (`$ok.cc[1]`): the index
                    // is an entry of the interface's stand-in, the shown
                    // case's, read as one written there is.
                    if let At::Elem(x) = at
                        && let Some(Step::Iface(cid, path)) = steps.last()
                        && let Some((st, sx)) = self.stood_value(*cid, path, cur_t, x)
                    {
                        cur_t = st;
                        at = At::Elem(sx);
                    }
                    // A group of several in one case beside a group of one
                    // collection in another: they differ (LISTS-2.4).
                    if let Some(Step::Iface(cid, path)) = steps.last()
                        && let Some(error) = self.iface_groups_differ(*cid, path, m)
                    {
                        return Err(error);
                    }
                    if let At::Elem(x) = at
                        && let x = self.stood_for(cur_t, x)
                        && match self.outlined(cur_t).elems[x.index()].body {
                            // In a select's one option, the same in every
                            // pick: indexed as written (#3901).
                            // So is a list over a value in every option: an
                            // entry of the pick's value (#4531).
                            Body::Repeat { .. } => {
                                !iface_single
                                    && !crate::components::values::over_value::is_over_value(
                                        self.outlined(cur_t).elems[x.index()].component_type,
                                    )
                            }
                            Body::Choice(c) => !(iface_single && !self.choice(c).reactive),
                            _ => {
                                let ty = self.elem(cur_t, x).component_type;
                                ty.holds_list_points() || ty.plays(Role::ItemList)
                            }
                        }
                    {
                        // An index into collections of one item type: the
                        // index each case's is read at, copied case by case
                        // (ADR 0143, decision 3).
                        if let Some(p) =
                            self.index_each_case(ar, t, scope, hops, &steps, m, first + i, display)?
                        {
                            return Ok(p);
                        }
                        // Collections whose items differ: the every-branch
                        // error sealing gives, boxing what holds it.
                        if let Some(Step::Iface(cid, path)) = steps.last()
                            && (self.iface_items_differ(*cid, path, m, &display).is_some()
                                || self.iface_several_beside_one(*cid, path))
                        {
                            return Ok(ar.push_ref(RefPlan {
                                then: None,
                                hops,
                                steps,
                                prop: None,
                                entries: Vec::new(),
                                display: RefDisplay::Written,
                                node: m,
                            }));
                        }
                        // A choice in each case or option, whose own don't
                        // each hold one component of one type.
                        if let Some(Step::Iface(cid, path)) = steps.last()
                            && let Some(error) =
                                self.index_into_named_choices(ar, *cid, path, display, m)
                        {
                            return Err(error);
                        }
                        return Err(Error::Banned(format!(
                            "'${display}': an index after an interface name"
                        )));
                    }
                    index_after_iface = true;
                }
                // A descendant of an interface name: the interface path
                // goes on through it, read in whichever branch is chosen.
                if let At::Elem(e) = at
                    && after_iface
                    && !index_after_iface
                    && let Some((child_t, child)) = match self.child_named(cur_t, e, names[i])? {
                        Some(c) => Some((cur_t, c)),
                        // A name each option of a select of one pick (or
                        // each case of a conditional) there holds as its
                        // one component (`$ok.s.cc`, #3894).
                        None => self
                            .names()
                            .id_of(d, names[i])
                            .and_then(|id| self.in_each_branch_of(cur_t, e, id)),
                    }
                    && let Some(Step::Iface(_, path)) = steps.last_mut()
                {
                    cur_t = child_t;
                    let id = self
                        .names()
                        .id_of(d, names[i])
                        .expect("a name an element carries");
                    let mut longer = path.to_vec();
                    longer.push(id);
                    *path = longer.into_boxed_slice();
                    at = At::Elem(child);
                    // An index reads into the component the interface
                    // name stands for, in whichever branch is chosen
                    // (#3894): not yet into a choice or a repeat there.
                    if d.part_indices(part).next().is_none() {
                        continue;
                    }
                    // A choice there that stands for one value of one type
                    // with entries in every case (`$ok.cc[1]`): the index
                    // is an entry of the interface's stand-in, the shown
                    // case's, read as one written there is.
                    if let At::Elem(x) = at
                        && let Some(Step::Iface(cid, path)) = steps.last()
                        && let Some((st, sx)) = self.stood_value(*cid, path, cur_t, x)
                    {
                        cur_t = st;
                        at = At::Elem(sx);
                    }
                    // A group of several in one case beside a group of one
                    // collection in another: they differ (LISTS-2.4).
                    if let Some(Step::Iface(cid, path)) = steps.last()
                        && let Some(error) = self.iface_groups_differ(*cid, path, m)
                    {
                        return Err(error);
                    }
                    if let At::Elem(x) = at
                        && let x = self.stood_for(cur_t, x)
                        && match self.outlined(cur_t).elems[x.index()].body {
                            // In a select's one option, the same in every
                            // pick: indexed as written (#3901).
                            // So is a list over a value in every option: an
                            // entry of the pick's value (#4531).
                            Body::Repeat { .. } => {
                                !iface_single
                                    && !crate::components::values::over_value::is_over_value(
                                        self.outlined(cur_t).elems[x.index()].component_type,
                                    )
                            }
                            Body::Choice(c) => !(iface_single && !self.choice(c).reactive),
                            _ => {
                                let ty = self.elem(cur_t, x).component_type;
                                ty.holds_list_points() || ty.plays(Role::ItemList)
                            }
                        }
                    {
                        // An index into collections of one item type: the
                        // index each case's is read at, copied case by case
                        // (ADR 0143, decision 3).
                        if let Some(p) =
                            self.index_each_case(ar, t, scope, hops, &steps, m, first + i, display)?
                        {
                            return Ok(p);
                        }
                        // Collections whose items differ: the every-branch
                        // error sealing gives, boxing what holds it.
                        if let Some(Step::Iface(cid, path)) = steps.last()
                            && (self.iface_items_differ(*cid, path, m, &display).is_some()
                                || self.iface_several_beside_one(*cid, path))
                        {
                            return Ok(ar.push_ref(RefPlan {
                                then: None,
                                hops,
                                steps,
                                prop: None,
                                entries: Vec::new(),
                                display: RefDisplay::Written,
                                node: m,
                            }));
                        }
                        // A choice in each case or option, whose own don't
                        // each hold one component of one type.
                        if let Some(Step::Iface(cid, path)) = steps.last()
                            && let Some(error) =
                                self.index_into_named_choices(ar, *cid, path, display, m)
                        {
                            return Err(error);
                        }
                        return Err(Error::Banned(format!(
                            "'${display}': an index after an interface name"
                        )));
                    }
                    index_after_iface = true;
                }
                if !index_after_iface {
                    // `$pl[1].label`: an entry of a list of points stands
                    // for the point it comes from, its label that one's
                    // (LISTS-1.4, #5312).
                    if let At::Elem(e) = at
                        && name == "label"
                        && !after_iface
                        && let [.., Step::Elem(l), Step::Item(Collection::ListPoints, ip)] =
                            &steps[..]
                        && *l == e
                        && let Some(k) = ip.constant_value()
                        && let Some(x) = self.entry_component(ar, cur_t, e, k, false)
                    {
                        steps.truncate(steps.len() - 2);
                        steps.push(Step::Elem(x));
                        at = At::Elem(x);
                    }
                    match at {
                        // A select's pick always takes the choice branch above.
                        At::Iteration | At::SelectPick(_) => {
                            let e = self.child_named(cur_t, ROOT_SCOPE, names[i])?.ok_or_else(
                                || {
                                    matches!(at, At::Iteration)
                                        .then(|| {
                                            let (pt, pe) = self.outlined(cur_t).parent?;
                                            self.after_several(
                                                cur_t,
                                                &self.outlined(cur_t).children,
                                                self.outlined(pt).elems[pe.index()].component_type,
                                                first + i,
                                                name,
                                                m,
                                            )
                                        })
                                        .flatten()
                                        .unwrap_or_else(|| Error::UnknownName(display.to_string()))
                                },
                            )?;
                            // `$r[2].d`: an item that is a record is the
                            // iteration it stands for, as `$d` is inside
                            // the repeat (CHOICES-1.5, #3825).
                            if matches!(at, At::Iteration)
                                && e == ElemId::new(0)
                                && let Some(record) = self.settled.records.get(&cur_t)
                            {
                                hops = record.seen_through(&mut steps, hops).ok_or_else(|| {
                                    Error::Unsupported(format!(
                                        "'${display}' reads an item that holds several components through a choice or a collection"
                                    ))
                                })?;
                                cur_t = record.body;
                                at = At::Iteration;
                            } else {
                                steps.push(Step::Elem(e));
                                at = At::Elem(e);
                                // `$r[1].w` of a `w` in a choice there
                                // (CHOICES-1.5).
                                if let Some((b, x, n)) =
                                    self.bare_inner(cur_t, e, &names[i..], &parts[i..], &mut steps)
                                {
                                    cur_t = b;
                                    at = At::Elem(x);
                                    after_iface = true;
                                    read = i + n;
                                } else if let Some((tpl, x)) = self.bare_iface(
                                    ar,
                                    cur_t,
                                    e,
                                    m,
                                    &names[i..],
                                    &parts[i..],
                                    &display,
                                    &mut steps,
                                )? {
                                    cur_t = tpl;
                                    at = At::Elem(x);
                                    after_iface = true;
                                }
                            }
                        }
                        // `$rp.vertices`, `$rp.vertices[2]`, `$rp.vertex2`: a
                        // repeat-like type's items by the names it gives them
                        // (ADR 0091), read as `$rp` and `$rp[2]` are.
                        At::Elem(e)
                            if let Some(k) = (!after_iface)
                                .then(|| self.item_by_name(cur_t, e, name))
                                .flatten()
                                // Read whole, the prop that is the list of
                                // them, where the type has one.
                                .filter(|k| {
                                    let ty = self.outlined(cur_t).elems[e.index()].component_type;
                                    k.is_some()
                                        || d.part_indices(part).next().is_some()
                                        || ty.prop_index(name).is_none()
                                }) =>
                        {
                            if let (Some(k), &Body::Repeat { template }) =
                                (k, &self.outlined(cur_t).elems[e.index()].body)
                            {
                                if d.part_indices(part).next().is_some() {
                                    return Err(Error::PathTooDeep(display.to_string()));
                                }
                                steps.push(Step::Iter(IndexPlan::constant(k)));
                                cur_t = template;
                                at = At::Iteration;
                            }
                        }
                        // `$ps[k].n1`: a name inside a gathered container,
                        // in whichever item the index names (CORE-REQUESTS
                        // 89).
                        At::Elem(e)
                            if !after_iface
                                && matches!(
                                    steps.last(),
                                    Some(Step::Item(Collection::Gathered, _))
                                )
                                && let Body::Collect {
                                    component_type: ck, ..
                                } = self.outlined(cur_t).elems[e.index()].body
                                && ck.def().flags.gathered_whole
                                && ar.prop_sel(self.dast, ck, names[i]).is_none() =>
                        {
                            let (tt, child) =
                                self.gathered_named(ck, names[i], &display, &mut steps)?;
                            if d.part_indices(part).next().is_some() {
                                return Err(Error::PathTooDeep(display.to_string()));
                            }
                            // Only a prop of it may follow: another name would
                            // be read in one item's template.
                            let ty = self.outlined(tt).elems[child.index()].component_type;
                            if let Some(&next) = names.get(i + 1)
                                && (i + 2 != parts.len()
                                    || ar.prop_sel(self.dast, ty, next).is_none())
                            {
                                return Err(Error::PathTooDeep(display.to_string()));
                            }
                            cur_t = tt;
                            at = At::Elem(child);
                        }
                        // A descendant of the component: `$g.p`.
                        At::Elem(e)
                            if let Some(child) = (!after_iface)
                                .then(|| self.child_named(cur_t, e, names[i]))
                                .transpose()?
                                .flatten() =>
                        {
                            steps.push(Step::Elem(child));
                            at = At::Elem(child);
                            // A name the branches of a choice inside it
                            // declare, found at the choice: read through
                            // its interface, as `$x` is (`$e.r` in a copy
                            // of a pick, #3894).
                            if let Some((b, x, n)) =
                                self.bare_inner(cur_t, child, &names[i..], &parts[i..], &mut steps)
                            {
                                cur_t = b;
                                at = At::Elem(x);
                                after_iface = true;
                                read = i + n;
                            } else if let Some((tpl, x)) = self.bare_iface(
                                ar,
                                cur_t,
                                child,
                                m,
                                &names[i..],
                                &parts[i..],
                                &display,
                                &mut steps,
                            )? {
                                cur_t = tpl;
                                at = At::Elem(x);
                                after_iface = true;
                            }
                        }
                        // `$e.h` of a value copy (`<list name="e" extend="$l"/>`),
                        // which makes no components of its own: the
                        // component of that name in what it extends, in
                        // the same template, whose value the copy shows
                        // (#3163).
                        // Through a copy of a copy, and from an iteration to
                        // an original outside it, whose component is the
                        // same in every iteration: the reference starts
                        // there (#4437). Not after an index, which may name
                        // an iteration that isn't there: the component is
                        // then missing, not the original's.
                        At::Elem(e)
                            if let Some((ct, child)) = (!after_iface)
                                .then(|| self.extended_child_named(ar, cur_t, e, names[i]))
                                .transpose()?
                                .flatten()
                                .filter(|&(ct, _)| {
                                    ct == cur_t
                                        || (entries.is_empty()
                                            && prop.is_none()
                                            && steps.iter().all(|s| matches!(s, Step::Elem(_)))
                                            && self.hops_to(t, ct).is_some())
                                }) =>
                        {
                            if ct == cur_t {
                                steps.push(Step::Elem(child));
                            } else {
                                hops = self.hops_to(t, ct).expect("filtered");
                                steps = vec![Step::Elem(child)];
                                cur_t = ct;
                            }
                            at = At::Elem(child);
                        }
                        // `$s.title` where each option of a select, or each
                        // case of a conditional, writes the title: read
                        // through it, that of the one shown.
                        At::Elem(e)
                            if let Some((b, x, through)) = (!after_iface)
                                .then(|| self.described_through(cur_t, e, name))
                                .flatten() =>
                        {
                            steps.extend(through);
                            cur_t = b;
                            at = At::Elem(x);
                            after_iface = true;
                        }
                        // `$s.title` where a repeat, a select or a
                        // conditional may hold the title: which it is, the
                        // run decides.
                        At::Elem(e)
                            if !after_iface
                                && crate::components::DESCRIBED_THROUGH
                                    .iter()
                                    .find(|ty| ty.tag() == name)
                                    .is_some_and(|&ty| self.may_be_described_by(cur_t, e, ty)) =>
                        {
                            return Err(Error::Unsupported(format!(
                                "'${display}' of a component whose <{name}> is made by a repeat, a select or a conditional"
                            )));
                        }
                        // `$P.label` of a type with no `label` prop: its
                        // `<label>` child, the last, a component of it (ADR
                        // 0024, ADR 0075), read as any reference to one is; a
                        // title, a caption and a short description the same.
                        At::Elem(e)
                            if let Some(child) = (!after_iface)
                                .then(|| self.prop_child(cur_t, e, name))
                                .flatten() =>
                        {
                            steps.push(Step::Elem(child));
                            at = At::Elem(child);
                        }
                        // `$B.label` of an extend that writes no label of
                        // its own: its source's `<label>` child, which
                        // keeps its markup and takes a change
                        // (INHERITANCE-1.9, #2984).
                        At::Elem(e)
                            if let Some(child) = (!after_iface && name == "label")
                                .then(|| self.extended_label_child(ar, cur_t, e))
                                .flatten() =>
                        {
                            steps.push(Step::Elem(child));
                            at = At::Elem(child);
                        }
                        At::Elem(e) => {
                            // `$g.value` of a group of one: a prop the wrapper
                            // lacks is its one component's; a setting of its
                            // own (`hide`) stays its own (LISTS-2.4).
                            let mut e = e;
                            while !after_iface
                                && let Some(child) = self.one_stood_for(ar, cur_t, e, names[i])
                            {
                                steps.push(Step::Elem(child));
                                e = child;
                                at = At::Elem(child);
                            }
                            // A conditional in each case, showing the name
                            // from inside it: a prop is of what its own cases
                            // name (`$cc.r.numItems`, #5142).
                            while after_iface
                                && let Some(Step::Iface(_, path)) = steps.last()
                                && let Some(&last) = path.last()
                                && let Body::Choice(c) = self.outlined(cur_t).elems[e.index()].body
                                && self.choice(c).reactive
                                && let Some(&ib) = self.choice(c).branches.first()
                                && let Some(x) = self.iface_member(ib, &[last])
                                && (ib, x) != (cur_t, e)
                            {
                                cur_t = ib;
                                e = x;
                                at = At::Elem(x);
                            }
                            let component_type =
                                self.outlined(cur_t).elems[e.index()].component_type;
                            // `$vl[k].displacement`: an entry of a list of
                            // vectors is its displacement, so the name reads,
                            // and writes, the entry itself (#4378); its
                            // `value` is the same.
                            let in_points =
                                matches!(steps.last(), Some(Step::Item(Collection::ListPoints, _)));
                            let itself = if in_points {
                                component_type.entry_itself()
                            } else if matches!(
                                steps.as_slice(),
                                [.., Step::Iter(_), Step::Elem(x)] if *x == e
                            ) {
                                // An entry of a list over a value (#2989).
                                self.item_itself(cur_t)
                            } else {
                                None
                            };
                            let name = match itself {
                                Some(itself) if name == "value" => itself,
                                _ => name,
                            };
                            // A selection that picks one letter stands for
                            // it: its text is the letter (CHOICES-1.8).
                            let name = if name == "text"
                                && component_type.shows_its_one_number()
                                && self.one_pick(ar, cur_t, e)
                                    == Some(Some(crate::components::EntryKind::Text))
                            {
                                "value"
                            } else {
                                name
                            };
                            if component_type.entry_itself() == Some(name)
                                && matches!(
                                    steps.last(),
                                    Some(Step::Item(Collection::ListPoints, _))
                                )
                                && d.part_indices(part).next().is_none()
                            {
                                continue;
                            }
                            let component_type = match self.outlined(cur_t).elems[e.index()].body {
                                // After `$c[k]` the component is a collected copy.
                                Body::Collect {
                                    component_type: ck, ..
                                } if steps.len() > 1 => ck,
                                // After `$pl[k]` the component is the list's row
                                // for that entry (ADR 0041, decision 4): a
                                // vector list's a vector (`$vl[k].displacement`,
                                // #4378).
                                _ if matches!(
                                    steps.last(),
                                    Some(Step::Item(Collection::ListPoints, _))
                                ) =>
                                {
                                    self.made_row_type(cur_t, e)
                                        .unwrap_or_else(|| list_row_type(component_type))
                                }
                                // After `$l[$k]` of a list of components, one
                                // of its items, all of one type.
                                _ if matches!(
                                    steps.last(),
                                    Some(Step::Item(Collection::Items, _))
                                ) =>
                                {
                                    self.item_type_through(ar, cur_t, e)
                                        .unwrap_or(component_type)
                                }
                                _ => component_type,
                            };
                            // `$l.points[1]`, `$l.points[$k][2]`, `$l.points[2].y`:
                            // points of a list, by any index (ADR 0041). The prop is
                            // found once per type and spelling (`prop_sel`).
                            // An input's short description where it writes
                            // none is the empty text, unless it is one the
                            // cells core does not make.
                            if name == "shortDescription"
                                && crate::components::derived::input_short_description(
                                    component_type,
                                )
                            {
                                self.short_description_is_empty(cur_t, e, &display.to_string())?;
                            }
                            // A name read as another (a vector list entry's
                            // `value`, its `displacement`).
                            let sel = if name != d.strings.get(names[i]).trim() {
                                component_type.named_prop(name)
                            } else {
                                ar.prop_sel(self.dast, component_type, names[i])
                            };
                            let sel = sel.filter(|_| {
                                self.entries_as_written(ar, cur_t, e, name) != Some(None)
                            });
                            // A shape made as a copy of one of its kind
                            // (`<polygon extend="$rectangle"/>`) has the props
                            // of its own tag only: no author-visible prop
                            // its tag lacks (#5109).
                            let sel = sel.filter(|_| {
                                component_type.def().list.is_none()
                                    || self.tag_has_prop(cur_t, e, component_type, name)
                            });
                            // An item of a list of components by an index
                            // has the props of the list's type only: a
                            // rectangle's width is none in a list of
                            // polygons (LISTS-2.8, #4719).
                            let list = match item_of {
                                Some((lt, le, x)) if x == e => Some((lt, le)),
                                _ if matches!(
                                    steps.last(),
                                    Some(Step::Item(Collection::Items, _))
                                ) =>
                                {
                                    Some((cur_t, e))
                                }
                                _ => None,
                            };
                            let held = match list {
                                Some((lt, le)) => self.items_type(ar, lt, le),
                                // So has the item of an iteration.
                                None => self.settled.item_held_as.get(&(cur_t, e)).copied(),
                            };
                            let sel = sel.filter(|_| {
                                held.is_none_or(|ty| {
                                    ty == component_type || ty.named_prop(name).is_some()
                                })
                            });
                            // A name made for an entry by rule is still read,
                            // with a warning that suggests the index form
                            // (PROPERTIES-1.5, #3448).
                            let of_prop = component_type.entry_of_prop(name);
                            if (sel.is_some() || named_entry(name).is_some() || of_prop.is_some())
                                && component_type.is_entry_name(name)
                            {
                                ar.warn_with(
                                    m,
                                    "cells-entry-name",
                                    &format!(
                                        "`${display}` reads an entry by the name made for it, `{name}`, which is deprecated: read it by an index instead (as `$P[2]` or `$P.xs[2]` for a point's second coordinate, `$g.vertices[2]` for a polygon's second vertex)"
                                    ),
                                    Vec::from([
                                        ("reference", format!("${display}")),
                                        ("name", name.to_string()),
                                    ]),
                                );
                            }
                            // A math's other name for its `numDimensions`,
                            // retired: still read, with a warning (#3585).
                            if name == "numListItems"
                                && sel.is_some()
                                && component_type.named_prop("numDimensions").is_some()
                            {
                                ar.warn_with(
                                    m,
                                    "cells-renamed-prop",
                                    &format!(
                                        "`${display}`: the property `{name}` of a `<{}>` is deprecated: use `numDimensions` instead",
                                        component_type.tag()
                                    ),
                                    Vec::from([
                                        ("reference", format!("${display}")),
                                        ("name", name.to_string()),
                                        ("to", "numDimensions".to_string()),
                                    ]),
                                );
                            }
                            // A prop of a name every branch declares as a
                            // collection that this branch's lacks and
                            // another's has (`$cc.x.displayDigits` of a
                            // repeat and a `<selectFromSequence>`): that
                            // one's, which sealing reports as missing in a
                            // branch (`doenet-e0093`, ADR 0143).
                            let (component_type, sel) = match (sel, steps.last()) {
                                (None, Some(Step::Iface(cid, path)))
                                    if self.iface_all_collections(*cid, path) =>
                                {
                                    self.choice(*cid)
                                        .branches
                                        .iter()
                                        .find_map(|&b| match self.iface_hit(b, path) {
                                            NameHit::One(x) => {
                                                let ty = self.outlined(b).elems[x.index()]
                                                    .component_type;
                                                ar.prop_sel(self.dast, ty, names[i])
                                                    .map(|s| (ty, Some(s)))
                                            }
                                            _ => None,
                                        })
                                        .unwrap_or((component_type, None))
                                }
                                (sel, _) => (component_type, sel),
                            };
                            let prop_of = |sel| RefProp::of(component_type, sel);
                            // `$c.nextControls[2]`, `$c.nextControls[2][1]`,
                            // `$c.nextControls[2].x`: a point of a named
                            // sequence of points, and `$c.controlVectors[2][2]`
                            // the same, a group naming the sequence by its
                            // second index (ADR 0091). Any index of the point
                            // is an entry of the whole sequence (ADR 0041).
                            if let Some((s, indices, side)) = self.point_sequence(
                                ar,
                                t,
                                scope,
                                component_type,
                                sel,
                                names[i],
                                part,
                                display,
                            )? {
                                let mut indices = indices.into_iter();
                                let Some(point) = indices.next() else {
                                    if i + 1 != parts.len() {
                                        return Err(Error::PathTooDeep(display.to_string()));
                                    }
                                    prop = Some(prop_of(PropSel::At(PropAt::Sequence(s))));
                                    break;
                                };
                                let coord = match (indices.next(), parts.get(i + 1)) {
                                    (Some(expr), None) => {
                                        Some(self.plan_entry_index(ar, t, scope, expr, display)?)
                                    }
                                    (None, Some(_)) => {
                                        self.coord_after(ar, t, scope, names, &parts, i, &display)?
                                    }
                                    (None, None) => None,
                                    _ => return Err(Error::PathTooDeep(display.to_string())),
                                };
                                if indices.next().is_some() {
                                    return Err(Error::PathTooDeep(display.to_string()));
                                }
                                let point = self.plan_entry_index(ar, t, scope, point, display)?;
                                prop = Some(prop_of(PropSel::At(PropAt::Sequence(s))));
                                // By a second index a value gives, inside the
                                // group's sides at each point (#5265).
                                if let Some(side) = side {
                                    let sides = ["controlVectorSides", "controlPointSides"]
                                        [usize::from(
                                            d.strings.get(names[i]).trim() == "controlPoints",
                                        )];
                                    let sides = component_type
                                        .prop_index(sides)
                                        .expect("a type with a group holds its sides");
                                    prop = Some(prop_of(PropSel::At(PropAt::Position(sides))));
                                    entries.extend(
                                        [Some(point), Some(side), coord].into_iter().flatten().map(
                                            |index| EntryIndex {
                                                index,
                                                width: EntryIndex::INSIDE,
                                            },
                                        ),
                                    );
                                    break;
                                }
                                entries.push(EntryIndex {
                                    index: point,
                                    width: 2,
                                });
                                if let Some(coord) = coord {
                                    entries.push(EntryIndex {
                                        index: coord,
                                        width: 1,
                                    });
                                }
                                break;
                            }
                            // `$l.numbers[k]`: an entry of a value list, its
                            // count known only to the build (ADR 0041); or of
                            // one of its named sequences, `$s.means[2]` (ADR
                            // 0086).
                            let named = matches!(sel, Some(PropSel::At(PropAt::Sequence(_))));
                            // `$A.rows.numItems`, `$A.columns.numItems`: how
                            // many it has (LISTS-1.3, #3495).
                            if let Some(PropSel::Derived { op, .. }) = sel
                                && let Some(columns) = crate::components::derived::matrix_line(op)
                                && i + 2 == parts.len()
                                && d.part_indices(part).next().is_none()
                                && d.strings.get(names[i + 1]).trim() == "numItems"
                                && d.part_indices(parts[i + 1]).next().is_none()
                                && let Some(count) = RefProp::named(
                                    component_type,
                                    if columns { "numColumns" } else { "numRows" },
                                )
                            {
                                prop = Some(count);
                                break;
                            }
                            if named
                                || sel == Some(PropSel::At(PropAt::List))
                                    && component_type.list_width() == 1
                            {
                                let mut indices = d.part_indices(part);
                                if let Some(first) = indices.next() {
                                    if indices.next().is_some() || i + 1 != parts.len() {
                                        return Err(Error::PathTooDeep(display.to_string()));
                                    }
                                    let index =
                                        self.plan_entry_index(ar, t, scope, first, display)?;
                                    entries.push(EntryIndex { index, width: 1 });
                                } else if i + 1 != parts.len() {
                                    return Err(Error::PathTooDeep(display.to_string()));
                                }
                                prop = sel.map(prop_of);
                                break;
                            }
                            // A list's points are as many as the element has: an
                            // index past them is the missing value when built.
                            let list = component_type
                                .given_coords()
                                .filter(|_| component_type.lists_points())
                                .filter(|_| sel == Some(PropSel::At(PropAt::List)));
                            let items = (sel == Some(PropSel::TableList))
                                .then(|| component_type.table_points())
                                .flatten();
                            if list.is_some() || items.is_some() {
                                let items = items.unwrap_or(&[]);
                                let mut indices = d.part_indices(part);
                                let Some(first) = indices.next() else {
                                    // `$poly.vertices.numItems`: how many
                                    // points, which the list counts itself
                                    // (`numVertices`, #3852).
                                    if let Some(&next) = parts.get(i + 1)
                                        && i + 2 == parts.len()
                                        && d.strings.get(names[i + 1]).trim() == "numItems"
                                        && d.part_indices(next).next().is_none()
                                        && let Some(len) = component_type
                                            .list_len_prop()
                                            .filter(|_| list.is_some())
                                            .and_then(|n| RefProp::named(component_type, n))
                                    {
                                        prop = Some(len);
                                        break;
                                    }
                                    if i + 1 != parts.len() {
                                        return Err(Error::PathTooDeep(display.to_string()));
                                    }
                                    prop = sel.map(prop_of);
                                    break;
                                };
                                let second = indices.next();
                                if indices.next().is_some() {
                                    return Err(Error::PathTooDeep(display.to_string()));
                                }
                                let point = self.plan_entry_index(ar, t, scope, first, display)?;
                                // The coordinate: a second index, or `.x`, `.y`
                                // after the point.
                                let coord = match (second, parts.get(i + 1)) {
                                    (Some(expr), None) => {
                                        Some(self.plan_entry_index(ar, t, scope, expr, display)?)
                                    }
                                    (None, Some(_)) => {
                                        self.coord_after(ar, t, scope, names, &parts, i, &display)?
                                    }
                                    (None, None) => None,
                                    _ => return Err(Error::PathTooDeep(display.to_string())),
                                };
                                // A literal point is the element's own: of a
                                // list, at any position (past the points it has
                                // is the missing value when built); of a
                                // table, one it has.
                                let fixed = point.constant_value().filter(|&k| {
                                    k >= 1 && (list.is_some() || k as usize <= items.len())
                                });
                                let Some(k) = fixed else {
                                    // Any other is an entry of the whole list's
                                    // points (ADR 0041).
                                    let whole = match list {
                                        Some(_) => PropSel::At(PropAt::List),
                                        None => {
                                            let flat: Vec<&str> =
                                                items.iter().flatten().copied().collect();
                                            if flat.len() > crate::components::MAX_PARTS {
                                                return Err(Error::Unsupported(format!(
                                                    "'${display}': an index other than a literal into more than {} points",
                                                    crate::components::MAX_PARTS / 2
                                                )));
                                            }
                                            component_type.parts_sel(&flat)
                                        }
                                    };
                                    prop = Some(prop_of(whole));
                                    entries.push(EntryIndex {
                                        index: point,
                                        width: 2,
                                    });
                                    if let Some(coord) = coord {
                                        entries.push(EntryIndex {
                                            index: coord,
                                            width: 1,
                                        });
                                    }
                                    break;
                                };
                                let k = k as usize;
                                let point_sel = match list {
                                    Some(_) => PropSel::At(PropAt::Item(k)),
                                    None => component_type.parts_sel(&items[k - 1]),
                                };
                                let coord_sel = |j: usize| match list {
                                    Some(_) => PropSel::At(PropAt::Coord(k, j)),
                                    None => {
                                        PropSel::At(PropAt::Position(point_sel.parts()[j] as usize))
                                    }
                                };
                                prop = Some(prop_of(match coord {
                                    None => point_sel,
                                    Some(coord) => match coord.entry_in(2) {
                                        Some(j) => coord_sel(j - 1),
                                        None => {
                                            entries.push(EntryIndex {
                                                index: coord,
                                                width: 1,
                                            });
                                            point_sel
                                        }
                                    },
                                }));
                                break;
                            }
                            // The coordinates of a point-valued prop: a combined prop
                            // (`center`) or a list's point (`vertex3`).
                            let given_item = |sel: Option<PropSel>| match sel {
                                Some(PropSel::At(PropAt::Item(k))) => {
                                    component_type.lists_points().then_some(k)
                                }
                                _ => None,
                            };
                            let point_parts = matches!(sel, Some(PropSel::Parts { .. }))
                                || given_item(sel).is_some();
                            // Coordinate `j` (0-based) of the point-valued prop.
                            let part_sel = |j: usize| match (sel, given_item(sel)) {
                                (Some(s @ PropSel::Parts { .. }), _) => s
                                    .parts()
                                    .get(j)
                                    .map(|&pi| PropSel::At(PropAt::Position(pi as usize))),
                                (_, Some(k)) => (j < 2).then_some(PropSel::At(PropAt::Coord(k, j))),
                                _ => None,
                            };
                            // `$v.head.xs`, `$v.head.x`, `$c.center.coords`: a
                            // name after a point-valued prop selects of that
                            // point (#3163), as after a list's point.
                            if point_parts
                                && d.part_indices(part).next().is_none()
                                && i + 2 == parts.len()
                            {
                                let whole_list = d.strings.get(names[i + 1]).trim() == "xs";
                                // `$P.xs.numItems`: how many coordinates
                                // the point has, its `numDimensions`
                                // (#3852).
                                if d.strings.get(names[i + 1]).trim() == "numItems"
                                    && d.part_indices(parts[i + 1]).next().is_none()
                                    && let Some(rp) =
                                        RefProp::named(component_type, "numDimensions")
                                {
                                    prop = Some(rp);
                                    break;
                                }
                                let pick = self.point_part(
                                    ar,
                                    t,
                                    scope,
                                    names[i + 1],
                                    parts[i + 1],
                                    &display,
                                )?;
                                let n = match sel {
                                    Some(s @ PropSel::Parts { .. }) => s.parts().len(),
                                    _ => 2,
                                };
                                prop = match pick {
                                    None => sel
                                        .map(|s| match s {
                                            PropSel::Parts { idx, len, .. } => PropSel::Parts {
                                                idx,
                                                len,
                                                list: whole_list,
                                            },
                                            s => s,
                                        })
                                        .map(prop_of),
                                    Some(index) => match index.entry_in(n) {
                                        Some(k) => part_sel(k - 1).map(prop_of),
                                        None => {
                                            entries.push(EntryIndex { index, width: 1 });
                                            sel.map(prop_of)
                                        }
                                    },
                                };
                                break;
                            }
                            // `$l.point1[2]`: a coordinate of a point-valued prop.
                            if let (true, Some(expr)) = (point_parts, d.part_indices(part).next()) {
                                if d.part_indices(part).nth(1).is_some() || i + 1 != parts.len() {
                                    return Err(Error::PathTooDeep(display.to_string()));
                                }
                                let index = self.plan_entry_index(ar, t, scope, expr, display)?;
                                let n = match sel {
                                    Some(s @ PropSel::Parts { .. }) => s.parts().len(),
                                    _ => 2,
                                };
                                // A literal in range is that coordinate; any
                                // other index an entry (ADR 0041).
                                prop = match index.entry_in(n) {
                                    Some(k) => part_sel(k - 1).map(prop_of),
                                    None => {
                                        entries.push(EntryIndex { index, width: 1 });
                                        sel.map(prop_of)
                                    }
                                };
                                break;
                            }
                            // `$f.maxima[1][2]`, `$S.points[2]`: entries inside
                            // the value a one-cell prop holds, entry then entry
                            // (ADR 0041, decision 2: a sequence with no cap stays
                            // inside the handle; a number is a sequence of one).
                            // A matrix's `rows[2]`, `columns[2][1]`, derived
                            // (CORE-REQUESTS row 73), the same.
                            // One feedback (`$ans.feedbacks[2]`): an entry of
                            // those given, not of their joined text.
                            let sel = if component_type.canonical_prop(name) == "feedbacks"
                                && d.part_indices(part).next().is_some()
                            {
                                component_type
                                    .derived_sel(crate::components::derived::FEEDBACK_ENTRIES)
                                    .or(sel)
                            } else {
                                sel
                            };
                            let in_handle = |s: PropSel| match s {
                                PropSel::At(PropAt::Position(_)) => true,
                                PropSel::Derived { op, .. } => {
                                    crate::components::derived::indexed_in_handle(op)
                                        || crate::components::derived::pieces_split(op).is_some()
                                }
                                _ => false,
                            };
                            if let Some(one) = sel.filter(|&s| in_handle(s))
                                && d.part_indices(part).next().is_some()
                            {
                                // `$eig.eigenvectors[1].x`, `$f.minima[1].x`:
                                // a coordinate of an entry by its name, where
                                // the entries are vectors or points (the
                                // current core's `indexAliases`).
                                let named_coords = component_type.entries_name_coords(name)
                                    || crate::components::types::POINTS_AS_MATH
                                        .contains(&component_type.canonical_prop(name));
                                let coord = match parts.get(i + 1) {
                                    None => None,
                                    Some(&next)
                                        if i + 2 == parts.len()
                                            && d.part_indices(part).count() == 1
                                            && d.part_indices(next).next().is_none()
                                            && named_coords =>
                                    {
                                        match d.strings.get(names[i + 1]).trim() {
                                            "x" => Some(1),
                                            "y" => Some(2),
                                            "z" => Some(3),
                                            _ => {
                                                return Err(Error::PathTooDeep(
                                                    display.to_string(),
                                                ));
                                            }
                                        }
                                    }
                                    Some(_) => {
                                        return Err(Error::PathTooDeep(display.to_string()));
                                    }
                                };
                                // A scalar has no entries (NAMES-1.3): one
                                // number, boolean, text or function, or one
                                // coordinate of a point (`$P.x`). An index into one names
                                // nothing in any state, an error at load
                                // (DIAGNOSTICS-2.7, #4547).
                                // The words an element writes are entries, one each.
                                let pieces = component_type.canonical_prop(name)
                                    == "functionSymbols"
                                    || one.derived().is_some_and(|(op, _)| {
                                        crate::components::derived::pieces_split(op).is_some()
                                    });
                                let scalar = !pieces
                                    && (matches!(one, PropSel::At(PropAt::Position(_)))
                                        && component_type
                                            .prop_type(name)
                                            .filter(|pt| {
                                                matches!(pt, crate::components::PropType::Is(_))
                                            })
                                            .and_then(|pt| pt.value_kind())
                                            .is_some_and(|k| {
                                                matches!(
                                                    k,
                                                    ValueKind::Number
                                                        | ValueKind::Boolean
                                                        | ValueKind::Text
                                                )
                                            })
                                        || (point_coord(name).is_some()
                                            && matches!(
                                                component_type.default_sel(),
                                                Some(PropSel::Parts { .. })
                                            ))
                                        || (component_type.holds_a_set()
                                            && component_type.default_sel() == Some(one))
                                        // One function (#5537).
                                        || component_type.prop_is_a_function(name));
                                // How many indices its value takes: a
                                // matrix's two (a row, then an entry), a list
                                // of points' two (a point, then a coordinate), a
                                // text's pieces' or feedbacks' one.
                                let depth = if component_type.def().flags.matrix
                                    && component_type.handle_sel() == Some(one)
                                    || named_coords
                                {
                                    Some(2)
                                } else if pieces {
                                    // A piece of a text is a text.
                                    Some(1)
                                } else {
                                    None
                                };
                                for (j, expr) in d.part_indices(part).enumerate() {
                                    if depth.is_some_and(|n| j >= n) {
                                        return Err(Error::NotIndexable(display.to_string()));
                                    }
                                    let index =
                                        self.plan_entry_index(ar, t, scope, expr, display)?;
                                    if scalar {
                                        return Err(match index.constant_value() {
                                            Some(entry) => Error::NoEntry {
                                                display: display.to_string(),
                                                entry,
                                                referent: format!(
                                                    "${}.{name}",
                                                    self.elem_label(cur_t, e)
                                                ),
                                                has: crate::error::Holds::OneValue,
                                            },
                                            None => Error::NotIndexable(display.to_string()),
                                        });
                                    }
                                    // The value a math holds, by its name
                                    // (`$ms.value[1]`): past the entries it is
                                    // written with, as `$ms[1]` (DIAGNOSTICS-2.7).
                                    if component_type.handle_sel() == Some(one) {
                                        let path: Option<Vec<usize>> = entries
                                            .iter()
                                            .map(|x| {
                                                x.index
                                                    .constant_value()
                                                    .filter(|&k| k >= 1)
                                                    .map(|k| k as usize)
                                            })
                                            .collect();
                                        if let Some(path) = path
                                            && let Some(n) =
                                                self.written_entries_at(ar, cur_t, e, &path)
                                        {
                                            if after_iface
                                                && (!path.is_empty()
                                                    || self
                                                        .some_branch_has_entry(ar, &steps, &index))
                                            {
                                                // One of another case, maybe.
                                            } else if path.is_empty() {
                                                let r = self
                                                    .entry_written(&index, n, cur_t, e, display);
                                                self.unless_it_changes(ar, m, (cur_t, e), r)?;
                                            } else {
                                                let r = self.entry_written_at(
                                                    &index, n, cur_t, e, display, &path,
                                                );
                                                self.at_reference(ar, m, r)?;
                                            }
                                        }
                                    }
                                    entries.push(EntryIndex {
                                        index,
                                        width: if component_type.handle_sel() == Some(one) {
                                            self.width_inside(ar, cur_t, e, &entries)
                                        } else if !entries.is_empty() {
                                            EntryIndex::INSIDE
                                        } else {
                                            // A property's list may hold one value.
                                            EntryIndex::IN_HANDLE
                                        },
                                    });
                                }
                                if let Some(k) = coord {
                                    entries.push(EntryIndex {
                                        index: IndexPlan::constant(k),
                                        width: EntryIndex::INSIDE,
                                    });
                                }
                                prop = Some(prop_of(one));
                                break;
                            }
                            if d.part_indices(part).next().is_some() {
                                // An index on a prop the type lacks names
                                // nothing, as the prop alone does (ADR 0046).
                                if sel.is_none() {
                                    return Err(Error::UnknownProp {
                                        name: self.elem_label(cur_t, e),
                                        tag: self.written_tag(cur_t, e),
                                        prop: component_type.canonical_prop(name).into(),
                                    });
                                }
                                return Err(Error::PathTooDeep(display.to_string()));
                            }
                            // A prop name, or a coordinate of a point-valued prop
                            // (`$c.center.y`), which must end the path.
                            if i + 1 != parts.len() {
                                if !point_parts {
                                    if after_iface
                                        && let Some(lacks) =
                                            self.nearest_lacking(&steps, &names[i..], m)
                                    {
                                        return Err(lacks);
                                    }
                                    // A name an item holds, after a
                                    // collection, with more after it: an
                                    // error that suggests an index (#5139).
                                    if sel.is_none()
                                        && component_type.lists_items()
                                        && !component_type.is_input()
                                    {
                                        return Err(self.collection_lacks(
                                            m,
                                            first + i,
                                            cur_t,
                                            e,
                                            name,
                                        ));
                                    }
                                    return Err(Error::PathTooDeep(display.to_string()));
                                }
                                let coord = d.strings.get(names[i + 1]).trim();
                                let j = match coord {
                                    "x" | "1" => 0,
                                    "y" | "2" => 1,
                                    _ => return Err(Error::PathTooDeep(display.to_string())),
                                };
                                if i + 2 != parts.len() {
                                    return Err(Error::PathTooDeep(display.to_string()));
                                }
                                prop = part_sel(j).map(prop_of);
                                break;
                            }
                            // `$a.patternMatch2`: an entry of a list a
                            // property holds, as an index names it (#5872).
                            if sel.is_none()
                                && let Some((of, k)) = of_prop
                                && let Some(whole) = component_type.resolve_prop(of)
                            {
                                entries.push(EntryIndex {
                                    index: IndexPlan::constant(k),
                                    width: EntryIndex::IN_HANDLE,
                                });
                                prop = Some(prop_of(whole));
                                break;
                            }
                            // A matrix written as one, or an array, has no
                            // coordinates either.
                            if sel.is_none()
                                && named_entry(name).is_some()
                                && self.holds_no_coordinates(ar, cur_t, e)
                            {
                                return Err(Error::UnknownProp {
                                    name: self.elem_label(cur_t, e),
                                    tag: self.written_tag(cur_t, e),
                                    prop: name.into(),
                                });
                            }
                            // `$m.x2`, `$m.y`: an entry of the value a math
                            // or a math input holds, by the current core's
                            // names (ADR 0041).
                            if sel.is_none()
                                && let Some(k) = named_entry(name)
                                && let Some(n) =
                                    self.held_entries_at(ar, (cur_t, e), after_iface, &steps)
                            {
                                let index = IndexPlan::constant(k);
                                prop = Some(self.held_entry(
                                    index,
                                    n,
                                    (cur_t, e),
                                    display,
                                    &mut entries,
                                )?);
                                break;
                            }
                            // A scalar written as one has no coordinates
                            // (LISTS-1.3, #3241): `$m.x` of `x+1` names nothing.
                            if sel.is_none()
                                && named_entry(name).is_some()
                                && self.holds_scalar(cur_t, e)
                            {
                                return Err(Error::UnknownProp {
                                    name: self.elem_label(cur_t, e),
                                    tag: self.written_tag(cur_t, e),
                                    prop: name.into(),
                                });
                            }
                            // A `<matrix>` has no coordinates: `.x` names
                            // nothing on it (LISTS-1.3, #3241).
                            // A repeat's value, where its `for` writes each
                            // item as a tuple, reads its entry the same way
                            // (LISTS-1.3, #3241). Over what isn't written
                            // so the item's type is settled later, so the
                            // name stays refused.
                            if sel.is_none()
                                && !component_type.def().flags.matrix
                                && let Some(hsel) = component_type.handle_sel().or_else(|| {
                                    (self.iteration_math_item(cur_t, e)
                                        && named_entry(name).is_some_and(|k| {
                                            (self.entries_written_in_for(cur_t))
                                                .is_some_and(|n| k as usize <= n)
                                        }))
                                    .then(|| component_type.default_sel())
                                    .flatten()
                                })
                                && let Some(k) = named_entry(name)
                            {
                                entries.push(EntryIndex {
                                    index: IndexPlan::constant(k),
                                    width: EntryIndex::COORDINATE,
                                });
                                prop = Some(prop_of(hsel));
                                break;
                            }
                            let sel = sel.filter(|_| {
                                use crate::components::values::list::{
                                    is_typed_list, names_nothing,
                                };
                                let own = component_type.canonical_prop(name);
                                // A selection that picks one is no collection
                                // and has no count (CHOICES-1.8); a copy or an
                                // extend of one is as its source (#5392).
                                // So is a sampler of one value, which stands
                                // for that number (#5693).
                                let uncounted = own == "numItems"
                                    && (self.selects_one(cur_t, e)
                                        && (!matches!(
                                            component_type.default_sel(),
                                            Some(PropSel::At(PropAt::List))
                                        ) || self.makes_one_value(ar, cur_t, e, 0))
                                        || component_type.tag().starts_with("sample")
                                            && self.samples_one_as_written(cur_t, e)
                                            && self.makes_one_value(ar, cur_t, e, 0));
                                // The text, LaTeX and math of a selection's
                                // number are that one number's: none where it
                                // picks several, or picks no number (#5224).
                                let shown = || {
                                    matches!(own, "text" | "latex" | "math")
                                        && component_type.shows_its_one_number()
                                        && self.one_pick(ar, cur_t, e).is_some_and(|kind| {
                                            kind != Some(crate::components::EntryKind::Number)
                                        })
                                };
                                // An attribute the core reads is no property
                                // (LISTS-2.3).
                                let unnamed = || {
                                    (component_type.prop_defs().iter())
                                        .find(|p| p.name == own)
                                        .is_some_and(|p| p.unnamed)
                                };
                                // A list's text and its older count name are
                                // no props of it (LISTS-2.3).
                                let of_no_list =
                                    || names_nothing(name) && is_typed_list(component_type);
                                // The style number written on a collect is
                                // for its entries, no property of it
                                // (LISTS-2.3, #3850).
                                let for_entries = || {
                                    own == "styleNumber" && component_type.gathers_components()
                                        // Nor are a running reduction's style number
                                        // and digits, which its results show by:
                                        // each entry's, not the collection's
                                        // (LISTS-2.3).
                                        || matches!(
                                            own,
                                            "styleNumber"
                                                | "displayDigits"
                                                | "displayDecimals"
                                                | "padZeros"
                                        ) && component_type.def().flags.settings_for_entries
                                };
                                // What shows nothing has no `hidden` to read,
                                // nor a `hide` (DIAGNOSTICS-2.7, #5057).
                                let unshown = matches!(own, "hide" | "hidden")
                                    && component_type.tag() == "variantControl";
                                !(uncounted
                                    || unshown
                                    || unnamed()
                                    || of_no_list()
                                    || for_entries()
                                    || shown())
                            });
                            // One that draws one value stands for that number
                            // (CHOICES-1.8): its `value` and its `text` are
                            // the number's, as it is read itself (#5687).
                            if sel.is_none()
                                && matches!(name, "value" | "text")
                                && (component_type.tag().starts_with("sample")
                                    || component_type.tag().starts_with("select"))
                                && matches!(
                                    component_type.default_sel(),
                                    Some(PropSel::At(PropAt::List))
                                )
                                && self.makes_one_value(ar, cur_t, e, 0)
                                && self.one_pick(ar, cur_t, e).is_some_and(|kind| {
                                    kind == Some(crate::components::EntryKind::Number)
                                })
                            {
                                break;
                            }
                            let Some(sel) = sel else {
                                // What some branch lacks names nothing
                                // there, whatever the component of another
                                // branch has (#4602).
                                if after_iface
                                    && let Some(lacks) =
                                        self.nearest_lacking(&steps, &names[i..], m)
                                {
                                    return Err(lacks);
                                }
                                // An older count name is named as written,
                                // not as the count it once was (#5256).
                                let older = name != "text"
                                    && crate::components::values::list::names_nothing(name)
                                    && crate::components::values::list::is_typed_list(
                                        component_type,
                                    );
                                let (name, tag, prop): (String, String, String) = (
                                    self.written_or_label(m, first + i, cur_t, e),
                                    self.written_tag(cur_t, e),
                                    if older {
                                        name.into()
                                    } else {
                                        component_type.canonical_prop(name).into()
                                    },
                                );
                                if component_type.plays(Role::Group)
                                    && !after_iface
                                    && let Some(several) = self.after_several(
                                        cur_t,
                                        &self.outlined(cur_t).elems[e.index()].children,
                                        component_type,
                                        first + i,
                                        d.strings.get(names[i]),
                                        m,
                                    )
                                {
                                    return Err(several);
                                }
                                // Nor a component of a group made from a
                                // reference in error, that error the only
                                // one (DIAGNOSTICS-2.4).
                                if self.group_of_an_error(ar, cur_t, e) {
                                    return Ok(ar.push_ref(RefPlan::nothing(m)));
                                }
                                // An input that repeats its cells is one
                                // component, not a collection of them.
                                let collection = older
                                    || component_type.lists_items()
                                        && !component_type.is_input()
                                        && !in_another_case(component_type, &prop);
                                // A prop of its items, in their spelling,
                                // after a list of values or of objects too
                                // (`$l.x` → `$l[1].x`, LISTS-2.3, #5139).
                                // A group has an error of its own, and one
                                // read through a branch is the branches'.
                                let spelled = (!older
                                    && !after_iface
                                    && (collection || !component_type.plays(Role::Group)))
                                .then(|| {
                                    let written = d.strings.get(names[i]).trim();
                                    self.item_spelled(ar, cur_t, e, component_type, written)
                                })
                                .flatten();
                                return Err(if collection || spelled.is_some() {
                                    self.collection_lacks(
                                        m,
                                        first + i,
                                        cur_t,
                                        e,
                                        spelled.as_deref().unwrap_or(&prop),
                                    )
                                } else {
                                    Error::UnknownProp { name, tag, prop }
                                });
                            };
                            prop = Some(prop_of(sel));
                            break;
                        }
                    }
                }
            }
            // From inside a pick, the index that picked it is behind.
            let picked = match &ar.index_given {
                Some((at, _)) if i == 0 && from.is_some() => d
                    .part_indices(part)
                    .position(|expr| expr.first() == Some(at))
                    .unwrap_or(0),
                _ => 0,
            };
            for expr in d.part_indices(part).skip(picked) {
                // One component stands for the iteration, and a select's one
                // option, the same in every pick, for the select: the index
                // reads into what it holds, through any number of them and
                // groups of one (LISTS-2.4, CHOICES-1.8, #4584).
                for _ in 0..16 {
                    match at {
                        At::Iteration if let Some(x) = self.one_elem(cur_t) => {
                            steps.push(Step::Elem(x));
                            at = At::Elem(x);
                        }
                        // One holding a group of several is told below.
                        At::Elem(e)
                            if prop.is_none()
                                && !after_iface
                                && let Some((b, x)) = self.sole_option(cur_t, e)
                                && self.group_components(b, x).is_none() =>
                        {
                            let picks = Step::Item(Collection::Picks, IndexPlan::constant(1));
                            steps.extend([picks, Step::InOption(b), Step::Elem(x)]);
                            cur_t = b;
                            at = At::Elem(x);
                        }
                        At::Elem(e)
                            if prop.is_none()
                                && !after_iface
                                && steps.iter().any(|s| !matches!(s, Step::Elem(_)))
                                && let Some(x) = self.group_one_elem(cur_t, e)
                                && self.entries_of_original(ar, cur_t, x)? != Some(0) =>
                        {
                            steps.push(Step::Elem(x));
                            at = At::Elem(x);
                        }
                        _ => break,
                    }
                }
                // `$r[2][1]`: an iteration holding one component, a setup
                // aside, stands for it, and the index reads into it
                // (LISTS-2.4, #4713, #4546, #3794).
                // One holding only a `$ref` stands for what that names.
                // Holding several, it has no entries: the index names
                // nothing, an error that says to name the one meant.
                // `$c[1][2]`: an index after an item of a collect whose
                // source alone says what it gathers reads into that item as
                // where it is written, the value its copy has (LISTS-2.4).
                if let At::Elem(e) = at
                    && prop.is_none()
                    && entries.is_empty()
                    && let [.., Step::Elem(c), Step::Item(Collection::Gathered, ip)] = &steps[..]
                    && *c == e
                    && steps[..steps.len() - 1]
                        .iter()
                        .all(|s| matches!(s, Step::Elem(_)))
                    && matches!(
                        self.outlined(cur_t).elems[e.index()].body,
                        Body::Collect { .. }
                    )
                    && let Some(k) = ip.constant_value().and_then(|k| usize::try_from(k).ok())
                    && let Some(found) = self.gathered_members(ar, cur_t, e)
                    && let Some(&(mt, x)) = k.checked_sub(1).and_then(|k| found.get(k))
                    && mt == cur_t
                {
                    steps.truncate(steps.len() - 2);
                    steps.push(Step::Elem(x));
                    at = At::Elem(x);
                }
                if matches!(at, At::Iteration) {
                    let held = self.components(cur_t, &self.outlined(cur_t).children);
                    match held[..] {
                        [Child::Elem(x)] => {
                            steps.push(Step::Elem(*x));
                            at = At::Elem(*x);
                        }
                        [Child::Macro(id)]
                            if self.within_written_iterations(cur_t, &steps)
                                && let Some(to) = self.through_sole_ref(ar, cur_t, *id)? =>
                        {
                            hops += to.hops - 1;
                            after_iface = to.after_iface;
                            (steps, cur_t, at) = (to.steps, to.t, At::Elem(to.e));
                        }
                        [_, _, ..] => {
                            let (pt, pe) = self
                                .outlined(cur_t)
                                .parent
                                .expect("an iteration's template has a parent");
                            let tag = self.written_tag(pt, pe);
                            let index = self.plan_index(ar, t, scope, expr, display)?;
                            return Err(self.index_into_several(m, cur_t, &held, &index, tag, true));
                        }
                        _ => return Err(Error::NotIndexable(display.to_string())),
                    }
                }
                // `$s[2]` of a select of one option that picks one: its pick
                // is that option in every state, so the index reads into the
                // one component the option holds, a setup aside, whatever
                // its type (CHOICES-1.8, #4584, #4728).
                if let At::Elem(e) = at
                    && !after_iface
                    && prop.is_none()
                    && i + 1 == parts.len()
                    && let Some((b, x)) = self.sole_option(cur_t, e)
                {
                    // Holding a group of several, it holds no one component:
                    // an error that says which option.
                    if self.group_components(b, x).is_some() {
                        let Body::Choice(cid) = self.outlined(cur_t).elems[e.index()].body else {
                            unreachable!("a sole option is a select's")
                        };
                        return Err(self.index_into_branches(ar, cur_t, e, cid, display, m));
                    }
                    let picks = Step::Item(Collection::Picks, IndexPlan::constant(1));
                    steps.extend([picks, Step::InOption(b), Step::Elem(x)]);
                    cur_t = b;
                    at = At::Elem(x);
                }
                // One holding only a `$ref`, or a conditional whose one
                // case is always shown holding one, stands for what that
                // names.
                if let At::Elem(e) = at
                    && !after_iface
                    && prop.is_none()
                    && i + 1 == parts.len()
                    && steps.iter().all(|s| matches!(s, Step::Elem(_)))
                    && let Some((b, id)) = self.sole_branch_ref(cur_t, e)
                    && let Some(to) = self.through_sole_ref(ar, b, id)?
                {
                    hops += to.hops - 1;
                    after_iface = to.after_iface;
                    (steps, cur_t, at) = (to.steps, to.t, At::Elem(to.e));
                }
                // `$g[2]`: a group holding one component, a setup aside,
                // stands for it, and the index reads into it, through
                // groups of one (LISTS-2.4, #4584).
                while let At::Elem(e) = at
                    && prop.is_none()
                    && let Some(x) = (self.group_one_elem(cur_t, e))
                        .or_else(|| self.module_one_elem(cur_t, e))
                    // A math written with no entries takes no index: the
                    // group's error, at the reference (NAMES-1.3).
                    && self.entries_of_original(ar, cur_t, x)? != Some(0)
                {
                    // A conditional copying one the group references
                    // (`<group>$cc</group>`, made a copy of it case by
                    // case): the index reads into the one it copies.
                    let followed = match self.outlined(cur_t).elems[x.index()] {
                        Elem {
                            body: Body::Choice(c),
                            extend: Some(p),
                            ..
                        } if self.choice(c).reactive => {
                            let plan = &ar.refs[p.index()];
                            match plan.steps.last() {
                                Some(&Step::Elem(y))
                                    if plan.hops == 0
                                        && plan.prop.is_none()
                                        && plan.entries.is_empty()
                                        && plan
                                            .steps
                                            .iter()
                                            .all(|s| matches!(s, Step::Elem(_))) =>
                                {
                                    Some((plan.steps.clone(), y))
                                }
                                _ => None,
                            }
                        }
                        _ => None,
                    };
                    match followed {
                        Some((path, y)) => {
                            steps = path;
                            at = At::Elem(y);
                        }
                        None => {
                            steps.push(Step::Elem(x));
                            at = At::Elem(x);
                        }
                    }
                }
                // The group reached holds only a reference (`$h[1]` of a group
                // of `$g`, itself a group of `$s`): what that names.
                if let At::Elem(e) = at
                    && !after_iface
                    && prop.is_none()
                    && entries.is_empty()
                    && let Some(x) = self.through_group_of_one_ref(ar, cur_t, e, &mut steps)?
                {
                    at = x;
                }
                // Or a list each case declares by that name.
                if let At::Elem(e) = at
                    && !after_iface
                    && prop.is_none()
                    && entries.is_empty()
                    && steps.iter().all(|s| matches!(s, Step::Elem(_)))
                    && let Some(to) = self.branches_list_in_group(ar, cur_t, e)?
                {
                    after_iface = true;
                    (steps, cur_t, at) = (to.steps, to.t, At::Elem(to.e));
                }
                if let At::Elem(e) = at
                    && self.select_of_nothing(ar, cur_t, e)
                {
                    break 'parts;
                }
                // `$s[1][2]`: a pick whose every option holds one component,
                // of types that join, stands for it, and the index reads
                // into it, through the choice's interface (LISTS-2.4,
                // #3894).
                if let At::SelectPick(cid) = at
                    && let def = self.choice(cid)
                    && !def.branches.is_empty()
                    && def.branches.iter().all(|&b| self.one_elem(b).is_some())
                    && self.branches_type(&def.branches).is_some()
                {
                    let b = def.branches[0];
                    let x = self.one_elem(b).expect("each option holds one");
                    steps.push(Step::Iface(cid, Box::new([])));
                    cur_t = b;
                    at = At::Elem(x);
                    after_iface = true;
                }
                // `$a[1][2]`: an iteration that is a conditional whose cases
                // hold lists of points: the point the element made in each
                // case for it is (#4584).
                if let At::Elem(e) = at
                    && !after_iface
                    && prop.is_none()
                    && entries.is_empty()
                    && !steps.iter().all(|s| matches!(s, Step::Elem(_)))
                    && let Body::Choice(cid) = self.outlined(cur_t).elems[e.index()].body
                    && self.shows_lists_of_points(cid)
                    && let Some(rest) = self.names_after(m, first + i)
                    && let index = self.plan_index(ar, t, scope, expr, display)?
                    && let Some(id) = self.branch_item(ar, cid, &[], &index, &rest, hops, &steps)
                {
                    steps.push(Step::Iface(cid, Box::new([id])));
                    return Ok(ar.push_ref(RefPlan {
                        then: None,
                        hops,
                        steps,
                        prop: None,
                        entries: Vec::new(),
                        display: RefDisplay::Written,
                        node: m,
                    }));
                }
                // `$cc[2]`, `$s[2]`: a conditional, or a select that picks
                // one, whose every branch shows one component of types that
                // join, stands for what it shows, and the index reads into
                // it through the choice's interface (#3163).
                if let At::Elem(e) = at
                    && !after_iface
                    && let Body::Choice(cid) = self.outlined(cur_t).elems[e.index()].body
                    && let def = self.choice(cid)
                    && (def.reactive || def.num_to_select == Some(1))
                    // A conditional with no `<else>` shows nothing at times,
                    // the missing value then (#4584).
                    && !def.branches.is_empty()
                    && def.branches.iter().all(|&b| self.one_elem(b).is_some())
                    // Of any type the branches join in: a scalar takes no
                    // index, the error of any index into one (CHOICES-1.8,
                    // #4584). A select's one option is the same in every
                    // pick, whatever it holds.
                    && self.branches_alike(&def.branches).is_some()
                    // Lists of points are read case by case, below: each is
                    // a point of its own (#4584); not yet in an iteration.
                    && !(steps.iter().all(|s| matches!(s, Step::Elem(_)))
                        && self.shows_lists_of_points(cid))
                {
                    let b = def.branches[0];
                    // A group of one there stands for its component, as
                    // sealing takes it.
                    let mut x = self.one_elem(b).expect("each branch holds one");
                    while let Some(y) = self.group_one_elem(b, x) {
                        x = y;
                    }
                    if !def.reactive {
                        steps.push(Step::Item(Collection::Picks, IndexPlan::constant(1)));
                    }
                    steps.push(Step::Iface(cid, Box::new([])));
                    cur_t = b;
                    at = At::Elem(x);
                    after_iface = true;
                }
                // `$cc[2]` of a conditional each case of which shows a
                // repeat or a select of several, of items that join: the
                // index is each case's, copied case by case (ADR 0143,
                // #4584).
                if let At::Elem(e) = at
                    && !after_iface
                    && let Body::Choice(cid) = self.outlined(cur_t).elems[e.index()].body
                    && self.choice(cid).reactive
                {
                    steps.push(Step::Iface(cid, Box::new([])));
                    if let Some(p) =
                        self.index_each_case(ar, t, scope, hops, &steps, m, first + i, display)?
                    {
                        return Ok(p);
                    }
                    steps.pop();
                }
                // `$cc[2]` where a branch holds nothing: the index is each
                // other branch's, read through the elements made for it,
                // and names nothing while that one is shown (#5514).
                if let At::Elem(e) = at
                    && !after_iface
                    && prop.is_none()
                    && d.part_indices(part).count() == 1
                    && let Body::Choice(cid) = self.outlined(cur_t).elems[e.index()].body
                    && self.nothing_in_some(cid)
                    && let Some(rest) = self.names_after(m, first + i)
                    && let index = self.plan_index(ar, t, scope, expr, display)?
                    && let Some(id) = self.branch_item(ar, cid, &[], &index, &rest, hops, &steps)
                {
                    let (branch, shown) = if self.choice(cid).reactive {
                        ("case", "shown")
                    } else {
                        steps.push(Step::Item(Collection::Picks, IndexPlan::constant(1)));
                        ("option", "picked")
                    };
                    steps.push(Step::Iface(cid, Box::new([id])));
                    let message = format!(
                        "'${}' names nothing while the {branch} {shown} holds nothing: it shows a blank then",
                        d.macro_written(m)
                    );
                    ar.warn(self.extend_mark(m), "doenet-i0054", &message);
                    return Ok(ar.push_ref(RefPlan {
                        then: None,
                        hops,
                        steps,
                        prop: None,
                        entries: Vec::new(),
                        display: RefDisplay::Written,
                        node: m,
                    }));
                }
                // `$cc[2]` of a conditional whose cases don't each hold one
                // component of one type: an error at the reference, decided
                // at load whatever is shown (CHOICES-1.8, `doenet-e0095`).
                if let At::Elem(e) = at
                    && !after_iface
                    && let Body::Choice(cid) = self.outlined(cur_t).elems[e.index()].body
                    && let def = self.choice(cid)
                    && !def.branches.is_empty()
                    && ((def.reactive
                        && !(def.branches.iter().all(|&b| self.one_elem(b).is_some())
                            && self.branches_one_type(&def.branches).is_some()))
                        // A select that picks one stands for its pick too
                        // (CHOICES-1.8): its options must hold one each, of
                        // types that join.
                        || (def.num_to_select == Some(1)
                            && !(def.branches.iter().all(|&b| self.one_elem(b).is_some())
                                && self.branches_one_type(&def.branches).is_some())))
                {
                    return Err(self.index_into_branches(ar, cur_t, e, cid, display, m));
                }
                let At::Elem(e) = at else {
                    if let At::SelectPick(cid) = at
                        && let k = d
                            .part_indices(part)
                            .position(|x| std::ptr::eq(x, expr))
                            .unwrap_or(0)
                        && let Some(e) =
                            self.after_branches_of_several(ar, cid, first + i, Some(k), true, m)
                    {
                        return Err(e);
                    }
                    // Into unlike options: what the element made in each
                    // for it reads (#3894).
                    if let At::SelectPick(cid) = at
                        && let Some(rest) = self.names_after(m, first + i)
                        && let index = self.plan_index(ar, t, scope, expr, display)?
                        && let Some(id) =
                            self.branch_item(ar, cid, &[], &index, &rest, hops, &steps)
                    {
                        steps.push(Step::Iface(cid, Box::new([id])));
                        return Ok(ar.push_ref(RefPlan {
                            then: None,
                            hops,
                            steps,
                            prop: None,
                            entries: Vec::new(),
                            display: RefDisplay::Written,
                            node: m,
                        }));
                    }
                    if matches!(at, At::SelectPick(_)) {
                        return Err(Error::Banned(format!(
                            "'${display}' reaches into a select's option by position; name the content and use $s[k].name"
                        )));
                    }
                    return Err(Error::NotIndexable(display.to_string()));
                };
                // An index into a collect that gathers nothing, in error:
                // that error is the one cause, and the reference shows the
                // blank (DIAGNOSTICS-2.4, #4671).
                if self.collects_nothing(cur_t, e) {
                    // Or made from one that gathers, and not settled yet.
                    if let Some(x) = self.collect_it_extends(ar, cur_t, e)
                        && matches!(steps.last(), Some(Step::Elem(last)) if *last == e)
                    {
                        let ip = self.plan_index(ar, t, scope, expr, display)?;
                        steps.pop();
                        steps.push(Step::Elem(x));
                        steps.push(Step::Item(Collection::Gathered, ip));
                        at = At::Elem(x);
                        continue;
                    }
                    return Ok(ar.push_ref(RefPlan::nothing(m)));
                }
                // `$p[2]`: a coordinate of a point (a `<math>` may be one).
                let ek = self.outlined_elem(cur_t, e)?.component_type;
                // A set has no entries, and a matrix's value takes two
                // indices, a row then an entry (NAMES-1.3, #4547).
                if ek.holds_a_set() && prop.is_none() && entries.is_empty() {
                    return Err(Error::NotIndexable(display.to_string()));
                }
                if ek.def().flags.matrix && entries.iter().filter(|x| x.in_handle()).count() >= 2 {
                    return Err(Error::NotIndexable(display.to_string()));
                }
                // `$pl[2][1]`: a coordinate of an entry of a list of points,
                // as of the point alone (LISTS-2.3, #4546).
                if point_entry {
                    return Err(Error::PathTooDeep(display.to_string()));
                }
                if prop.is_none()
                    && entries.is_empty()
                    && matches!(steps.last(), Some(Step::Item(Collection::ListPoints, _)))
                    && let row = list_row_type(ek)
                    && let Some(dsel @ PropSel::Parts { .. }) = row.default_sel()
                {
                    if i + 1 != parts.len() {
                        return Err(Error::PathTooDeep(display.to_string()));
                    }
                    let index = self.plan_entry_index(ar, t, scope, expr, display)?;
                    let parts_of = dsel.parts();
                    self.entry_written(&index, parts_of.len(), cur_t, e, display)?;
                    point_entry = true;
                    prop = Some(RefProp::of(
                        row,
                        match index.entry_in(parts_of.len()) {
                            Some(k) => PropSel::At(PropAt::Position(parts_of[k - 1] as usize)),
                            None => {
                                entries.push(EntryIndex { index, width: 1 });
                                dsel
                            }
                        },
                    ));
                    continue;
                }
                // `$m[2]` of a math holding its entries: that entry's cell
                // (ADR 0064 §1).
                if prop.is_none()
                    && let Some(n) = self.held_entries_at(ar, (cur_t, e), after_iface, &steps)
                {
                    if i + 1 != parts.len() {
                        return Err(Error::PathTooDeep(display.to_string()));
                    }
                    let index = self.plan_entry_index(ar, t, scope, expr, display)?;
                    prop = Some(self.held_entry(index, n, (cur_t, e), display, &mut entries)?);
                    held_entry = true;
                    continue;
                }
                // `$m[2][1]`: an entry inside the value an entry a math
                // holds (a tuple of tuples), a projection inside its handle
                // (#3163, ADR 0041, decision 2).
                if held_entry {
                    if i + 1 != parts.len() {
                        return Err(Error::PathTooDeep(display.to_string()));
                    }
                    let index = self.plan_entry_index(ar, t, scope, expr, display)?;
                    // Past the entries it is written with, each index
                    // before it a literal (`$tt[1][3]`, DIAGNOSTICS-2.7).
                    let path: Option<Vec<usize>> = entries
                        .iter()
                        .map(|x| {
                            x.index
                                .constant_value()
                                .filter(|&k| k >= 1)
                                .map(|k| k as usize)
                        })
                        .collect();
                    if let Some(path) = path
                        && !path.is_empty()
                        && let Some(n) = self.written_entries_at(ar, cur_t, e, &path)
                    {
                        let r = self.entry_written_at(&index, n, cur_t, e, display, &path);
                        self.at_reference(ar, m, r)?;
                    }
                    entries.push(EntryIndex {
                        index,
                        width: EntryIndex::INSIDE,
                    });
                    continue;
                }
                // `$a.submittedResponses.ci[2]`: an entry of what a choice
                // input selecting several records, the text of the choice
                // at that place (#3706), read below from the response.
                if prop.is_none()
                    && responses_from.is_some()
                    && matches!(ek.response(), Some(ResponseKind::Index(_)))
                    && let Some(vsel) = ek.resolve_prop("selectedValue")
                {
                    if i + 1 != parts.len() {
                        return Err(Error::PathTooDeep(display.to_string()));
                    }
                    let index = self.plan_entry_index(ar, t, scope, expr, display)?;
                    entries.push(EntryIndex { index, width: 1 });
                    prop = Some(RefProp::of(ek, vsel));
                    continue;
                }
                // `$m[2]`, `$m[1][2]`: an entry of the value a math or a
                // math input holds, entry then entry, a projection inside
                // its handle (ADR 0041, decisions 2 and 3).
                // A math value (a repeat's item over a math list, ADR
                // 0041) holds one alike.
                let hsel = ek.handle_sel().or_else(|| {
                    ek.plays(Role::MathValue)
                        .then(|| ek.default_sel())
                        .flatten()
                });
                if let Some(hsel) = hsel
                    && (prop.is_none() || entries.last().is_some_and(EntryIndex::in_handle))
                {
                    if i + 1 != parts.len() {
                        return Err(Error::PathTooDeep(display.to_string()));
                    }
                    let index = self.plan_entry_index(ar, t, scope, expr, display)?;
                    // A literal index past the entries it is written
                    // with (DIAGNOSTICS-2.7, ADR 0105 §3).
                    // After an interface name, the first branch's entries
                    // are not every branch's: an error only where no
                    // branch has the entry.
                    if prop.is_none()
                        && let Some(n) = self.written_entries(ar, cur_t, e)
                        && let Err(error) = self.entry_written(&index, n, cur_t, e, display)
                        && !(after_iface && self.some_branch_has_entry(ar, &steps, &index))
                    {
                        self.unless_it_changes(ar, m, (cur_t, e), Err(error))?;
                    }
                    // An entry inside one (`$tt[1][3]`), each index before
                    // it a literal (#3075).
                    let path: Option<Vec<usize>> = entries
                        .iter()
                        .map(|x| match x.index.constant_value() {
                            Some(k) if k >= 1 && x.in_handle() => Some(k as usize),
                            _ => None,
                        })
                        .collect();
                    if prop == Some(RefProp::of(ek, hsel))
                        && let Some(path) = path
                        && !path.is_empty()
                        && let Some(n) = self.written_entries_at(ar, cur_t, e, &path)
                    {
                        let r = self.entry_written_at(&index, n, cur_t, e, display, &path);
                        self.at_reference(ar, m, r)?;
                    }
                    entries.push(EntryIndex {
                        index,
                        width: self.width_inside(ar, cur_t, e, &entries),
                    });
                    prop = Some(RefProp::of(ek, hsel));
                    continue;
                }
                // `$l[k][j]`: an entry inside the value an entry of a value
                // list holds, a projection inside its handle (ADR 0041,
                // decisions 2 and 3), as of a math.
                if let Some(RefProp {
                    sel: PropSel::At(PropAt::List),
                    ..
                }) = prop
                    && ek.list_width() == 1
                    && entries
                        .last()
                        .is_some_and(|x| x.width == 1 || x.in_handle())
                {
                    if i + 1 != parts.len() {
                        return Err(Error::PathTooDeep(display.to_string()));
                    }
                    let index = self.plan_entry_index(ar, t, scope, expr, display)?;
                    // A number, a text or a boolean has no entries
                    // (`$nl[2][1]`, NAMES-1.3, DIAGNOSTICS-2.7, #3816).
                    if let Some(
                        crate::components::EntryKind::Number
                        | crate::components::EntryKind::Text
                        | crate::components::EntryKind::Boolean,
                    ) = ek.list_entry()
                    {
                        let written = self.dast.macro_written(m);
                        let entry = written.rfind('[').map_or(&written[..], |at| &written[..at]);
                        return Err(match index.constant_value() {
                            Some(k) => Error::NoEntry {
                                display: entry.to_string(),
                                entry: k,
                                referent: format!("${entry}"),
                                has: crate::error::Holds::OneValue,
                            },
                            None => Error::NotIndexable(entry.to_string()),
                        });
                    }
                    // Past the entries of the tuple its entry is written
                    // as (`$tl[2][3]` of `(1,2) (3,4)`, DIAGNOSTICS-2.7).
                    let path: Option<Vec<usize>> = entries
                        .iter()
                        .map(|x| usize::try_from(x.index.constant_value()?).ok())
                        .collect();
                    if let Some(path) = path
                        && let [k, inside @ ..] = &path[..]
                        && let Some(n) = self.written_item_entries(ar, cur_t, e, *k, inside)
                    {
                        let r = self.entry_written_at(&index, n, cur_t, e, display, &path);
                        self.at_reference(ar, m, r)?;
                    }
                    entries.push(EntryIndex {
                        index,
                        width: EntryIndex::INSIDE,
                    });
                    continue;
                }
                // A group given by reference in a `<shuffle>` tells whether it
                // is one of several once its clones are made (#3894).
                if prop.is_none() && ek.orders_by_draw() {
                    let waits = self.elem_children(cur_t, e).into_iter().find(|&y| {
                        let el = self.elem(cur_t, y);
                        el.clones_pending
                            && el.node == NodeId::NONE
                            && el.component_type.plays(Role::Group)
                    });
                    if let Some(y) = waits {
                        return Err(Error::AwaitsClones {
                            template: cur_t.get(),
                            elem: y.get(),
                        });
                    }
                }
                // `$s[k]` of a `<sort>` or `<shuffle>` of components
                // (LISTS-2.5): the component it shows `k`-th, its child at the
                // position its `componentOrder` holds there.
                if prop.is_none()
                    && let Some(order) = self.orders_components(cur_t, e)
                {
                    let index = self.plan_entry_index(ar, t, scope, expr, display)?;
                    let items = self.items_shuffled(ar, cur_t, e).map(|x| x.len());
                    if index.constant_value().is_none() && items.is_none() {
                        return Err(Error::DynamicIndex(display.to_string()));
                    }
                    if let Some(n) = items
                        && index.constant_value().is_some()
                        && index.entry_in(n).is_none()
                    {
                        return Err(Error::NoEntry {
                            display: display.to_string(),
                            entry: index.constant_value().unwrap_or_default(),
                            referent: self.elem_label(cur_t, e),
                            has: crate::error::Holds::Items(n),
                        });
                    }
                    let q = ar.push_ref(RefPlan {
                        then: None,
                        hops,
                        steps: steps.clone(),
                        prop: Some(RefProp::of(ek, order)),
                        entries: vec![EntryIndex { index, width: 1 }],
                        display: RefDisplay::Written,
                        node: m,
                    });
                    steps.push(Step::Item(
                        Collection::Items,
                        IndexPlan {
                            terms: vec![IndexTerm::Cell(q, false)],
                        },
                    ));
                    continue;
                }
                // `$l[k].hide`: a property of an entry the author wrote as
                // a component, at a literal place among the list's
                // children, is that component's (LISTS-1.5); and `$l[k]`
                // alone, of one that writes its `hide`, a reference to it,
                // hidden while it is (#2982). Not a sort's or a shuffle's,
                // whose `k`-th entry is the child the run puts there: a
                // property after it is the entry's (#4502).
                if prop.is_none()
                    && !ek.def().flags.takes_no_whole_write
                    && let Some(kids) = self.authored_entries(cur_t, e)
                    && let Some(k) = self
                        .plan_index(ar, t, scope, expr, display)?
                        .entry_in(kids.len())
                    && let WrittenEntry::Component(x) = kids[k - 1]
                    && (i + 1 < parts.len() || {
                        // Not a sort's or a shuffle's, whose entries are
                        // its children in another order.
                        let node = self.outlined(cur_t).elems[x.index()].node;
                        node != NodeId::NONE && self.dast.attr_peek(node, "hide").is_some()
                    })
                {
                    ar.list_entries.insert(m);
                    steps.push(Step::Elem(x));
                    at = At::Elem(x);
                    continue;
                }
                // `$l[k]`: an entry of a value list (ADR 0041), whose
                // count only the build knows.
                // So is one of a list of points whose count is a cell.
                let live_points =
                    ek.lists_points() && ek.live_len().is_some() && !ek.holds_list_points();
                if let Some(dsel @ PropSel::At(PropAt::List)) = ek.default_sel()
                    && (ek.list_width() == 1 || live_points)
                {
                    // One value picked or sampled is that value, a scalar:
                    // an index into it names nothing (#4547).
                    if prop.is_none() && entries.is_empty() && self.makes_one_value(ar, cur_t, e, 0)
                    {
                        return Err(Error::NotIndexable(display.to_string()));
                    }
                    // A sort or a shuffle of points holds points, two
                    // cells an entry: `$s[k]` is the `k`-th point, and
                    // `$s[k].x` its coordinate (LISTS-2.3, #4313).
                    let points =
                        prop.is_none() && (live_points || self.orders_points(ar, cur_t, e, 0));
                    // `$s[k].x`: its coordinate, read by the name after it.
                    let coord_next = points
                        && i + 2 == parts.len()
                        && names
                            .get(i + 1)
                            .is_some_and(|&n| point_coord(self.dast.strings.get(n)).is_some());
                    // `$l[k].value[j]`: inside the entry, read by the
                    // indices after it (#4378).
                    let value_next = !points
                        && i + 2 == parts.len()
                        && self.dast.strings.get(names[i + 1]).trim() == "value"
                        && self.dast.part_indices(parts[i + 1]).next().is_some();
                    // `$s[k].anchor`: where the row a sort or a shuffle
                    // makes for its `k`-th entry is drawn, which a drag of
                    // that row moves (#4378).
                    if !points
                        && prop.is_none()
                        && entries.is_empty()
                        && i + 2 == parts.len()
                        && self.made_row_type(cur_t, e).is_some()
                        && self.literal_operands(ar, cur_t, e)
                        && self.dast.part_indices(parts[i + 1]).next().is_none()
                        && ["anchor", "anchorX", "anchorY", "draggable"]
                            .iter()
                            .any(|a| {
                                self.dast
                                    .strings
                                    .get(names[i + 1])
                                    .trim()
                                    .eq_ignore_ascii_case(a)
                            })
                    {
                        let ip = self.plan_index(ar, t, scope, expr, display)?;
                        steps.push(Step::Item(Collection::ListPoints, ip));
                        continue;
                    }
                    if prop.is_some() || (i + 1 != parts.len() && !coord_next && !value_next) {
                        return Err(Error::PathTooDeep(display.to_string()));
                    }
                    let index = self.plan_entry_index(ar, t, scope, expr, display)?;
                    let width = if points { 2 } else { 1 };
                    entries.push(EntryIndex { index, width });
                    prop = Some(RefProp::of(ek, dsel));
                    continue;
                }
                // Its entries: its default prop's parts (a point's two), else
                // its `coords` (a tuple's, whose default is its value, #3417).
                if let Some(dsel @ PropSel::Parts { .. }) = ek
                    .default_sel()
                    .filter(|s| matches!(s, PropSel::Parts { .. }))
                    .or_else(|| ek.resolve_prop("coords"))
                {
                    if prop.is_some() || i + 1 != parts.len() {
                        return Err(Error::PathTooDeep(display.to_string()));
                    }
                    let index = self.plan_entry_index(ar, t, scope, expr, display)?;
                    let parts_of = dsel.parts();
                    // As many entries as its text has (a math held as a
                    // tuple), else its parts (a point's two): a literal
                    // past them can never give anything (DIAGNOSTICS-2.7).
                    let n = self.written_entries(ar, cur_t, e).unwrap_or(parts_of.len());
                    self.entry_written(&index, n, cur_t, e, display)?;
                    // A literal in range is that coordinate; any other
                    // index is an entry of them, the missing value when it
                    // names none (ADR 0041).
                    prop = Some(RefProp::of(
                        ek,
                        match index.entry_in(n) {
                            Some(k) => PropSel::At(PropAt::Position(parts_of[k - 1] as usize)),
                            None => {
                                entries.push(EntryIndex { index, width: 1 });
                                dsel
                            }
                        },
                    ));
                    continue;
                }
                // `$l[2]` of a list of components (LISTS-2.5): its item
                // at that place, a list of components in it flattened
                // (LISTS-2.5); a literal index only.
                if prop.is_none() && ek.plays(Role::ItemList) {
                    // Of one made from a name the cases of a conditional
                    // declare: that item of the case shown (#3840).
                    if let Some((x, cid)) = self.cases_listed(cur_t, e) {
                        let mut steps = steps.clone();
                        steps.push(Step::Elem(x));
                        steps.push(Step::Iface(cid, Box::new([])));
                        if let Some(p) =
                            self.index_each_case(ar, t, scope, hops, &steps, m, first + i, display)?
                        {
                            return Ok(p);
                        }
                    }
                    let mut index = self.plan_index(ar, t, scope, expr, display)?;
                    let items = self.list_items(cur_t, e);
                    // The copy a `$s` of a sort of components becomes there,
                    // as many items as it orders, isn't made yet.
                    for c in &items {
                        if let Child::Macro(id) = *c {
                            let node = self.outlined(cur_t).ref_children[id.index()].node;
                            let q = self.plan_ref_naming(ar, cur_t, e, node)?;
                            if ar.refs[q.index()].prop.is_none()
                                && self
                                    .static_target(ar, cur_t, q)
                                    .is_some_and(|(rt, x)| self.orders_components(rt, x).is_some())
                            {
                                return Err(Error::AwaitsClones {
                                    template: cur_t.get(),
                                    elem: e.get(),
                                });
                            }
                        }
                    }
                    // An item a repeat or a select among them makes: its
                    // iteration or its pick (LISTS-2.5).
                    match self.item_made_by(cur_t, &items, &index) {
                        ItemMade::Iteration(x, template, ip) => {
                            steps.push(Step::Elem(x));
                            steps.push(Step::Iter(ip));
                            cur_t = template;
                            at = At::Iteration;
                            continue;
                        }
                        ItemMade::Pick(x, cid, ip) => {
                            steps.push(Step::Elem(x));
                            steps.push(Step::Item(Collection::Picks, ip));
                            at = At::SelectPick(cid);
                            continue;
                        }
                        ItemMade::Gathered(x, ip) => {
                            steps.push(Step::Elem(x));
                            steps.push(Step::Item(Collection::Gathered, ip));
                            at = At::Elem(x);
                            continue;
                        }
                        ItemMade::Ordered(x, order, index) => {
                            steps.push(Step::Elem(x));
                            let of = self.outlined(cur_t).elems[x.index()].component_type;
                            let q = ar.push_ref(RefPlan {
                                then: None,
                                hops,
                                steps: steps.clone(),
                                prop: Some(RefProp::of(of, order)),
                                entries: vec![EntryIndex { index, width: 1 }],
                                display: RefDisplay::Written,
                                node: m,
                            });
                            steps.push(Step::Item(
                                Collection::Items,
                                IndexPlan {
                                    terms: vec![IndexTerm::Cell(q, false)],
                                },
                            ));
                            at = At::Elem(x);
                            continue;
                        }
                        ItemMade::PastAll(n) => {
                            let k = index.constant_value().unwrap_or_default();
                            return Err(Error::NoEntry {
                                display: display.to_string(),
                                entry: k,
                                referent: self.elem_label(cur_t, e),
                                has: crate::error::Holds::Items(usize::try_from(n).unwrap_or(0)),
                            });
                        }
                        ItemMade::NotCounted => {
                            return Err(Error::Unsupported(format!(
                                "'${display}': an index into a <list> past a repeat whose count only the run knows"
                            )));
                        }
                        ItemMade::Written(k) => {
                            index = IndexPlan::constant(k);
                        }
                        ItemMade::NoneMade => {}
                    }
                    // An index only the run decides: one of its children,
                    // as the build counts them, where they are its items.
                    let Some(k) = index.constant_value() else {
                        let flat = items.len()
                            == self.outlined(cur_t).elems[e.index()]
                                .children
                                .iter()
                                .filter(|c| !matches!(c, Child::Text(_)))
                                .count();
                        if !flat {
                            return Err(Error::DynamicIndex(display.to_string()));
                        }
                        steps.push(Step::Item(Collection::Items, index));
                        continue;
                    };
                    let item = usize::try_from(k)
                        .ok()
                        .and_then(|k| k.checked_sub(1))
                        .and_then(|k| items.get(k).cloned());
                    ar.list_entries.insert(m);
                    match item {
                        Some(Child::Elem(x)) => {
                            steps.push(Step::Elem(x));
                            at = At::Elem(x);
                            item_of = Some((cur_t, e, x));
                        }
                        // An item written as a reference: what it names,
                        // from the list: an element of the template the
                        // path is in, an iteration of a repeat there, or an
                        // entry of what orders components (#5331).
                        Some(Child::Macro(id)) => {
                            let node = self.outlined(cur_t).ref_children[id.index()].node;
                            let q = self.plan_ref_naming(ar, cur_t, e, node)?;
                            let plan = &ar.refs[q.index()];
                            let plain = plan.hops == 0
                                && plan.prop.is_none()
                                && plan.entries.is_empty()
                                && steps.iter().all(|s| matches!(s, Step::Elem(_)));
                            let named = plain
                                .then(|| self.named_by_steps(cur_t, &plan.steps))
                                .flatten();
                            let Some((into, x)) = named else {
                                return Err(Error::Unsupported(format!(
                                    "'${display}' names an item of a <list> that is a reference to no one component"
                                )));
                            };
                            // Its indices are read from where the list is.
                            steps = steps_from_below(ar, q, hops);
                            item_of = x.map(|x| (cur_t, e, x));
                            at = match (steps.last(), x) {
                                (Some(Step::Iter(_)), _) | (_, None) => At::Iteration,
                                (_, Some(x)) => At::Elem(x),
                            };
                            cur_t = into;
                        }
                        // Past its items (DIAGNOSTICS-2.7).
                        _ => {
                            return Err(Error::NoEntry {
                                display: display.to_string(),
                                entry: k,
                                referent: self.elem_label(cur_t, e),
                                has: crate::error::Holds::Items(items.len()),
                            });
                        }
                    }
                    continue;
                }
                // The step's kind is the body's (ADR 0032, decision 5): the
                // build walks what the kind says and asks no type.
                match self.outlined(cur_t).elems[e.index()].body {
                    Body::Repeat { template } => {
                        let ip = self.plan_index(ar, t, scope, expr, display)?;
                        // Past the iterations its DoenetML fixes: an error
                        // at the reference (DIAGNOSTICS-2.7).
                        if let Some(n) = self.written_iterations(cur_t, e)
                            && let Some(k) = ip.constant_value()
                            && k > n
                        {
                            let has =
                                crate::error::Holds::Iterations(usize::try_from(n).unwrap_or(0));
                            let error = self.past_made(m, cur_t, e, k, has);
                            self.at_reference(ar, m, Err(error))?;
                            return Ok(self.nothing(ar, m));
                        }
                        // An index that an iteration's position gives,
                        // past them in an iteration the DoenetML fixes:
                        // an error at the reference, at the load
                        // (DIAGNOSTICS-2.7, #3853).
                        if let Some(n) = self.written_iterations(cur_t, e)
                            && let Some(k) = self.largest_index(t, &ip)
                            && k > n
                        {
                            let has =
                                crate::error::Holds::Iterations(usize::try_from(n).unwrap_or(0));
                            ar.error_at(m, &self.past_made(m, cur_t, e, k, has));
                        }
                        steps.push(Step::Iter(ip));
                        cur_t = template;
                        at = At::Iteration;
                    }
                    // An item of a collect is no collect (`$c[1][1]`).
                    Body::Collect { .. }
                        if matches!(steps.last(), Some(Step::Item(Collection::Gathered, _))) =>
                    {
                        return Err(Error::NotIndexable(display.to_string()));
                    }
                    // A collect's item: still that component.
                    Body::Collect { .. } => {
                        let ip = self.plan_index(ar, t, scope, expr, display)?;
                        steps.push(Step::Item(Collection::Gathered, ip));
                    }
                    Body::Choice(cid)
                        if !self.choice(cid).reactive && (!after_iface || iface_single) =>
                    {
                        let ip = self.plan_index(ar, t, scope, expr, display)?;
                        // Which option a pick is comes from the seed, not a
                        // cell.
                        if ip.is_dynamic() {
                            return Err(Error::DynamicIndex(display.to_string()));
                        }
                        // Named in a pick, one that picks one stands for the
                        // component it shows, which has no picks to index.
                        if after_iface && self.choice(cid).num_to_select == Some(1) {
                            let ty = self.branches_type(&self.choice(cid).branches);
                            if ty.is_some_and(|ty| {
                                matches!(
                                    crate::components::PropType::Is(ty).value_kind(),
                                    Some(ValueKind::Text | ValueKind::Number | ValueKind::Boolean)
                                )
                            }) {
                                return Err(Error::NotIndexable(display.to_string()));
                            }
                            return Err(Error::Unsupported(format!(
                                "'${display}' is an index into the one pick of a <select> in an option: name what its options hold, and index that"
                            )));
                        }
                        // A select of one pick is what it shows, so a name
                        // after an index into it reads into the pick
                        // (CHOICES-1.5): every option must hold one
                        // component, all of one type (row 177).
                        let def = self.choice(cid);
                        if def.num_to_select == Some(1)
                            && def.follows.is_none()
                            && i + 1 < parts.len()
                            && !(def.branches.iter().all(|&b| self.one_elem(b).is_some())
                                && self.branches_type(&def.branches).is_some())
                        {
                            return Err(Error::Unsupported(format!(
                                "'${display}' reads into the pick of a select of one, so every option must hold one component, all of one type: name the content and use $s.name"
                            )));
                        }
                        // A literal index past the picks a written count
                        // makes names nothing in any state: an error at the
                        // reference (DIAGNOSTICS-2.7, #3075). Written as
                        // content, it is boxed; in a tag's attribute, the
                        // tag is still made, reading the blank.
                        // A select of one pick stands for what it shows, so
                        // an index into it reads into the pick (LISTS-2.4):
                        // no count of picks bounds it.
                        if let Some(n) = def.num_to_select.filter(|&n| n >= 2)
                            && let Some(k) = ip.constant_value()
                            && k > i64::from(n)
                        {
                            let has = crate::error::Holds::Picks(n as usize);
                            let error = self.past_made(m, cur_t, e, k, has);
                            self.at_reference(ar, m, Err(error))?;
                            return Ok(self.nothing(ar, m));
                        }
                        // Likewise past them in an iteration whose
                        // position gives the index (#3853).
                        if let Some(n) = def.num_to_select.filter(|&n| n >= 2)
                            && let Some(k) = self.largest_index(t, &ip)
                            && k > i64::from(n)
                        {
                            let has = crate::error::Holds::Picks(n as usize);
                            ar.error_at(m, &self.past_made(m, cur_t, e, k, has));
                        }
                        steps.push(Step::Item(Collection::Picks, ip));
                        at = At::SelectPick(cid);
                    }
                    _ if self.outlined(cur_t).elems[e.index()]
                        .component_type
                        .holds_list_points() =>
                    {
                        let ip = self.plan_index(ar, t, scope, expr, display)?;
                        steps.push(Step::Item(Collection::ListPoints, ip));
                    }
                    // A spreadsheet's cells are indexed through `cells`, a
                    // solver's solutions through `solutions`, as the
                    // current core's `indexThroughProperty` says.
                    _ if let Some(through) =
                        index_through(self.outlined(cur_t).elems[e.index()].component_type) =>
                    {
                        let written = display.to_string();
                        let base = written.split('[').next().unwrap_or(&written).to_string();
                        return Err(Error::IndexThroughProp(
                            written,
                            self.outlined(cur_t).elems[e.index()]
                                .component_type
                                .tag()
                                .to_string(),
                            through.into(),
                            base,
                        ));
                    }
                    // A solveEquations' solutions are indexed through
                    // `solutions` (LISTS-1.3).
                    _ if let Some(prop) =
                        crate::components::operators::solve_equations::entries_through(
                            self.outlined(cur_t).elems[e.index()].component_type,
                        ) =>
                    {
                        let written = display.to_string();
                        let base = written.split('[').next().unwrap_or(&written).to_string();
                        return Err(Error::IndexThroughProp(
                            written,
                            self.outlined(cur_t).elems[e.index()]
                                .component_type
                                .tag()
                                .to_string(),
                            prop.into(),
                            base,
                        ));
                    }
                    // A group of several, written or made from an
                    // iteration: say what it holds.
                    _ if let Some(held) = self.group_components(cur_t, e) => {
                        let index = self.plan_index(ar, t, scope, expr, display)?;
                        let tag = self.written_tag(cur_t, e);
                        return Err(self.index_into_several(m, cur_t, &held, &index, tag, false));
                    }
                    // A group made from a reference in error holds
                    // nothing, and an index after it is the blank, that
                    // error the only one (DIAGNOSTICS-2.4, LISTS-2.4).
                    _ if self.group_of_an_error(ar, cur_t, e) => {
                        return Ok(ar.push_ref(RefPlan::nothing(m)));
                    }
                    // A component with no value and no entries. A group of
                    // one passes the index to it (NAMES-1.3), and a
                    // collect or a repeat has items.
                    // A `<list>` read before it settles as a typed list
                    // (an extend planned while outlining, `<repeat
                    // extend="$l[2]"/>`) names an entry, a value: the tag
                    // made from it says so (COPIES-2.4, #4992).
                    _ if crate::components::values::list::is_list(
                        self.outlined(cur_t).elems[e.index()].component_type,
                    ) =>
                    {
                        return Err(Error::Unsupported(format!(
                            "'${display}': an entry of a <list> read before its type is settled"
                        )));
                    }
                    _ if {
                        let ty = self.outlined(cur_t).elems[e.index()].component_type;
                        ty.default_sel().is_none()
                            && !ty.plays(Role::Group)
                            && ty.structure_kind().is_none()
                    } =>
                    {
                        return Err(Error::IndexSelectsNothing {
                            reference: self.dast.reference_written(m),
                            tag: self.written_tag(cur_t, e),
                        });
                    }
                    _ => return Err(Error::NotIndexable(display.to_string())),
                }
            }
        }
        // The item of a repeat over objects is chosen among them cell by
        // cell, which a list of the object's (its vertices) is not: refused,
        // not a blank (#3825).
        // So is the whole of one where the items are drawn one by one, as
        // each may have its own count; an entry of it is read.
        let whole_of_several = matches!(steps.last(), Some(Step::Iface(cid, _))
            if self.choice(*cid).by_iteration && self.choice(*cid).branches.len() > 1)
            && entries.is_empty()
            && matches!(prop, Some(RefProp { sel: PropSel::At(PropAt::List), of })
                if of.entry_row().is_none());
        if whole_of_several
            || matches!(steps.last(), Some(&Step::Elem(x)) if x == ElemId::new(0))
                && self.settled.chosen_items.contains(&cur_t)
                && (!entries.is_empty()
                    || matches!(prop, Some(RefProp { sel: PropSel::At(at), .. })
                    if !matches!(at, PropAt::Position(_))))
        {
            return Err(Error::Unsupported(format!(
                "'${display}' reads a list of the item of a <repeat> over several components"
            )));
        }
        // The input a field with an index reaches: its response, the one
        // that iteration holds, or the answer's own (ANSWERS-1.2).
        if let Some((answer_t, answer, submitted, n)) = responses_from {
            let none = || Error::NoResponse(display.to_string());
            // A literal index below 1 names no response (#3706).
            if entries
                .iter()
                .any(|x| x.index.constant_value().is_some_and(|k| k < 1))
            {
                return Err(none());
            }
            let At::Elem(x) = at else {
                return Err(none());
            };
            // An index on the input (`.mi[2]`) is an entry of its value, an
            // entry of the response: the one it names of the list it
            // records (#3706).
            let value_entry = !entries.is_empty()
                && prop.as_ref().is_some_and(|p| {
                    let x_ty = self.outlined(cur_t).elems[x.index()].component_type;
                    x_ty.resolve_prop("value")
                        .or_else(|| {
                            matches!(x_ty.response(), Some(ResponseKind::Index(_)))
                                .then(|| x_ty.resolve_prop("selectedValue"))
                                .flatten()
                        })
                        .is_some_and(|v| p.sel == v)
                });
            if !value_entry && (prop.is_some() || !entries.is_empty()) {
                return Err(none());
            }
            // One value has no entry, not itself nor a blank.
            if value_entry && self.holds_one_entry(ar, cur_t, x) {
                return Err(none());
            }
            let name = if submitted { "submitted" } else { "response" };
            let r = match self.settled.iteration_responses.get(&(cur_t, x)) {
                Some(&(r, owner)) if owner == (answer_t, answer) => {
                    *steps.last_mut().expect("a path to the input") = Step::Elem(r);
                    r
                }
                _ if cur_t == answer_t => match self.answer_response(answer_t, answer, (0, x)) {
                    Some(r) => {
                        steps.truncate(n);
                        steps.push(Step::Elem(r));
                        r
                    }
                    // An answer that reads its one input itself, with an
                    // index on it: its own response (#3706).
                    None if value_entry
                        && self.answer_responses_of(answer_t, answer).is_empty()
                        && self.elem_children(answer_t, answer).into_iter().any(|k| {
                            k == x
                                || self
                                    .inputs_inside(answer_t, k)
                                    .is_some_and(|inside| inside.contains(&x))
                        }) =>
                    {
                        steps.truncate(n);
                        answer
                    }
                    None => return Err(none()),
                },
                _ => return Err(none()),
            };
            let ty = self.outlined(cur_t).elems[r.index()].component_type;
            let mut sel = ty.resolve_prop(name).ok_or_else(none)?;
            if value_entry {
                // A list of its entries, one cell each, where the response
                // keeps one (#3668); else the entry inside the value.
                let choice = matches!(
                    self.outlined(cur_t).elems[x.index()]
                        .component_type
                        .response(),
                    Some(ResponseKind::Index(_))
                );
                let entry_seq = if choice && r == answer {
                    // The answer's own record of its choice input: the
                    // texts of the choices chosen (#4551).
                    ty.shape().sequence_position(if submitted {
                        "submittedTexts"
                    } else {
                        "responseTexts"
                    })
                } else {
                    (self.settled.entry_responses.contains_key(&(cur_t, r))
                        || choice && self.recorded_choices(ar, cur_t, x).is_some())
                    .then(|| {
                        ty.shape().sequence_position(if submitted {
                            "submittedEntries"
                        } else {
                            "responseEntries"
                        })
                    })
                    .flatten()
                };
                if choice && entry_seq.is_none() {
                    return Err(Error::NotIndexable(display.to_string()));
                }
                let width = match entry_seq {
                    Some(seq) => {
                        sel = PropSel::At(PropAt::Sequence(seq));
                        1
                    }
                    None => EntryIndex::IN_HANDLE,
                };
                for entry in &mut entries {
                    entry.width = width;
                }
            }
            prop = Some(RefProp::of(ty, sel));
            at = At::Elem(r);
        }
        // A bare `$s` names the one option a select picks.
        if let (At::Elem(e), None, false) = (at, &prop, after_iface)
            && let Body::Choice(cid) = self.outlined(cur_t).elems[e.index()].body
            && !self.choice(cid).reactive
            && !ar.whole_select
        {
            self.picks_one(cid, &display.to_string())?;
            steps.push(Step::Item(
                Collection::Picks,
                IndexPlan {
                    terms: vec![IndexTerm::Const(1)],
                },
            ));
        }
        // A pick whose options hold one component each, of types that differ
        // and join (a number beside a math), is read as the joined type,
        // through the choice's interface (CHOICES-1.5, #3856); of types
        // that join in none, it can't be read (#3875). An extend or a copy
        // decides by its own type.
        if prop.is_none()
            && !ar.case_copy
            && !ar.whole_select
            && let Some(cid) = self.join_pick(cur_t, &mut steps)
            && d.macro_has_index(m)
            && let Some(error) = self.unlike_pick(cid, m)
        {
            return Err(error);
        }
        drop(path);
        // The interface name a path ends at is read through a stand-in of
        // its type: one none can be made for is refused here.
        if prop.is_none()
            && let Err(refused) = self.iface_stand_in(&steps, ar)
        {
            // A name a branch lacks, or of types that differ, is that
            // every-branch error at the reference, whatever its type
            // (DIAGNOSTICS-2.7, #4745).
            if let Some(Step::Iface(cid, id)) = steps.last()
                && let Some(every) = self.iface_name_differs(*cid, id, m)
            {
                return Err(every);
            }
            return Err(refused);
        }
        // A `$mi` in a `<when>` that names an input stands for the answer's
        // submitted copy of it (`Settled::submitted`), a fact outlining
        // settled: the path planned to the input is planned to the copy,
        // whose props the input's prop names.
        // A value's response is the answer's own, whatever path, through
        // an iteration or an index, the reference takes to the value
        // (#3679).
        let value_read = !ar.live_when && self.settled.value_reads.contains(&(t, scope, m));
        let (hops, steps) = match self.submitted((t, scope, m)).filter(|_| !ar.live_when) {
            // In an iteration: that iteration's copy, the path's last
            // element the response (ANSWERS-1.2).
            Some(r) if !value_read && steps.iter().any(|s| matches!(s, Step::Iter(_))) => {
                let mut steps = steps;
                *steps.last_mut().expect("a path to the input") = Step::Elem(r);
                (hops, steps)
            }
            Some(r) => (0, vec![Step::Elem(r)]),
            None => (hops, steps),
        };
        // One that stands for a value's response reads the response's own
        // value, the prop it named recorded there (ADR 0098).
        let (prop, entries) = if value_read {
            (None, Vec::new())
        } else {
            (prop, entries)
        };
        // A `$ti` in a text answer's `<when>`: the answer's submitted text.
        let text_read = self.settled.text_reads.get(&(t, scope, m));
        let (hops, steps, prop) = match text_read.filter(|_| !ar.live_when) {
            Some(&a) => {
                let ty = self.outlined(t).elems[a.index()].component_type;
                let sel = ty
                    .resolve_prop("submitted")
                    .ok_or_else(|| Error::Internal("an answer's submitted".into()))?;
                (0, vec![Step::Elem(a)], Some(RefProp::of(ty, sel)))
            }
            None => (hops, steps, prop),
        };
        // A list reading whole a collection every case names reads the list
        // made of it in each (#3840).
        let mut steps = steps;
        if prop.is_none()
            && entries.is_empty()
            && !self.settled.case_lists.is_empty()
            && let Some(Step::Iface(cid, path)) = steps.last_mut()
            && let Some(&id) = self.settled.case_lists.get(&(*cid, path.clone()))
            && self
                .dast
                .case_lists()
                .is_some_and(|made| made.reads.contains(&m))
        {
            *path = Box::new([id]);
        }
        // So does one of a conditional itself, whose cases hold different
        // numbers of values (#4581).
        if prop.is_none()
            && entries.is_empty()
            && !self.settled.case_lists.is_empty()
            && let Some(&Step::Elem(mut x)) = steps.last()
            && whole
        {
            // One that a group of one holds is what the group is (LISTS-2.4).
            let at = self.template_up(t, hops);
            while let Some(k) = self.one_held(at, x) {
                x = k;
            }
            if let Some((cid, id)) = self.whole_list(&steps, at, x) {
                steps.pop();
                steps.push(Step::Elem(x));
                steps.push(Step::Iface(cid, Box::new([id])));
            }
        }
        let _p = crate::trace::tally("push");
        let plan = RefPlan {
            then: None,
            hops,
            steps,
            prop,
            entries,
            display: RefDisplay::Written,
            node: m,
        };
        Ok(ar.push_ref(plan))
    }

    /// The named sequence of points `name` (with `sel`, its prop on
    /// `component_type`) reads, by its position, and the indices of
    /// `part` that name its point and coordinate: the sequence's own, or,
    /// for a group of them (`controlVectors`, ADR 0091), those after the
    /// second, which picks the group's sequence where it is a literal
    /// (`$c.controlVectors[k][2]` is `$c.nextControls[k]`), and otherwise
    /// is given beside them (#5265). None when `name` is neither.
    #[allow(clippy::too_many_arguments)]
    fn point_sequence(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        component_type: ComponentType,
        sel: Option<PropSel>,
        name: StrId,
        part: crate::dast::PathPart,
        display: Written<'_>,
    ) -> Result<Option<PointSequence<'a>>> {
        let d: &'a Dast = self.dast;
        let shape = component_type.shape();
        if let Some(PropSel::At(PropAt::Sequence(s))) = sel {
            return Ok(
                (shape.sequence_width(s) == 2).then(|| (s, d.part_indices(part).collect(), None))
            );
        }
        let written = d.strings.get(name).trim();
        let Some(&(_, members)) = component_type
            .list()
            .and_then(|l| l.groups.iter().find(|(g, _)| *g == written))
        else {
            return Ok(None);
        };
        let mut indices: Vec<&[NodeId]> = d.part_indices(part).collect();
        // Whole, it is a prop of its own: each point's two sides in turn.
        if indices.is_empty() && sel.is_some() {
            return Ok(None);
        }
        if indices.len() < 2 {
            return Err(Error::UnsupportedFor {
                reason: "bothControls",
                message: format!(
                    "'${display}': both of a curve's control vectors or points at a through point: \
                 name one by a second index, 1 for the side before the point \
                 and 2 for the side after (`$c.{written}[2][1]`)"
                ),
            });
        }
        let side = self.plan_entry_index(ar, t, scope, indices[1], display)?;
        indices.remove(1);
        let (member, side) = match side.entry_in(members.len()) {
            Some(j) => (members[j - 1], None),
            None if side.constant_value().is_some() => {
                return Err(Error::DynamicIndex(display.to_string()));
            }
            None => (members[0], Some(side)),
        };
        let s = shape
            .sequence_position(member)
            .expect("a group names the list's sequences");
        Ok(Some((s, indices, side)))
    }

    /// The index `k` a tag between the brackets fixes, a `<number>` or an
    /// `<integer>` with no attributes holding a whole number from 1 alone
    /// (`$l[<number>3</number>]`): read as that literal, but one past the
    /// end is a warning, not an error (DIAGNOSTICS-2.2, #4187).
    fn fixed_tag_index(&self, expr: &[NodeId]) -> Option<i64> {
        let d = self.dast;
        let mut tags = expr.iter().filter(|&&n| match d.kind(n) {
            NodeKind::Text => !d.str(n).trim().is_empty(),
            _ => true,
        });
        let (Some(&tag), None) = (tags.next(), tags.next()) else {
            return None;
        };
        let fixed = d.kind(tag) == NodeKind::Element
            && ["number", "integer"]
                .iter()
                .any(|n| d.str(tag).eq_ignore_ascii_case(n))
            && d.attrs(tag).next().is_none()
            && d.children(tag).iter().all(|&c| d.kind(c) == NodeKind::Text);
        if !fixed {
            return None;
        }
        let text: String = d.children(tag).iter().map(|&c| d.str(c)).collect();
        let text = text.trim();
        (parse_index(text.chars()).or_else(|| whole_index(text))).filter(|&k| k >= 1)
    }

    /// Whether reference `m` has an index [`Self::fixed_tag_index`] reads.
    pub(in crate::compile) fn has_fixed_tag_index(&self, m: NodeId) -> bool {
        let d = self.dast;
        d.macro_parts(m).any(|part| {
            d.part_indices(part)
                .any(|ix| self.fixed_tag_index(ix).is_some())
        })
    }

    /// An index that is an expression (CORE-REQUESTS row 134): the value
    /// of the hidden `<number>` outlining made of it in template `t`.
    fn index_expr(&self, ar: &mut Arenas, t: TemplateId, expr: &[NodeId]) -> Option<IndexPlan> {
        let x = *self.settled.index_exprs.get(&(t, *expr.first()?))?;
        let ty = self.outlined(t).elems[x.index()].component_type;
        let p = ar.push_ref(RefPlan {
            then: None,
            hops: 0,
            steps: vec![Step::Elem(x)],
            prop: Some(RefProp::of(
                ty,
                PropSel::At(PropAt::Position(ty.scalar_prop()?)),
            )),
            entries: Vec::new(),
            display: RefDisplay::Spelled("(index)".into()),
            node: NodeId::NONE,
        });
        Some(IndexPlan {
            terms: vec![IndexTerm::Cell(p, false)],
        })
    }

    /// Reference `m` in an index: one value, so a list there names nothing,
    /// with a warning at it (LISTS-1.7, #4458).
    fn plan_index_cell(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Result<RefId> {
        let p = self.plan_ref(ar, t, scope, m)?;
        if !self.names_a_list_value(ar, t, p) {
            return Ok(p);
        }
        let message = super::maths::list_as_one_value(&self.dast.macro_display(m));
        Ok(ar.mix_ref(p, &message))
    }

    /// The nodes of an index, each `$$k` (an evaluation with no input) the
    /// `$k` it evaluates, as the current core reads it there
    /// (`$hex[$$hex2number]`).
    fn index_nodes(&self, expr: &[NodeId]) -> Vec<NodeId> {
        let d = self.dast;
        expr.iter()
            .map(|&n| {
                if d.kind(n) == NodeKind::Element
                    && d.str(n) == "evaluate"
                    && d.attr_peek(n, "input").is_none()
                    && let Some(f) = d.attr(n, "function")
                    && let Some(m) = self.single_macro(f)
                {
                    m
                } else {
                    n
                }
            })
            .collect()
    }

    /// The index of an entry of a port's sequence (`$P[k]`,
    /// `$l.points[k]`, ADR 0041): a literal, or one reference to a cell
    /// (`$P[$k]`), an iteration's index name among them. A literal that is
    /// a number but no integer (`2.5`) names nothing, as zero does.
    pub(in crate::compile) fn plan_entry_index(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        expr: &[NodeId],
        display: impl std::fmt::Display,
    ) -> Result<IndexPlan> {
        if let Some(k) = self.fixed_tag_index(expr) {
            return Ok(IndexPlan::constant(k));
        }
        if let Some(plan) = self.index_expr(ar, t, expr) {
            return Ok(plan);
        }
        let raw = expr;
        let expr = &self.index_nodes(expr)[..];
        let d = self.dast;
        // References, with literals: their sum, which the build reads when
        // the document runs (`$P[$k]`, `$s[$i+$j]`, `$s[$i-1+1]`,
        // `$s[$i-$j]`, row 8 of the viewer's core requests).
        if expr.iter().any(|&n| d.kind(n) == NodeKind::Macro) {
            let mut terms = Vec::new();
            let mut neg = false;
            for &n in expr {
                match d.kind(n) {
                    NodeKind::Macro => {
                        terms.push(IndexTerm::Cell(self.plan_index_cell(ar, t, scope, n)?, neg));
                        neg = false;
                    }
                    NodeKind::Text => {
                        let text: String =
                            d.str(n).chars().filter(|c| !c.is_whitespace()).collect();
                        if text.is_empty() {
                            continue;
                        }
                        let Some((k, before)) = index_sum(&text) else {
                            return Err(Error::DynamicIndex(display.to_string()));
                        };
                        if text.chars().any(|c| c.is_ascii_digit()) {
                            terms.push(IndexTerm::Const(k));
                        }
                        neg = before == Some('-');
                    }
                    _ => return Err(Error::DynamicIndex(display.to_string())),
                }
            }
            // A sign with nothing after it.
            if neg {
                return Err(Error::DynamicIndex(display.to_string()));
            }
            return Ok(IndexPlan { terms });
        }
        // The text of the nodes as one, trimmed: read in place.
        let chars = || {
            expr.iter()
                .filter(|&&n| d.kind(n) == NodeKind::Text)
                .flat_map(|&n| d.str(n).chars())
                .skip_while(|c| c.is_whitespace())
        };
        if let Some(k) = parse_index(chars()) {
            return Ok(IndexPlan::constant(k));
        }
        if let Some(k) = whole_index(&chars().collect::<String>()) {
            return Ok(IndexPlan::constant(k));
        }
        if names_nothing(&chars().collect::<String>()) {
            return Ok(IndexPlan::constant(0));
        }
        // An index written as a letter (`$l[x]`) names nothing: an error at
        // the reference, which is a blank (DIAGNOSTICS-2.7).
        let text: String = chars().collect();
        if !text.trim().is_empty()
            && text.trim().chars().all(|c| c.is_alphabetic())
            && let Some(m) = self.macro_indexed_by(raw)
        {
            ar.error_at(m, &Error::BadIndex(d.macro_written(m)));
            return Ok(IndexPlan::constant(0));
        }
        // An element (`$l[<indexOf …/>]`), which is not read yet.
        if raw.iter().any(|&n| d.kind(n) == NodeKind::Element) {
            return Err(Error::DynamicIndex(display.to_string()));
        }
        Err(Error::BadIndex(display.to_string()))
    }

    /// The reference whose index is the nodes `expr`, as the DAST holds
    /// them. Only to place an error: it searches the document.
    fn macro_indexed_by(&self, expr: &[NodeId]) -> Option<NodeId> {
        let d = self.dast;
        NodeId::below(d.len()).find(|&m| {
            d.kind(m) == NodeKind::Macro
                && d.macro_parts(m).any(|part| {
                    d.part_indices(part).any(|ix| {
                        std::ptr::eq(ix.as_ptr(), expr.as_ptr()) && ix.len() == expr.len()
                    })
                })
        })
    }

    /// An index expression: a sum of literal integers and iteration
    /// indices, or a sum of references to cells and literal integers
    /// (`$r[$n]`, `$s[$i+$j]`, `$s[$i-1]`), which the build reads when the
    /// document runs (row 8 of the viewer's core requests). A cell beside
    /// an iteration index, or a cell subtracted, is refused.
    pub(in crate::compile) fn plan_index(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        expr: &[NodeId],
        display: impl std::fmt::Display + Copy,
    ) -> Result<IndexPlan> {
        if let Some((at, plan)) = &ar.index_given
            && expr.first() == Some(at)
        {
            return Ok(plan.clone());
        }
        if let Some(k) = self.fixed_tag_index(expr) {
            return Ok(IndexPlan::constant(k));
        }
        if let Some(plan) = self.index_expr(ar, t, expr) {
            return Ok(plan);
        }
        let d = self.dast;
        let mut terms = Vec::new();
        let mut nothing = false;
        let mut neg = false;
        let expr = self.index_nodes(expr);
        for &n in &expr {
            match d.kind(n) {
                NodeKind::Text => {
                    let s = d.str(n);
                    if s.chars().all(char::is_whitespace) {
                        continue;
                    }
                    // Whitespace anywhere is no part of the term, nor are
                    // leading `+`s: `$i + 1`, `$i - 1`.
                    let chars = s
                        .chars()
                        .filter(|c| !c.is_whitespace())
                        .skip_while(|&c| c == '+');
                    let text: String = chars.collect();
                    if text.is_empty() {
                        continue;
                    }
                    // Integers added and subtracted (`-1+1`), a sign
                    // before what follows: `-` subtracts a cell after it.
                    if let Some((k, before)) = index_sum(&text) {
                        if text.chars().any(|c| c.is_ascii_digit()) {
                            terms.push(IndexTerm::Const(k));
                        }
                        neg = before == Some('-');
                        continue;
                    }
                    match parse_index(text.chars()).or_else(|| whole_index(&text)) {
                        Some(k) => terms.push(IndexTerm::Const(k)),
                        // A number that is not finite: the whole index
                        // names nothing, whatever else it adds.
                        None if names_nothing(&text) => nothing = true,
                        None => return Err(Error::BadIndex(display.to_string())),
                    }
                }
                NodeKind::Macro => {
                    let path = d.macro_path(n);
                    let index_name = path.len() == 1 && !d.macro_has_index(n) && {
                        let (hops, e) = self
                            .lookup(t, ROOT_SCOPE, path[0])?
                            .ok_or_else(|| Error::UnknownName(d.strings.get(path[0]).into()))?;
                        let tt = self.template_up(t, hops);
                        // An iteration index name (`indexName`): the hidden
                        // index outlining makes for it. Read from
                        // outlining's row, so a reference planned before
                        // the repeat (a `<math>`'s, when parsing) finds it
                        // too.
                        let is_index = self.outlined(tt).elems[e.index()].is_iteration_index();
                        // Its value, where the sequence counts by ones: the
                        // position too, moved (#4470).
                        let from = match is_index || neg {
                            true => None,
                            false => self.counts_from(tt, e),
                        };
                        if is_index || from.is_some() {
                            terms.push(IndexTerm::Iter(hops));
                        }
                        if let Some(from) = from
                            && from != 1
                        {
                            terms.push(IndexTerm::Const(from - 1));
                        }
                        is_index || from.is_some()
                    };
                    // An iteration's position subtracted is unsupported.
                    if index_name && neg {
                        return Err(Error::DynamicIndex(display.to_string()));
                    }
                    if !index_name {
                        let p = self.plan_index_cell(ar, t, scope, n)?;
                        terms.push(IndexTerm::Cell(p, neg));
                    }
                    neg = false;
                }
                // An element in the brackets (`$l[<number>2</number>]`) is
                // refused, as an entry index refuses it, rather than read
                // as no index at all.
                // An element, not read yet.
                NodeKind::Element => return Err(Error::DynamicIndex(display.to_string())),
                _ => {}
            }
        }
        // A sign with nothing after it.
        if neg {
            return Err(Error::DynamicIndex(display.to_string()));
        }
        // A cell beside an iteration's position is unsupported: which
        // position a build reads is the template graph's to check.
        if terms.iter().any(|t| matches!(t, IndexTerm::Cell(..)))
            && terms
                .iter()
                .any(|t| matches!(t, IndexTerm::Iter(_) | IndexTerm::Holding(_)))
        {
            return Err(Error::DynamicIndex(display.to_string()));
        }
        if nothing {
            return Ok(IndexPlan::constant(0));
        }
        Ok(IndexPlan { terms })
    }
}

/// Whether `name`, in any spelling the type takes, is a prop of `ty`.
pub(super) fn names_prop(ty: ComponentType, name: &str) -> bool {
    ty.named_prop(name).is_some()
}

/// Where a reference path stands while `plan_ref` walks it.
#[derive(Clone, Copy)]
enum At {
    /// At an element of the current template.
    Elem(ElemId),
    /// Right after an index into a repeat: inside an iteration, before a
    /// name picks an element.
    Iteration,
    /// Right after `$s[k]` on a select: the next name is an interface name.
    SelectPick(ChoiceId),
}

/// A reference as written, spelled only when an error formats it.
#[derive(Clone, Copy)]
pub(in crate::compile) struct Written<'d>(
    pub(in crate::compile) &'d Dast,
    pub(in crate::compile) NodeId,
);

impl std::fmt::Display for Written<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0.macro_display(self.1))
    }
}

/// Record that element `e` of template `t` read the facts of what `p` names
/// (its type, its row, its children), so it is boxed when that is.
pub(in crate::compile) fn record_read(reads: &mut Vec<Read>, t: TemplateId, e: ElemId, p: RefId) {
    reads.push((t, e, p));
}

/// Whether index `nodes` are an expression the build reads as a number
/// (`round($s+3)`, `2*$k`, CORE-REQUESTS row 134): text holding a
/// function call, an operator other than `+` and `-` or, beside a
/// reference, a decimal point, or a reference to an entry, or two values side by side; a bare letter
/// (`$l[x]`) names nothing (DIAGNOSTICS-2.7). Outlining makes a
/// hidden `<number>` of each, which the index reads as a cell.
pub(in crate::compile) fn is_index_expr(d: &Dast, nodes: &[NodeId]) -> bool {
    let text: String = nodes
        .iter()
        .filter(|&&n| d.kind(n) == NodeKind::Text)
        .flat_map(|&n| d.str(n).chars())
        .filter(|c| !c.is_whitespace())
        .collect();
    !names_nothing(&text)
        && text
            .chars()
            .any(|c| matches!(c, '(' | ')' | '*' | '/' | '^'))
        // Text alone that isn't math (`$l[)]`) is no expression: the index
        // is refused where it is read, not a number that fails to load
        // (#5082).
        && (nodes.iter().any(|&n| d.kind(n) != NodeKind::Text)
            || crate::compile::ir::lower::engine_parse(&text).is_ok())
        // A part of a whole beside a reference (`$i+0.5`).
        || text.contains('.') && nodes.iter().any(|&n| d.kind(n) == NodeKind::Macro)
        // An entry (`$r[$l[2]]`) may hold a math, whose number the index is.
        || nodes
            .iter()
            .any(|&n| d.kind(n) == NodeKind::Macro && d.macro_has_index(n))
        || multiplies(d, nodes)
        // A component written there (`$l[<indexOf .../>]`): the number it is.
        // `$$k`, with no input, is `$k` (`index_nodes`).
        || nodes.iter().any(|&n| {
            d.kind(n) == NodeKind::Element
                && (d.str(n) != "evaluate" || d.attr_peek(n, "input").is_some())
        })
}

/// Whether index `nodes` write two values side by side, a reference one of
/// them (`2$k`, `$i$j`): their product, as in math.
fn multiplies(d: &Dast, nodes: &[NodeId]) -> bool {
    let mut after_value = false;
    for &n in nodes {
        if d.kind(n) == NodeKind::Text {
            let mut text = d.str(n).chars().filter(|c| !c.is_whitespace());
            let Some(first) = text.next() else { continue };
            if after_value && !matches!(first, '+' | '-') {
                return true;
            }
            after_value = !matches!(text.next_back().unwrap_or(first), '+' | '-');
        } else {
            if after_value {
                return true;
            }
            after_value = true;
        }
    }
    false
}

/// Whether index text that is no integer is still a number (`NaN`), so the
/// index names nothing rather than being refused.
pub(super) fn names_nothing(text: &str) -> bool {
    text.trim().parse::<f64>().is_ok()
}

/// Index text that is a whole number written another way (`2.0`, `1e1`).
/// One written that is no whole number (`2.5`) names nothing: only a
/// computed index is rounded (NAMES-1.3, DIAGNOSTICS-2.7, #2880, #3078).
pub(super) fn whole_index(text: &str) -> Option<i64> {
    let v = text.trim().parse::<f64>().ok()?;
    (v.fract() == 0.0 && v.abs() < i64::MAX as f64).then_some(v as i64)
}

/// An integer as `str::parse::<i64>` reads it, from `chars` with no
/// leading whitespace, trailing whitespace allowed: one optional sign, then
/// ASCII digits, within `i64`.
/// Integers added and subtracted (`-1+1`, `2-`), with no whitespace: their
/// sum, and the sign that ends it, which joins what follows (`$i-` then
/// `$j`). None for anything else: a number with a point, a word.
fn index_sum(text: &str) -> Option<(i64, Option<char>)> {
    let mut sum = 0i64;
    let mut sign = 1i64;
    let mut digits: Option<i64> = None;
    let mut pending = None;
    for c in text.chars() {
        match c {
            '+' | '-' => {
                if let Some(v) = digits.take() {
                    sum = sum.checked_add(sign.checked_mul(v)?)?;
                    sign = 1;
                }
                if c == '-' {
                    sign = -sign;
                }
                pending = Some(if sign < 0 { '-' } else { '+' });
            }
            _ => {
                let d = i64::from(c.to_digit(10)?);
                digits = Some(digits.unwrap_or(0).checked_mul(10)?.checked_add(d)?);
                pending = None;
            }
        }
    }
    if let Some(v) = digits {
        sum = sum.checked_add(sign.checked_mul(v)?)?;
    }
    Some((sum, pending))
}

pub(super) fn parse_index(mut chars: impl Iterator<Item = char>) -> Option<i64> {
    let mut first = chars.next()?;
    let negative = first == '-';
    if first == '-' || first == '+' {
        first = chars.next()?;
    }
    let mut value: i64 = 0;
    let mut c = Some(first);
    while let Some(ch) = c {
        let Some(digit) = ch.to_digit(10) else {
            // Only whitespace may follow the digits.
            return (ch.is_whitespace() && chars.all(char::is_whitespace)).then_some(value);
        };
        let digit = i64::from(digit);
        value = value.checked_mul(10)?;
        value = if negative {
            value.checked_sub(digit)?
        } else {
            value.checked_add(digit)?
        };
        c = chars.next();
    }
    Some(value)
}

/// What both outlining and planning read of a reference: its referent's type,
/// and a choice's interface a path steps into.
impl<'a> SourceReader<'a> {
    /// The pick container copy `e` of template `t` was cloned from.
    pub(in crate::compile) fn pick_copied(&self, t: TemplateId, e: ElemId) -> Option<RefId> {
        self.settled.pick_copies.get(&(t, e)).copied()
    }

    /// A repeat's `for` that is a bare `$s` of a `<select>` (no index, no
    /// prop), as the whole select: its plan, ending at the select, and
    /// the select's choice; None for anything else. A bare `$s` elsewhere
    /// names its one pick (`picks_one`); in a `for` it is its picks.
    pub(in crate::compile) fn plan_whole_select(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<(RefId, ChoiceId)> {
        let d = self.dast;
        let names = d.macro_path(m);
        if names.is_empty() || d.macro_has_index(m) {
            return None;
        }
        // One a path of names reaches (`$g.s`), as any reference is read.
        if names.len() > 1 {
            let last = d.strings.get(names[names.len() - 1]);
            if !self.settled.select_names.contains(last) {
                return None;
            }
            let n = ar.refs.len();
            let was = std::mem::replace(&mut ar.whole_select, true);
            let p = self.plan_ref_naming(ar, t, scope, m);
            ar.whole_select = was;
            let found = p.ok().and_then(|p| {
                let plan = &ar.refs[p.index()];
                let &Step::Elem(x) = plan.steps.last()? else {
                    return None;
                };
                let by_names = plan.prop.is_none()
                    && plan.entries.is_empty()
                    && plan.steps.iter().all(|s| matches!(s, Step::Elem(_)));
                let Body::Choice(cid) = self
                    .outlined(self.template_up(t, plan.hops))
                    .elems
                    .get(x.index())?
                    .body
                else {
                    return None;
                };
                (by_names && !self.choice(cid).reactive).then_some((p, cid))
            });
            if found.is_none() {
                ar.truncate_refs(n);
            }
            return found;
        }
        let doc = if d.has_source_docs() {
            d.source_doc(m)
        } else {
            0
        };
        let (hops, e0) = self.lookup_in_doc(t, scope, names[0], doc, m).ok()??;
        let rt = self.template_up(t, hops);
        let Body::Choice(cid) = self.outlined(rt).elems[e0.index()].body else {
            return None;
        };
        if self.choice(cid).reactive {
            return None;
        }
        let p = ar.push_ref(RefPlan {
            then: None,
            hops,
            steps: vec![Step::Elem(e0)],
            prop: None,
            entries: Vec::new(),
            display: RefDisplay::Written,
            node: m,
        });
        Some((p, cid))
    }

    /// The types of the one component each option of select `cid` holds,
    /// in order; None for an option holding several or none.
    pub(in crate::compile) fn option_types(&self, cid: ChoiceId) -> Vec<Option<ComponentType>> {
        self.choice(cid)
            .branches
            .iter()
            .map(|&b| self.single_child_type(b))
            .collect()
    }

    /// What an error calls element `e`, which the first `parts` parts of
    /// reference `m` name: its label, or, of one with no name (a repeat a
    /// group holds, `$g.x`), those parts as written, `g`, so what the error
    /// suggests (`$g[1].x`) can be written.
    /// The error at reference `m` naming a collection, element `e` of
    /// template `t`, after its first `parts` parts, with a name or a prop
    /// it lacks next (LISTS-2.3): the rest as written, and the reference to
    /// an item it suggests, the collection as written, `[1]`, and the rest,
    /// its first name spelled `item`, or left out where `item` is empty:
    /// the name is an item's own (#5139).
    fn collection_lacks(
        &self,
        m: NodeId,
        parts: usize,
        t: TemplateId,
        e: ElemId,
        item: &str,
    ) -> Error {
        let name = self.written_or_label(m, parts, t, e);
        let written = if self.dast.is_macro(m) {
            self.dast.macro_written(m)
        } else {
            String::new()
        };
        let (mut depth, mut dots, mut cut) = (0usize, 0usize, None);
        for (at, c) in written.char_indices() {
            match c {
                '[' | '(' => depth += 1,
                ']' | ')' => depth = depth.saturating_sub(1),
                '.' if depth == 0 => {
                    dots += 1;
                    if dots == parts {
                        cut = Some(at);
                        break;
                    }
                }
                _ => {}
            }
        }
        let (prop, suggestion) = match cut {
            Some(at) => {
                let (before, after) = (&written[..at], &written[at + 1..]);
                let dollar = if before.starts_with('$') { "" } else { "$" };
                let more = after.find('.').map_or("", |k| &after[k..]);
                let first = after.split('.').next().unwrap_or(after);
                // An index written on the name stays on it.
                let index = first.find('[').map_or("", |k| &first[k..]);
                let dot = if item.is_empty() { "" } else { "." };
                (
                    after.to_string(),
                    format!("{dollar}{before}[1]{dot}{item}{index}{more}"),
                )
            }
            None => (item.to_string(), format!("${name}[1].{item}")),
        };
        Error::CollectionHasNoProp {
            tag: self.written_tag(t, e),
            name,
            prop,
            suggestion,
        }
    }

    /// Name or prop `written` of an item of collection `e` of template
    /// `t`, of type `ty`, in the item's spelling: a name an iteration of a
    /// repeat holds, or a prop of the items' type, in any case.
    fn item_spelled(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        ty: ComponentType,
        written: &str,
    ) -> Option<String> {
        if let Body::Repeat { template } = self.outlined(t).elems[e.index()].body {
            let held = (self.outlined(template).elems.iter())
                .filter(|el| el.name_scope == ROOT_SCOPE && el.name != StrId::NONE)
                .map(|el| self.dast.strings.get(el.name).trim())
                .find(|name| !name.is_empty() && name.eq_ignore_ascii_case(written));
            if let Some(name) = held {
                return Some(name.to_string());
            }
        }
        // A property of its own in another case is that one misspelled
        // (NAMES-1.1, #5344).
        if in_another_case(ty, written) {
            return None;
        }
        let item = self.collection_item_type(ar, t, e, ty)?;
        item_spelling(item, written).map(str::to_string)
    }

    /// The type of the items of collection `e` of template `t`, of type
    /// `ty`, where one type is known: a list of objects' (its `type`, or
    /// what all its items are), a collect's `componentType`, a list of
    /// values' kind, or a repeat's one item.
    fn collection_item_type(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        ty: ComponentType,
    ) -> Option<ComponentType> {
        if let Some(item) = ty.def().item {
            return Some(item.ty);
        }
        // A list of points or of vectors: the type it writes for them.
        if let Some(written) = self.written_items_type(t, e) {
            return Some(written);
        }
        // A sequence: its structural form's item.
        if let Some(item) = ty.def().structural.and_then(|st| st.is.def().item) {
            return Some(item.ty);
        }
        if ty.plays(Role::ItemList) {
            return self.items_type(ar, t, e);
        }
        if ty.gathers_components() {
            let node = self.outlined(t).elems[e.index()].node;
            let a = (node != NodeId::NONE)
                .then(|| self.dast.attr_peek(node, "componentType"))
                .flatten()?;
            return ComponentType::from_tag(self.attr_text(a)?.trim());
        }
        let value = [
            (Role::NumberValues, Role::Value),
            (Role::CappedNumberValues, Role::Value),
            (Role::MathValues, Role::MathValue),
            (Role::CappedMathValues, Role::MathValue),
            (Role::TextValues, Role::TextValue),
            (Role::BooleanValues, Role::BooleanValue),
        ];
        if let Some((_, item)) = value.iter().find(|(of, _)| ty.plays(*of)) {
            return Some(item.ty());
        }
        match self.outlined(t).elems[e.index()].body {
            Body::Collect { component_type, .. } => Some(component_type),
            // A repeat whose iteration is one element: its type.
            Body::Repeat { template } => {
                let mut top = (self.outlined(template).elems.iter())
                    .filter(|el| el.name_scope == ROOT_SCOPE && el.node != NodeId::NONE);
                match (top.next(), top.next()) {
                    (Some(one), None) => Some(one.component_type),
                    _ => None,
                }
            }
            _ if ty.lists_items() => self.item_type(t, e),
            _ => None,
        }
    }

    fn written_or_label(&self, m: NodeId, parts: usize, t: TemplateId, e: ElemId) -> String {
        let label = self.elem_label(t, e);
        if !label.starts_with('<') || !self.dast.is_macro(m) {
            return label;
        }
        let written = self.dast.macro_written(m);
        let mut depth = 0usize;
        let mut dots = 0usize;
        for (at, c) in written.char_indices() {
            match c {
                '[' | '(' => depth += 1,
                ']' | ')' => depth = depth.saturating_sub(1),
                '.' if depth == 0 => {
                    dots += 1;
                    if dots == parts {
                        return written[..at].to_string();
                    }
                }
                _ => {}
            }
        }
        label
    }

    /// A reference `display` naming the one option select `cid` picks
    /// needs the select to pick one, which only a literal `numToSelect`
    /// says while planning.
    pub(in crate::compile) fn picks_one(&self, cid: ChoiceId, display: &str) -> Result<()> {
        match self.choice(cid).num_to_select {
            Some(1) => Ok(()),
            Some(n) => Err(Error::BannedFor {
                reason: "needsIndex",
                message: format!("'${display}' needs an index: the select picks {n} options"),
            }),
            None => Err(Error::BannedFor {
                reason: "needsIndex",
                message: format!(
                    "'${display}' needs an index: the select's numToSelect is not a literal 1"
                ),
            }),
        }
    }

    /// Element `e` as outlining made it, for a reference to read on
    /// through. Fails naming a container copy whose clones outlining has
    /// not made yet.
    pub(in crate::compile) fn outlined_elem(&self, t: TemplateId, e: ElemId) -> Result<&'a Elem> {
        let el = self.elem(t, e);
        if el.clones_pending {
            return Err(Error::AwaitsClones {
                template: t.get(),
                elem: e.get(),
            });
        }
        Ok(el)
    }

    /// The type of what `p` names, as outlining settled it, for `e`'s
    /// planner to decide its plan by. Fails when the referent is a box, so
    /// `e` is boxed in turn. The read is recorded in `reads`.
    pub(in crate::compile) fn referent_type(
        &self,
        ar: &Arenas,
        boxes: Visible<'_>,
        reads: &mut Vec<Read>,
        t: TemplateId,
        e: ElemId,
        p: RefId,
    ) -> Result<Option<ComponentType>> {
        record_read(reads, t, e, p);
        self.read_referent(ar, boxes, t, p)
    }

    /// The one element wrapper `e` of template `t` stands for, when `name`
    /// is no prop of the wrapper (ACTIONS-1.6, LISTS-2.4).
    /// What a plain `<group>` `e` of template `t` holding only a `$ref`
    /// child names, when that is an element of the same template reached
    /// by element steps alone and the path so far (`steps`) is too: the
    /// path's steps become the reference's, and the element is returned
    /// (LISTS-2.4, #3853). None for any other group or element.
    fn through_group_of_one_ref(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        steps: &mut Vec<Step>,
    ) -> Result<Option<At>> {
        let el = &self.outlined(t).elems[e.index()];
        if !el.component_type.plays(Role::Group)
            || !matches!(el.body, Body::Plain)
            || !steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return Ok(None);
        }
        let mut one = None;
        for c in &el.children {
            match *c {
                Child::Text(s) if self.dast.strings.get(s).trim().is_empty() => {}
                Child::Macro(id) if one.is_none() => one = Some(id),
                _ => return Ok(None),
            }
        }
        let Some(id) = one else {
            return Ok(None);
        };
        let node = self.outlined(t).ref_children[id.index()].node;
        let q = self.plan_ref_naming(ar, t, e, node)?;
        let plan = &ar.refs[q.index()];
        if plan.hops != 0 || plan.prop.is_some() || !plan.entries.is_empty() {
            return Ok(None);
        }
        // A bare `$s` of a select that picks one is its pick: an index
        // after the group reads into it as after `$s[1]` (CHOICES-1.8,
        // #4584).
        if let [
            elems @ ..,
            Step::Elem(sx),
            Step::Item(Collection::Picks, ip),
        ] = &plan.steps[..]
            && elems.iter().all(|s| matches!(s, Step::Elem(_)))
            && ip.constant_value() == Some(1)
            && let Body::Choice(cid) = self.outlined(t).elems[sx.index()].body
            && !self.choice(cid).reactive
            && self.choice(cid).num_to_select == Some(1)
        {
            *steps = plan.steps.clone();
            return Ok(Some(At::SelectPick(cid)));
        }
        if !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return Ok(None);
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return Ok(None);
        };
        *steps = plan.steps.clone();
        Ok(Some(At::Elem(x)))
    }

    /// The reference to the iteration `<group>` `e` of template `t` is a
    /// copy of, its content cloned; None for any other.
    pub(in crate::compile) fn iteration_copied(&self, t: TemplateId, e: ElemId) -> Option<RefId> {
        self.settled.iteration_copies.get(&(t, e)).copied()
    }

    /// The iteration a `<group>` `e` of template `t` extends
    /// (`extend="$r[2]"`), and the steps that reach it, when `name` names
    /// no component in the group and no prop of it but one in the
    /// iteration (its value or index), and the path so far (`steps`) and
    /// the extend's are element steps of this template up to the index.
    fn iteration_extended(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        name: StrId,
        steps: &[Step],
    ) -> Result<Option<(TemplateId, Vec<Step>)>> {
        let el = &self.outlined(t).elems[e.index()];
        let Some(&q) = self.settled.iteration_copies.get(&(t, e)) else {
            return Ok(None);
        };
        if !el.component_type.plays(Role::Group)
            || !steps.iter().all(|s| matches!(s, Step::Elem(_)))
            || ar.prop_sel(self.dast, el.component_type, name).is_some()
        {
            return Ok(None);
        }
        let plan = &ar.refs[q.index()];
        let n = plan.steps.len();
        if plan.hops != 0 || plan.prop.is_some() || !plan.entries.is_empty() || n < 2 {
            return Ok(None);
        }
        let (Step::Elem(r), Step::Iter(_)) = (&plan.steps[n - 2], &plan.steps[n - 1]) else {
            return Ok(None);
        };
        if !plan.steps[..n - 2]
            .iter()
            .all(|s| matches!(s, Step::Elem(_)))
        {
            return Ok(None);
        }
        let Body::Repeat { template } = self.outlined(t).elems[r.index()].body else {
            return Ok(None);
        };
        if self.child_named(t, e, name)?.is_some()
            || self.child_named(template, ROOT_SCOPE, name)?.is_none()
        {
            return Ok(None);
        }
        Ok(Some((template, plan.steps.clone())))
    }

    fn one_stood_for(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        name: StrId,
    ) -> Option<ElemId> {
        let ty = self.outlined(t).elems[e.index()].component_type;
        if ar.prop_sel(self.dast, ty, name).is_some() {
            return None;
        }
        if ty.plays(Role::Module) {
            return self.module_one_elem(t, e);
        }
        self.one_held(t, e)
    }

    /// The one component plain module `e` of template `t` holds, its
    /// attributes and a setup aside, which it stands for as a group of one
    /// does (LISTS-2.4, #5276, #5286). None for anything else.
    fn module_one_elem(&self, t: TemplateId, e: ElemId) -> Option<ElemId> {
        let el = &self.outlined(t).elems[e.index()];
        if !el.component_type.plays(Role::Module) || !matches!(el.body, Body::Plain) {
            return None;
        }
        let mut held = el.children.iter().filter(|c| match c {
            Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
            c => !self.uncounted(t, c),
        });
        match (held.next(), held.next()) {
            (Some(&Child::Elem(k)), None) => Some(k),
            _ => None,
        }
    }

    /// Whether element `e` of template `t` is a select written with nothing
    /// in it (#3903), or one made from another element that outlining
    /// could not build (`<select extend="$q"/>`, #5138): an error, read
    /// past as past a box, so a reference with an index after it is a
    /// blank and reports nothing more (DIAGNOSTICS-2.4). Told by what is
    /// written, which no stage changes.
    pub(in crate::compile) fn select_of_nothing(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        let d = self.dast;
        // A container copy's clone of one.
        if el.cloned
            && let Some(p) = el.extend
            && let Some((ot, oe)) = self.static_target(ar, t, p)
            && (ot, oe) != (t, e)
        {
            return self.select_of_nothing(ar, ot, oe);
        }
        el.node != NodeId::NONE
            && d.kind(el.node) == NodeKind::Element
            && d.str(el.node) == "select"
            && !matches!(el.body, Body::Choice(_))
            && (["extend", "copy", "copyWithState"]
                .iter()
                .any(|a| d.attr_peek(el.node, a).is_some())
                || d.children(el.node)
                    .iter()
                    .all(|&c| d.kind(c) == NodeKind::Text && d.str(c).trim().is_empty()))
    }

    /// Whether element `e` of template `t` is a select of no options, or a
    /// group holding one alone or a reference to one.
    pub(in crate::compile) fn stands_for_a_select_of_nothing(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> bool {
        let mut e = e;
        for _ in 0..16 {
            if self.select_of_nothing(ar, t, e) {
                return true;
            }
            let Some(k) = self.one_held(t, e) else {
                return false;
            };
            e = k;
        }
        false
    }

    /// The first of the several components template `t` holds that writes no
    /// `hide` and is made from nothing: its `hide` is false.
    fn unhidden_component(&self, t: TemplateId) -> Option<ElemId> {
        let tpl = self.outlined(t);
        let held = || tpl.children.iter().filter(|c| !self.is_blank_text(c));
        if held().count() < 2 {
            return None;
        }
        held().find_map(|c| match c {
            Child::Elem(x) => {
                let el = &tpl.elems[x.index()];
                (el.node != NodeId::NONE
                    && self.dast.kind(el.node) == NodeKind::Element
                    && el.extend.is_none()
                    && ["hide", "extend", "copy", "copyWithState"]
                        .iter()
                        .all(|a| self.dast.attr_peek(el.node, a).is_none())
                    && names_prop(el.component_type, "hide"))
                .then_some(*x)
            }
            _ => None,
        })
    }

    /// [`Self::reactive_choice_of_ones`], or a `<conditionalContent>` of
    /// one case holding one element, with no else: its response, the blank
    /// while the case isn't shown (#3680). With whether it has no else.
    pub(in crate::compile) fn cases_of_ones(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(ChoiceId, bool)> {
        let Body::Choice(cid) = self.outlined(t).elems[e.index()].body else {
            return None;
        };
        let def = self.choice(cid);
        let no_else = def.conditions.last().is_some_and(|c| c.is_some());
        if let Some(cid) = self.reactive_choice_of_ones(t, e) {
            return Some((cid, no_else));
        }
        (def.reactive
            && no_else
            && def.branches.len() == 1
            && self.only_elem(def.branches[0]).is_some())
        .then_some((cid, true))
    }

    /// The choice element `e` of template `t` is, when it is a reactive one
    /// (a `<conditionalContent>`) of two or more cases each holding one
    /// element, all of one type: what its interface's empty path names in
    /// whichever case is chosen (ADR 0076 §5).
    pub(in crate::compile) fn reactive_choice_of_ones(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<ChoiceId> {
        self.reactive_choice_of_ones_from(t, e, 2)
    }

    /// [`Self::reactive_choice_of_ones`] with at least `least` branches: an
    /// action's target, a conditional of one case, is the one element it
    /// shows while it shows it, and nothing while it shows none
    /// (ACTIONS-1.1, #5291).
    pub(in crate::compile) fn reactive_choice_of_ones_from(
        &self,
        t: TemplateId,
        e: ElemId,
        least: usize,
    ) -> Option<ChoiceId> {
        let Body::Choice(cid) = self.outlined(t).elems[e.index()].body else {
            return None;
        };
        let def = self.choice(cid);
        if !def.reactive || def.branches.len() < least {
            return None;
        }
        let mut types = def.branches.iter().map(|&b| {
            self.only_elem(b)
                .map(|x| self.outlined(b).elems[x.index()].component_type)
        });
        let first = types.next()??;
        types.all(|ty| ty == Some(first)).then_some(cid)
    }

    /// The one element each branch of choice element `e` of template `t`
    /// holds, with its branch, where all are of one type and the choice
    /// shows one: a select that picks one, a conditional with an else. Its
    /// value is then that of the branch shown (LISTS-2.4, #3715).
    pub(in crate::compile) fn ones_of_choice(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<Vec<(TemplateId, ElemId)>> {
        let Body::Choice(cid) = self.outlined(t).elems[e.index()].body else {
            return None;
        };
        let def = self.choice(cid);
        if def.reactive {
            self.reactive_choice_of_ones(t, e)?;
            if !(0..def.branches.len()).any(|k| is_else(def, k)) {
                return None;
            }
        } else if def.num_to_select != Some(1) {
            return None;
        }
        let ones: Vec<(TemplateId, ElemId)> = (def.branches.iter())
            .map(|&b| Some((b, self.one_elem(b)?)))
            .collect::<Option<_>>()?;
        let ty = |&(b, x): &(TemplateId, ElemId)| self.outlined(b).elems[x.index()].component_type;
        let first = ty(ones.first()?);
        ones.iter().all(|one| ty(one) == first).then_some(ones)
    }

    /// The types, named for an author, of the elements the cases of a
    /// reactive choice element `e` of template `t` (a `<conditionalContent>`)
    /// hold, when each holds one element and they are of two or more
    /// types (CHOICES-1.5); None for any other.
    pub(in crate::compile) fn case_types(&self, t: TemplateId, e: ElemId) -> Option<String> {
        let Body::Choice(cid) = self.outlined(t).elems[e.index()].body else {
            return None;
        };
        let def = self.choice(cid);
        if !def.reactive {
            return None;
        }
        let mut kinds: Vec<&str> = Vec::new();
        for &b in &def.branches {
            let x = self.one_elem(b)?;
            let tag = self.outlined(b).elems[x.index()].component_type.tag();
            if !kinds.contains(&tag) {
                kinds.push(tag);
            }
        }
        (kinds.len() > 1).then(|| kinds.join(", "))
    }

    /// The copy, in list `e` of template `t`, of the repeat or of the list
    /// of another type its `copy` names; None for any other.
    pub(in crate::compile) fn pasted_list(&self, t: TemplateId, e: ElemId) -> Option<ElemId> {
        self.settled.pasted_lists.get(&(t, e)).copied()
    }

    /// The node of the list whose pieces element `e` of template `t`
    /// copies, when outlining settled it as a list of its own of them
    /// (#4106).
    pub(in crate::compile) fn copied_list(&self, t: TemplateId, e: ElemId) -> Option<NodeId> {
        self.settled.copied_lists.get(&(t, e)).copied()
    }

    /// What element `e` of template `t` copies, when outlining settled it
    /// as a list holding what that loads with (COPIES-1.1).
    pub(in crate::compile) fn held_copy(&self, t: TemplateId, e: ElemId) -> Option<RefId> {
        self.settled.held_copies.get(&(t, e)).copied()
    }

    /// The list element `e` of template `t` extends, or is in an extended
    /// container, when outlining settled it as a list over that one's value.
    pub(in crate::compile) fn linked_list(&self, t: TemplateId, e: ElemId) -> Option<RefId> {
        self.settled.linked_lists.get(&(t, e)).copied()
    }

    /// What `_addedChildren` `e` of template `t` is (ADR 0138, as amended):
    /// its log's base, and for a gate its digit and the log's reference.
    pub(in crate::compile) fn added_part(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(u32, Option<(u32, RefId)>)> {
        Some(match *self.settled.added_parts.get(&(t, e))? {
            AddedPart::Outer { base } => (base, None),
            AddedPart::Gate { digit, base, log } => (base, Some((digit, log))),
        })
    }

    /// The reference adder `e` of template `t` has to the count of the
    /// children it adds, and its digit in the log, when its target is
    /// static (ADR 0138): its source's
    /// for a copy or an extend of its template that writes no target and no
    /// children, which adds the same.
    pub(in crate::compile) fn added_count_ref(
        &self,
        ar: &Arenas,
        t: TemplateId,
        mut e: ElemId,
    ) -> Option<(RefId, u32)> {
        for _ in 0..32 {
            if let Some(&p) = self.settled.added.get(&(t, e)) {
                return Some(p);
            }
            let el = &self.outlined(t).elems[e.index()];
            let d = self.dast;
            if el.node != NodeId::NONE
                && (d.attr_peek(el.node, "target").is_some()
                    || d.children(el.node).iter().any(|&n| !self.is_blank(n)))
            {
                return None;
            }
            e = self.plan_elem_target(ar, t, el.extend?)?;
        }
        None
    }

    /// The one element wrapper `e` of template `t` holds and stands for
    /// (ACTIONS-1.6, LISTS-2.4): a group, pick or case holding one element
    /// and nothing else.
    pub(in crate::compile) fn one_held(&self, t: TemplateId, e: ElemId) -> Option<ElemId> {
        let elem = &self.outlined(t).elems[e.index()];
        if !elem.component_type.stands_for_its_one() {
            return None;
        }
        let mut held = elem.children.iter().filter(|c| !self.uncounted(t, c));
        match (held.next(), held.next()) {
            (Some(&Child::Elem(k)), None) => Some(k),
            _ => None,
        }
    }

    /// Whether element `x` of template `t`, or what a group of one holds,
    /// is a conditional each case of which holds one component, a list in
    /// one of them.
    pub(in crate::compile) fn shows_a_list(&self, t: TemplateId, mut x: ElemId) -> bool {
        while let Some(k) = self.one_held(t, x) {
            x = k;
        }
        matches!(self.outlined(t).elems[x.index()].body, Body::Choice(cid)
            if self.one_component_each_case(cid) && self.a_case_holds_a_list(cid))
    }

    /// Whether a case of conditional `cid` holds a list alone.
    pub(in crate::compile) fn a_case_holds_a_list(&self, cid: ChoiceId) -> bool {
        self.choice(cid).branches.iter().any(|&b| {
            self.one_elem(b).is_some_and(|x| {
                let ty = self.outlined(b).elems[x.index()].component_type;
                ty.entry_row().is_some()
            })
        })
    }

    /// The type of what `p` names, or, when it is a box this stage may see,
    /// the error that boxes what reads it.
    pub(in crate::compile) fn read_referent(
        &self,
        ar: &Arenas,
        boxes: Visible<'_>,
        t: TemplateId,
        p: RefId,
    ) -> Result<Option<ComponentType>> {
        let (ty, last) = self.ref_target(ar, t, p)?;
        let boxed = ty.is_some_and(|ty| ty.plays(Role::Refused))
            || last.is_some_and(|(lt, le)| boxes.is_box(lt, le));
        if boxed {
            return Err(Error::BoxedReferent(ar.ref_display(self.dast, p)));
        }
        Ok(ty)
    }

    /// The step for interface name `name` of choice `cid`, and the element
    /// of the first branch that has it, which stands for every branch while
    /// the rest of the path is planned (the interface check makes their
    /// types equal).
    /// How many entries element `e` of template `t` holds in cells of its
    /// own (ADR 0064 §1): a `<math>` written as a tuple, with or without
    /// references in it (each one token). `None` for any other.
    pub(in crate::compile) fn held_entries(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<usize> {
        let el = self.elem(t, e);
        // A container copy's clone holds what its original holds.
        if el.cloned
            && let Some(p) = el.extend
            && let Some((ot, oe)) = self.static_target(ar, t, p)
        {
            return self.held_entries(ar, ot, oe);
        }
        // A clone in an extend of a choice, following its branch's: its
        // ports alias the original's, and an index reads inside its value
        // (#4584).
        if el.cloned
            && let Some(p) = el.extend
            && ar.refs[p.index()]
                .steps
                .iter()
                .any(|s| matches!(s, Step::InOption(_)))
        {
            return None;
        }
        if el.node == NodeId::NONE
            || el.component_type != el.planned_as
            || el.component_type.resolve_prop("entries").is_none()
            || self.shapes_tuples(el.node)
        {
            return None;
        }
        let mt = self.math_text(self.dast.children(el.node)).ok()?;
        let entries = expr::tuple_entries(mt.tokens())?;
        // A list among them is its items there (LISTS-2.9): one
        // expression, as it is parsed.
        if self.lists_an_entry(t, e, &mt) {
            return None;
        }
        Some(entries.len()).filter(|&n| crate::components::values::math::holds_entries(n))
    }

    /// The variables of function element `e` of template `t`, by name,
    /// where its DoenetML fixes them (#2998): a `<function>`'s literal
    /// `variables`, else, where it writes none and holds one name alone,
    /// that function's, followed, else none; as many as its literal
    /// `numInputs`, the rest having the usual names (#5206). A
    /// `<derivative>`'s are those written, or its function's. None where a
    /// reference or a value decides them.
    pub(in crate::compile) fn written_function_variables(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<Vec<String>> {
        // A chain longer than this is a cycle.
        self.function_variables_within(t, e, 16)
    }

    /// [`Self::written_function_variables`], through `steps` functions at
    /// most.
    fn function_variables_within(
        &self,
        t: TemplateId,
        e: ElemId,
        steps: usize,
    ) -> Option<Vec<String>> {
        let d = self.dast;
        let el = self.elem(t, e);
        let node = el.node;
        // One made in a conditional's case of the function a reference
        // there names (#5205): that function's.
        if node != NodeId::NONE && d.kind(node) == NodeKind::Macro {
            let &[name] = d.macro_path(node) else {
                return None;
            };
            let (hops, x) = self.lookup(t, e, name).ok()??;
            return self.function_variables_within(
                self.template_up(t, hops),
                x,
                steps.checked_sub(1)?,
            );
        }
        // A function of a formula, which holds its variables.
        if steps == 0
            || node == NodeId::NONE
            || el.cloned
            || el.component_type.prop_index("variablesExpr").is_none()
        {
            return None;
        }
        let written = |name: &str| d.attr_peek(node, name);
        if ["extend", "copy", "copyWithState"]
            .iter()
            .any(|a| written(a).is_some())
        {
            return None;
        }
        // One of its derivatives' variables decide a formula's derivative's.
        let derivative = el.component_type.tag() == "derivative";
        let count = match written("numInputs") {
            None => None,
            Some(_) if derivative => return None,
            Some(a) => crate::components::values::curve::whole_inputs(&self.attr_text(a)?),
        };
        let names = match written("variables").or(written("variable")) {
            Some(a) => {
                let names: Vec<String> = self
                    .attr_text(a)?
                    .split(|c: char| c.is_whitespace() || c == ',')
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect();
                if names.is_empty() {
                    return None;
                }
                names
            }
            None => match self.function_it_is_made_of(t, e) {
                Some((t, e)) => self.function_variables_within(t, e, steps - 1)?,
                None if derivative => return None,
                None => Vec::new(),
            },
        };
        let n = count.unwrap_or(names.len().max(1));
        Some(crate::components::values::curve::variable_names(
            names.into_iter().map(Some).collect(),
            n,
        ))
    }

    /// The function that function element `e` of template `t` holds alone
    /// by its name (`<function>$f</function>`), or that a derivative is of.
    fn function_it_is_made_of(&self, t: TemplateId, e: ElemId) -> Option<(TemplateId, ElemId)> {
        let d = self.dast;
        let mut content = d
            .children(self.elem(t, e).node)
            .iter()
            .copied()
            .filter(|&c| d.kind(c) != NodeKind::Text || !d.str(c).trim().is_empty());
        let (Some(m), None) = (content.next(), content.next()) else {
            return None;
        };
        let &[name] = d.macro_path(m) else {
            return None;
        };
        if d.macro_has_index(m) || d.is_function_macro(m) {
            return None;
        }
        let (hops, x) = self.lookup(t, e, name).ok()??;
        let t = self.template_up(t, hops);
        (self.elem(t, x).component_type)
            .plays(crate::components::Role::Function)
            .then_some((t, x))
    }

    /// Whether element `e` of template `t` is a `<math>` written as a
    /// vector of two entries in angle brackets, `⟨1,2⟩`: one expression,
    /// its entries read inside it (#4400).
    pub(in crate::compile) fn writes_a_vector(&self, t: TemplateId, e: ElemId) -> bool {
        let el = self.elem(t, e);
        el.node != NodeId::NONE
            && el.component_type == el.planned_as
            && el.component_type.resolve_prop("entries").is_some()
            && self.math_text(self.dast.children(el.node)).is_ok_and(|mt| {
                matches!(
                    expr::bracket_parts(mt.tokens()),
                    Some((crate::sym::Brackets::Angle, parts)) if parts.len() == 2
                ) && !self.lists_an_entry(t, e, &mt)
            })
    }

    /// Whether element `e` of template `t` is a `<math>` written as a tuple
    /// with a list among its entries, `($l, 7)`: as many entries as the
    /// list gives it.
    pub(in crate::compile) fn holds_a_listed_tuple(&self, t: TemplateId, e: ElemId) -> bool {
        let el = self.elem(t, e);
        el.node != NodeId::NONE
            && !el.cloned
            && el.component_type == el.planned_as
            && el.component_type.resolve_prop("entries").is_some()
            && self
                .math_text(self.dast.children(el.node))
                .is_ok_and(|mt| self.lists_an_entry(t, e, &mt))
    }

    /// Whether `mt`, element `e`'s, is a tuple with a list among its
    /// entries.
    fn lists_an_entry(&self, t: TemplateId, e: ElemId, mt: &MathText) -> bool {
        let Some(entries) = expr::tuple_entries(mt.tokens()) else {
            return false;
        };
        let mut macros = mt.macros.iter();
        for entry in &entries {
            let held = entry
                .iter()
                .filter(|tok| matches!(tok, Token::Cell(_)))
                .count();
            for m in macros.by_ref().take(held) {
                if entry.len() == 1 && self.writes_a_list(t, e, *m) {
                    return true;
                }
            }
        }
        false
    }

    /// Whether node `m`, written in element `e` of template `t`, is a list
    /// or a name of one, whole: a list, of points too, a sequence, a repeat,
    /// a collect or a conditional of lists; or a shape's points (`$pg.vertices`).
    fn writes_a_list(&self, t: TemplateId, e: ElemId, m: NodeId) -> bool {
        let d = self.dast;
        let at = match d.kind(m) {
            NodeKind::Macro if !d.macro_has_index(m) => {
                let path = d.macro_path(m);
                let Ok(Some((hops, mut x))) = self.lookup(t, e, path[0]) else {
                    return false;
                };
                let xt = self.template_up(t, hops);
                for (k, &name) in path.iter().enumerate().skip(1) {
                    if let Ok(Some(within)) = self.child_named(xt, x, name) {
                        x = within;
                        continue;
                    }
                    return k + 1 == path.len()
                        && self.outlined_elem(xt, x).is_ok_and(|el| {
                            let ty = el.component_type;
                            let sel = ty.resolve_prop(d.strings.get(name));
                            sel == Some(PropSel::TableList)
                                || ty.lists_points() && sel == Some(PropSel::At(PropAt::List))
                        });
                }
                Some((xt, x))
            }
            NodeKind::Element => self
                .outlined(t)
                .elems
                .iter()
                .position(|el| el.node == m)
                .map(|x| (t, ElemId::from_index(x))),
            _ => None,
        };
        at.is_some_and(|(xt, x)| {
            self.outlined_elem(xt, x).is_ok_and(|el| {
                let ty = el.component_type;
                super::values::is_a_list(ty)
                    || ty.lists_points() && ty.default_sel() == Some(PropSel::At(PropAt::List))
            }) || self.shows_a_list(xt, x)
        })
    }

    /// Whether element `e` of template `t` holds a scalar written as one:
    /// a math that holds its entries, whose content is literal text read
    /// as one value with no comma, no bracket that opens a value with
    /// entries and no reference, so no value it takes has coordinates.
    pub(in crate::compile) fn holds_scalar(&self, t: TemplateId, e: ElemId) -> bool {
        let el = self.elem(t, e);
        if el.node == NodeId::NONE
            || el.cloned
            || el.extend.is_some()
            || el.component_type != el.planned_as
            || el.component_type.resolve_prop("entries").is_none()
        {
            return false;
        }
        self.written_scalar(el.node)
    }

    /// Whether element node `n` is written as a scalar, as
    /// [`Self::holds_scalar`] says.
    fn written_scalar(&self, n: NodeId) -> bool {
        let d = self.dast;
        let children = d.children(n);
        if children.is_empty()
            || d.attr_peek(n, "format").is_some()
            || children
                .iter()
                .any(|&c| d.kind(c) != crate::dast::NodeKind::Text)
        {
            return false;
        }
        let Ok(mt) = self.math_text(children) else {
            return false;
        };
        !mt.tokens().is_empty()
            && mt.tokens().iter().all(|tok| {
                !matches!(
                    tok,
                    Token::Comma
                        | Token::Cell(_)
                        | Token::Open(_)
                        | Token::Close(_)
                        | Token::Opaque(_)
                        | Token::Latex(_)
                )
            })
    }

    /// Whether element `e` of template `t` is the item an iteration makes
    /// for its value, of no element written, its value a math (a tuple, an
    /// entry of a math list).
    fn iteration_math_item(&self, t: TemplateId, e: ElemId) -> bool {
        let el = self.elem(t, e);
        e.index() == 0
            && el.node == NodeId::NONE
            && el.component_type.handle_sel().is_none()
            && (el.component_type.default_sel())
                .and_then(|sel| el.component_type.sel_type(sel))
                .and_then(|ty| ty.value_kind())
                == Some(ValueKind::Math)
    }

    /// The most entries an item of the repeat that template `t` iterates
    /// over has, where its `for` writes each one, as a scalar (none) or a
    /// tuple (`for="(1,2) (3,4)"`): a coordinate's name past them names
    /// nothing (LISTS-1.3). None where some item isn't written so.
    fn entries_written_in_for(&self, t: TemplateId) -> Option<usize> {
        let (pt, pe) = self.outlined(t).parent?;
        let node = self.elem(pt, pe).node;
        if node == NodeId::NONE {
            return None;
        }
        let d = self.dast;
        let pieces = d.attr_children(d.attr(node, "for")?);
        let mut most = None;
        for &n in pieces {
            let k = match d.kind(n) {
                NodeKind::Element if self.written_scalar(n) => 0,
                NodeKind::Element => {
                    let kids = d.children(n);
                    if d.attr_peek(n, "format").is_some()
                        || kids.iter().any(|&c| d.kind(c) != NodeKind::Text)
                    {
                        return None;
                    }
                    let mt = self.math_text(kids).ok()?;
                    expr::tuple_entries(mt.tokens())?.len()
                }
                NodeKind::Text if d.str(n).trim().is_empty() => continue,
                _ => return None,
            };
            most = Some(most.map_or(k, |m: usize| m.max(k)));
        }
        most
    }

    /// Whether element `e` of template `t` is a math written as text that is
    /// a matrix in LaTeX, an array (`[1, 2]`), or an interval (`(1, 2]`, or a
    /// pair with `createIntervals`), and nothing else: a value with entries
    /// that are no coordinates (LISTS-1.3, #3241).
    /// One made from another (`extend="$m"`) with no text of its own holds
    /// the other's, read with the settings each writes.
    fn holds_no_coordinates(&self, ar: &Arenas, t: TemplateId, e: ElemId) -> bool {
        let d = self.dast;
        let own = |t, e| {
            let el = self.elem(t, e);
            (el.node != NodeId::NONE
                && !el.cloned
                && el.component_type == el.planned_as
                && el.component_type.handle_sel().is_some())
            .then_some(el.node)
        };
        let Some(mut node) = own(t, e) else {
            return false;
        };
        let (mut intervals, mut vectors, mut latex) = (None, None, false);
        let mut at = (t, e);
        for _ in 0..16 {
            let flag = |name| (d.attr_peek(node, name)).map(|_| self.attr_flag(node, name));
            intervals = intervals.or_else(|| flag("createIntervals"));
            vectors = vectors.or_else(|| flag("createVectors"));
            latex |= d.attr_peek(node, "format").is_some();
            if !d.children(node).is_empty() {
                break;
            }
            let Ok(Some(original)) = self.extended_original(ar, at.0, at.1) else {
                return false;
            };
            at = original;
            match own(at.0, at.1) {
                Some(n) => node = n,
                None => return false,
            }
        }
        let children = d.children(node);
        if children.iter().any(|&c| d.kind(c) != NodeKind::Text) {
            return false;
        }
        let text: String = children.iter().map(|&c| d.str(c)).collect();
        let text = text.trim();
        // One environment, from its beginning to the text's end.
        if latex {
            return text
                .strip_prefix("\\begin{")
                .and_then(|rest| rest.split_once("matrix}"))
                .and_then(|(kind, rest)| rest.strip_suffix(&format!("\\end{{{kind}matrix}}")))
                .is_some_and(|inside| !inside.contains("\\begin{"));
        }
        let Some(inside) = text
            .strip_prefix(['[', '('])
            .and_then(|rest| rest.strip_suffix([']', ')']))
            .filter(|inside| !inside.contains(['[', ']', '(', ')', '{', '}']))
        else {
            return false;
        };
        let pair = inside.matches(',').count() == 1;
        match (text.starts_with('['), text.ends_with(']')) {
            (true, true) => true,
            (false, false) => pair && intervals == Some(true) && vectors != Some(true),
            _ => pair,
        }
    }

    /// Whether element `e` of template `t` orders its operands (a `<sort>`,
    /// a `<shuffle>`) and every one it is given is a point: a reference
    /// naming one, or a point written in it, a pair of text beside one
    /// (#4405). Its entries are then points, two cells each (LISTS-2.3,
    /// #4313); not where one is written with another count of coordinates,
    /// each entry then a math.
    /// The type of the rows element `e` of template `t` makes for its
    /// entries, when it is a sort or a shuffle, which keeps where they are
    /// drawn (#4378): its `type`'s, a math's where it writes none.
    fn made_row_type(&self, t: TemplateId, e: ElemId) -> Option<ComponentType> {
        let el = &self.outlined(t).elems[e.index()];
        el.component_type.prop_index("rowAnchors")?;
        // A list of one type says which; a sort writes it.
        if crate::components::values::list::is_typed_list(el.component_type) {
            return Some(crate::components::entry_row_type(
                el.component_type.list_entry()?,
            ));
        }
        let written = (el.node != NodeId::NONE)
            .then(|| self.dast.attr_peek(el.node, "type"))
            .flatten()
            .and_then(|a| self.attr_text(a))
            .map(|s| s.trim().to_ascii_lowercase());
        Some(crate::components::entry_row_type(
            match written.as_deref() {
                Some("number") => EntryKind::Number,
                Some("text") => EntryKind::Text,
                Some("boolean") => EntryKind::Boolean,
                _ => EntryKind::Math,
            },
        ))
    }

    /// Whether the operands of element `e` of template `t`, or of what it
    /// copies, are bare text alone (`<sort>3 1 2</sort>`): its rows are made
    /// from them, with nothing of their own. An operand that is an element
    /// or a reference has an anchor of its own that a made row doesn't
    /// keep, so a property after an entry of it stays refused (#4378).
    fn literal_operands(&self, ar: &Arenas, mut t: TemplateId, mut e: ElemId) -> bool {
        let d = self.dast;
        for _ in 0..16 {
            let el = self.elem(t, e);
            let kids = if el.node == NodeId::NONE {
                &[][..]
            } else {
                d.children(el.node)
            };
            if kids.iter().any(|&n| d.kind(n) != NodeKind::Text) {
                return false;
            }
            if kids.iter().any(|&n| !d.str(n).trim().is_empty()) {
                return true;
            }
            // A copy whose referent planning hasn't named yet: as it will
            // be, which a later pass decides.
            let Some(of) = el.extend else {
                return el.node != NodeId::NONE
                    && ["extend", "copy", "copyWithState"]
                        .iter()
                        .any(|a| d.attr_peek(el.node, a).is_some());
            };
            let Some(target) = self.static_target(ar, t, of) else {
                return false;
            };
            (t, e) = target;
        }
        false
    }

    /// Whether sort or shuffle `e` of template `t` orders points alone, of
    /// two coordinates, `depth` orders in, each of the one before.
    fn orders_points(&self, ar: &mut Arenas, t: TemplateId, e: ElemId, depth: u8) -> bool {
        const DEEPEST: u8 = 32;
        let el = &self.outlined(t).elems[e.index()];
        if el.node == NodeId::NONE
            || el.component_type.resolve_prop("componentOrder").is_none()
            || depth > DEEPEST
        {
            return false;
        }
        // As outlining settled it, once it has: a sort of a sort of points
        // orders points too.
        if let Some(kind) = self.settled.order_kinds.get(&(t, e)) {
            return *kind == ValueKind::Point;
        }
        let d = self.dast;
        let node = el.node;
        let mut any = false;
        for &n in d.children(node) {
            match d.kind(n) {
                // Text beside points is pairs: the sort refuses any other.
                NodeKind::Text => {}
                NodeKind::Macro => {
                    let Ok(p) = self.plan_ref(ar, t, e, n) else {
                        return false;
                    };
                    // A list of them named whole, or a sort of one, is its
                    // points (#4717).
                    let plan = &ar.refs[p.index()];
                    let whole = (plan.prop.is_none() && plan.entries.is_empty())
                        .then(|| self.static_target(ar, t, p))
                        .flatten();
                    if let Some((rt, x)) = whole
                        && (rt, x) != (t, e)
                        && self.orders_points(ar, rt, x, depth + 1)
                    {
                        any = true;
                        continue;
                    }
                    let listed =
                        || whole.is_some_and(|(rt, x)| self.lists_plane_points(ar, rt, x, 0));
                    // A vector is ordered as its displacement, a point.
                    let vector = || {
                        self.ref_target_type(ar, t, p)
                            .ok()
                            .flatten()
                            .is_some_and(|ty| ty.resolve_prop("displacement").is_some())
                            && ar.refs[p.index()].prop.is_none()
                    };
                    if self.ref_value_kind(ar, t, p) != Some(ValueKind::Point)
                        && !vector()
                        && !listed()
                    {
                        return false;
                    }
                    if ar.refs[p.index()].entries.is_empty()
                        && let Some((rt, x)) = self.static_target(ar, t, p)
                        && self.written_dims(rt, x).is_some_and(|d| d != 2)
                    {
                        return false;
                    }
                    if self.names_three(ar, t, p, 0) {
                        return false;
                    }
                    any = true;
                }
                NodeKind::Element
                    if ComponentType::from_tag(d.str(n)).is_some_and(|ty| {
                        ty.resolve_prop("displacement").is_some()
                            || crate::components::PropType::Is(ty).value_kind()
                                == Some(ValueKind::Point)
                    }) =>
                {
                    let other = |x: &Child| match x {
                        Child::Elem(k) => {
                            self.elem(t, *k).node == n
                                && self.written_dims(t, *k).is_some_and(|d| d != 2)
                        }
                        _ => false,
                    };
                    if self.outlined(t).elems[e.index()].children.iter().any(other) {
                        return false;
                    }
                    any = true;
                }
                // A repeat of one point an iteration, which outlining has
                // yet to settle (#5140).
                NodeKind::Element => {
                    let mut listed = false;
                    for c in &self.outlined(t).elems[e.index()].children {
                        if let Child::Elem(k) = *c
                            && self.elem(t, k).node == n
                        {
                            listed = self.lists_plane_points(ar, t, k, 0);
                        }
                    }
                    if listed {
                        any = true;
                        continue;
                    }
                    let point = |x: &Child| {
                        let Child::Elem(k) = *x else { return false };
                        self.elem(t, k).node == n
                            && self.one_per_iteration(t, k).is_some_and(|(bt, x)| {
                                let ty = self.outlined(bt).elems[x.index()].component_type;
                                crate::components::PropType::Is(ty).value_kind()
                                    == Some(ValueKind::Point)
                                    && self.written_dims(bt, x).is_none_or(|d| d == 2)
                            })
                    };
                    if !self.outlined(t).elems[e.index()].children.iter().any(point) {
                        return false;
                    }
                    any = true;
                }
                _ => return false,
            }
        }
        any
    }

    /// Whether `x` of template `t` is a list of points, none of which its
    /// source writes with other than two coordinates: one that does is
    /// sorted as the maths its points are (#2989).
    pub(in crate::compile) fn lists_plane_points(
        &self,
        ar: &Arenas,
        t: TemplateId,
        x: ElemId,
        depth: u8,
    ) -> bool {
        self.elem(t, x).component_type.is_a_list_of_points()
            && !self.lists_in_space(ar, t, x, depth)
    }

    /// Whether list `x` of template `t`, or the one list it names or
    /// extends, is written with a point of other than two coordinates.
    fn lists_in_space(&self, ar: &Arenas, t: TemplateId, x: ElemId, depth: u8) -> bool {
        const DEEPEST: u8 = 32;
        let (el, d) = (self.elem(t, x), self.dast);
        if el.node == NodeId::NONE || depth > DEEPEST {
            return false;
        }
        let named = |p| {
            self.static_target(ar, t, p)
                .filter(|&at| at != (t, x))
                .is_some_and(|(rt, rx)| self.lists_in_space(ar, rt, rx, depth + 1))
        };
        if let Some(p) = el.extend
            && !el.cloned
        {
            return named(p);
        }
        let mut k = 0;
        while let Some(dims) = self.dims_written_at(ar, t, x, k + 1) {
            if dims != 2 {
                return true;
            }
            k += 1;
        }
        d.children(el.node).iter().any(|&m| {
            d.kind(m) == NodeKind::Macro
                && self
                    .source_named(t, el.name_scope, m)
                    .filter(|at| at.1 != (t, x))
                    .is_some_and(|(_, (rt, rx))| {
                        self.elem(rt, rx).component_type.lists_points()
                            && self.lists_in_space(ar, rt, rx, depth + 1)
                    })
        })
    }

    /// Whether, after the interface step `steps` ends with, some branch's
    /// element is written with the entry literal `index` names, or with
    /// entries no text tells (what the shown branch decides).
    fn some_branch_has_entry(&self, ar: &Arenas, steps: &[Step], index: &IndexPlan) -> bool {
        let Some(Step::Iface(cid, path)) = steps.last() else {
            return false;
        };
        self.choice(*cid)
            .branches
            .iter()
            .any(|&b| match self.iface_hit(b, path) {
                NameHit::One(x) => self
                    .written_entries(ar, b, x)
                    .is_none_or(|n| index.entry_in(n).is_some()),
                _ => false,
            })
    }

    /// [`Self::held_entries`] of the element a walk is at. After the
    /// interface step `steps` ends with, that is the first branch's: None
    /// where another branch's holds more, or none in cells of its own (a
    /// `<math>$m</math>`), so its entries are read inside its value.
    fn held_entries_at(
        &self,
        ar: &Arenas,
        (t, e): (TemplateId, ElemId),
        after_iface: bool,
        steps: &[Step],
    ) -> Option<usize> {
        let n = self.held_entries(ar, t, e)?;
        let Some(Step::Iface(cid, path)) = steps.last().filter(|_| after_iface) else {
            return Some(n);
        };
        self.choice(*cid)
            .branches
            .iter()
            .all(|&b| match self.iface_hit(b, path) {
                NameHit::One(x) => self.held_entries(ar, b, x).is_some_and(|k| k <= n),
                _ => false,
            })
            .then_some(n)
    }

    /// How many entries the value of element `e` of template `t` has,
    /// where it is an operator on each entry of a tuple written as its
    /// content (a `<round>` of `(1.4, 2.2)`): its `list` has as many
    /// (LISTS-1.2, #4872). None for any other.
    pub(in crate::compile) fn kept_entries(&self, t: TemplateId, e: ElemId) -> Option<usize> {
        let el = self.elem(t, e);
        if el.node == NodeId::NONE
            || el.component_type != el.planned_as
            || !el.component_type.def().flags.keeps_entries
        {
            return None;
        }
        let mt = self.math_text(self.dast.children(el.node)).ok()?;
        let entries = expr::tuple_entries(mt.tokens())?;
        Some(entries.len()).filter(|&n| crate::components::values::math::holds_entries(n))
    }

    /// An entry of the entries element `e` of template `t` holds, by
    /// `index`: the prop that is the named sequence `entries`, its index an
    /// entry step on it (as `$s.means[2]`, ADR 0086). A literal past them is
    /// an error (DIAGNOSTICS-2.7).
    fn held_entry(
        &self,
        index: IndexPlan,
        n: usize,
        (t, e): (TemplateId, ElemId),
        display: impl std::fmt::Display,
        entries: &mut Vec<EntryIndex>,
    ) -> Result<RefProp> {
        let ty = self.elem(t, e).component_type;
        self.entry_written(&index, n, t, e, &display)?;
        let sel = ty
            .resolve_prop("entries")
            .expect("a math holding its entries has `entries`");
        entries.push(EntryIndex { index, width: 1 });
        Ok(RefProp::of(ty, sel))
    }

    /// Whether element `e` of template `t` was made for a property of what
    /// a branch holds (#4514).
    pub(in crate::compile) fn reads_a_branch_prop(&self, t: TemplateId, e: ElemId) -> bool {
        self.settled.branch_prop_elems.contains(&(t, e))
    }

    /// The steps from element `e` of template `t` to what describes it as
    /// `name` says (`title`), where that is in each case or option of a
    /// choice it holds, and the one in the first.
    fn described_through(
        &self,
        t: TemplateId,
        e: ElemId,
        name: &str,
    ) -> Option<(TemplateId, ElemId, Vec<Step>)> {
        let &ty = (crate::components::DESCRIBED_THROUGH.iter()).find(|ty| ty.tag() == name)?;
        let kids = &self.outlined(t).elems[e.index()].children;
        let Description::InEach(cid, x) = self.description(t, kids, ty) else {
            return None;
        };
        let path: Box<[NameId]> = Box::new([self.names().id(&description_name(ty))?]);
        let def = self.choice(cid);
        // Named once the choices are outlined.
        if !(def.branches.iter()).all(|&b| self.names().entry(b, ROOT_SCOPE, path[0]).is_some()) {
            return None;
        }
        let (b, k) = self.iface_path_target(cid, &path)?;
        let mut steps = vec![Step::Elem(x)];
        if !def.reactive {
            steps.push(Step::Item(Collection::Picks, IndexPlan::constant(1)));
        }
        steps.push(Step::Iface(cid, path));
        Some((b, k, steps))
    }

    /// Whether element `e` of template `t` is the text made of what a case
    /// or an option holds.
    pub(in crate::compile) fn holds_case_text(&self, t: TemplateId, e: ElemId) -> bool {
        self.settled.case_text_elems.contains(&(t, e))
    }

    /// Whether `el` is a text written of words alone, with no attribute.
    pub(in crate::compile) fn is_words_alone(&self, el: &Elem) -> bool {
        let d = self.dast;
        matches!(
            el.component_type.text_kind(),
            Some(crate::components::TextKind::Text(_))
        ) && el.node != NodeId::NONE
            && d.attrs(el.node).next().is_none()
            && (d.children(el.node).iter()).all(|&n| d.kind(n) == NodeKind::Text)
    }

    /// The name of the text made in each case or option of choice `cid`.
    pub(in crate::compile) fn case_text_name(&self, cid: ChoiceId) -> Option<NameId> {
        self.settled.case_texts.get(&cid).copied()
    }

    /// What outlining made for property `name` after choice `cid`, where
    /// its branches each give it in their own way (#4514).
    fn branch_prop(&self, cid: ChoiceId, name: &str) -> Option<&'a BranchProp> {
        if self.settled.branch_props.is_empty() {
            return None;
        }
        self.settled.branch_props.get(&(cid, name.trim().into()))
    }

    /// `at`, the step to a name of a choice in reference `m`, or, where
    /// some branches name a list by it and others a sort or a group of one
    /// of these, the step to the lists made of them ([`Settled::ordered_lists`]).
    /// A group is still shown whole as it is, with its own `hide`; what
    /// follows its name (`further`) and what reads its items read the list.
    fn ordered_step(
        &self,
        at: (Step, TemplateId, ElemId),
        m: NodeId,
        further: bool,
    ) -> (Step, TemplateId, ElemId) {
        if self.settled.ordered_lists.is_empty() {
            return at;
        }
        let Step::Iface(cid, path) = &at.0 else {
            return at;
        };
        let [id] = path[..] else { return at };
        let Some(made) = self.settled.ordered_lists.get(&(*cid, id)) else {
            return at;
        };
        let lists = self.dast.case_lists();
        let copied = || lists.is_some_and(|lists| lists.copied.contains(&m));
        let operand = || lists.is_some_and(|lists| lists.operands.contains(&m));
        if !further && ((!made.of_sorts && !operand()) || copied()) {
            return at;
        }
        let first = self.choice(*cid).branches.first();
        match first.and_then(|&b| Some((b, self.names().entry(b, ROOT_SCOPE, made.list)?))) {
            Some((b, x)) => (Step::Iface(*cid, Box::new([made.list])), b, x),
            None => at,
        }
    }

    /// The items of shuffle `x` of template `t`, where each is a component
    /// or a group of several moved whole, written in it or, in this
    /// template, named by a reference in it (LISTS-2.5, #3163).
    pub(in crate::compile) fn items_shuffled(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        x: ElemId,
    ) -> Option<Vec<ElemId>> {
        if !self.elem(t, x).component_type.orders_by_draw() {
            return None;
        }
        let whole = |rt: TemplateId, y: ElemId| {
            let el = self.elem(rt, y);
            // A conditional that shows one thing or nothing (a
            // `<feedback>`, #3767) is one.
            let one = match el.body {
                Body::Plain => true,
                Body::Choice(cid) => {
                    let of = self.choice(cid);
                    of.reactive && of.branches.len() == 1
                }
                _ => false,
            };
            rt == t && one && self.kept_whole(rt, y)
        };
        let named = |ar: &Arenas, p: RefId| {
            let (rt, y) = self.static_target(ar, t, p)?;
            (ar.refs[p.index()].prop.is_none() && whole(rt, y)).then_some(y)
        };
        (self.list_items(t, x).iter())
            .map(|c| match *c {
                Child::Elem(y) => match self.elem(t, y).extend {
                    Some(p)
                        if self.elem(t, y).node == NodeId::NONE
                            && !matches!(self.elem(t, y).body, Body::Choice(_)) =>
                    {
                        named(ar, p)
                    }
                    _ => whole(t, y).then_some(y),
                },
                Child::Macro(id) => {
                    let m = self.outlined(t).ref_children[id.index()].node;
                    let n = ar.refs.len();
                    let p = self.plan_ref_naming(ar, t, x, m).ok();
                    let y = p.and_then(|p| named(ar, p));
                    ar.truncate_refs(n);
                    y
                }
                Child::Text(_) => None,
            })
            .collect()
    }

    /// The choice element `x` is, at the end of path `steps` from template
    /// `at`, and the name of the list made in each case for the whole of it.
    fn whole_list(&self, steps: &[Step], at: TemplateId, x: ElemId) -> Option<(ChoiceId, NameId)> {
        if !steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        let Body::Choice(cid) = self.outlined(at).elems[x.index()].body else {
            return None;
        };
        let id = self.settled.case_lists.get(&(cid, Box::from([])))?;
        Some((cid, *id))
    }

    /// The choice whose cases' whole contents `plan` reads, by the list made
    /// of them in each ([`Self::whole_list`]).
    pub(in crate::compile) fn whole_cases_list(&self, plan: &RefPlan) -> Option<ChoiceId> {
        match plan.steps.last() {
            Some(Step::Iface(cid, path))
                if plan.prop.is_none()
                    && plan.entries.is_empty()
                    && !path.is_empty()
                    && self.settled.case_lists.get(&(*cid, Box::from([]))) == path.first() =>
            {
                Some(*cid)
            }
            _ => None,
        }
    }

    /// Whether the elements named `id` in the branches of choice `cid` are
    /// lists of values of one type, whatever their lengths.
    pub(in crate::compile) fn lists_of_one_type(&self, cid: ChoiceId, id: NameId) -> bool {
        let types: Option<Vec<ComponentType>> = (self.choice(cid).branches.iter())
            .map(|&b| {
                let x = self.names().entry(b, ROOT_SCOPE, id)?;
                Some(self.outlined(b).elems[x.index()].component_type)
            })
            .collect();
        types.is_some_and(|types| {
            types.iter().all(|&ty| ty.live_len().is_some())
                && (types.iter().all(|&ty| ty == types[0])
                    || crate::components::types::join_lists(&types).is_some())
        })
    }

    pub(in crate::compile) fn iface_step(
        &self,
        cid: ChoiceId,
        name: &str,
        display: impl std::fmt::Display,
    ) -> Result<(Step, TemplateId, ElemId)> {
        let name = name.trim();
        let def = self.choice(cid);
        let found = def
            .branches
            .iter()
            .find_map(|&b| match self.name_at(b, ROOT_SCOPE, name) {
                NameHit::One(x) => Some((b, x)),
                _ => None,
            });
        let Some((tpl, elem)) = found else {
            // A property of what each branch holds, read there by an
            // element made for it (#4514).
            if let Some(p) = self.branch_prop(cid, name)
                && let Some(&b) = def.branches.first()
                && let Some(x) = self.names().entry(b, ROOT_SCOPE, p.id)
            {
                return Ok((Step::Iface(cid, Box::new([p.id])), b, x));
            }
            return Err(Error::UnknownName(display.to_string()));
        };
        let id = self.names().id(name).expect("a name a branch carries");
        // Through a choice in a branch that holds more than it, with no
        // element made to read it: the choice there is not the component.
        if def
            .branches
            .iter()
            .any(|&b| self.through_inner_choice(b, &[id]))
        {
            return Err(Error::Unsupported(format!(
                "'${display}': a name inside a choice in another choice"
            )));
        }
        // A branch carries the name, so the name table has it. Which
        // names references use is sealing's to gather (ADR 0031).
        Ok((Step::Iface(cid, Box::new([id])), tpl, elem))
    }

    /// The conditional that is all list of components `e` of template `t`
    /// holds, each case one list of components: what a list made from a
    /// name the cases declare copies (LISTS-1.8, #3840).
    pub(in crate::compile) fn cases_listed(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(ElemId, ChoiceId)> {
        if !self.outlined(t).elems[e.index()]
            .component_type
            .plays(Role::ItemList)
        {
            return None;
        }
        let [Child::Elem(x)] = self.list_items(t, e)[..] else {
            return None;
        };
        let Body::Choice(cid) = self.outlined(t).elems[x.index()].body else {
            return None;
        };
        let def = self.choice(cid);
        (def.reactive
            && def
                .branches
                .iter()
                .all(|&b| self.list_of_components_in(b).is_some()))
        .then_some((x, cid))
    }

    /// Which of `items`, a list of components' in template `t`, index
    /// `index` reads, where a repeat or a select among them makes several
    /// (LISTS-2.5).
    pub(in crate::compile) fn item_made_by(
        &self,
        t: TemplateId,
        items: &[Child],
        index: &IndexPlan,
    ) -> ItemMade {
        let body = |c: &Child| match c {
            Child::Elem(x) => Some((*x, &self.outlined(t).elems[x.index()].body)),
            _ => None,
        };
        let several = |c: &Child| match body(c) {
            Some((_, Body::Repeat { .. } | Body::Collect { .. })) => true,
            Some((_, Body::Choice(cid))) => {
                let def = self.choice(*cid);
                !def.reactive && def.num_to_select != Some(1)
            }
            _ => false,
        };
        // A copy of a sort or a shuffle of components: as many as it orders.
        let ordered = |c: &Child| match *c {
            Child::Elem(x) => Some((x, self.orders_components(t, x)?)),
            _ => None,
        };
        let several = |c: &Child| several(c) || ordered(c).is_some();
        if !items.iter().any(several) {
            return ItemMade::NoneMade;
        }
        let Some(mut k) = index.constant_value() else {
            // Which it is is told of a repeat alone.
            return match items {
                [c] if let Some((x, Body::Repeat { template })) = body(c) => {
                    ItemMade::Iteration(x, *template, index.clone())
                }
                [c] if let Some((x, Body::Collect { .. })) = body(c) => {
                    ItemMade::Gathered(x, index.clone())
                }
                _ => ItemMade::NotCounted,
            };
        };
        let asked = k;
        for (i, c) in items.iter().enumerate() {
            let made = match body(c) {
                _ if !several(c) => Some(1),
                // Its children, a `$ref` to a component among them.
                _ if let Some((x, _)) = ordered(c) => {
                    let held = (self.outlined(t).elems[x.index()].children.iter())
                        .filter(|c| !matches!(c, Child::Text(_)));
                    i64::try_from(held.count()).ok()
                }
                Some((x, Body::Repeat { .. })) => self.written_iterations(t, x),
                Some((_, Body::Choice(cid))) => self.choice(*cid).num_to_select.map(i64::from),
                _ => None,
            };
            if made.is_none_or(|n| k <= n) || k < 1 {
                let ip = IndexPlan::constant(k);
                return match body(c) {
                    _ if !several(c) => ItemMade::Written(i as i64 + 1),
                    _ if let Some((x, order)) = ordered(c) => ItemMade::Ordered(x, order, ip),
                    // Past a count only the run knows, another may hold it.
                    _ if made.is_none() && i + 1 < items.len() => ItemMade::NotCounted,
                    Some((x, Body::Repeat { template })) => ItemMade::Iteration(x, *template, ip),
                    Some((x, Body::Collect { .. })) => ItemMade::Gathered(x, ip),
                    Some((x, Body::Choice(cid))) => ItemMade::Pick(x, *cid, ip),
                    _ => ItemMade::NotCounted,
                };
            }
            k -= made.unwrap_or_default();
        }
        ItemMade::PastAll(asked - k)
    }

    /// The components written in value list `e` of template `t` before any
    /// text or reference, an entry each at its place: what `$l[k].prop`
    /// reads a property of, at a literal place `k` (LISTS-1.5). Those of a
    /// `<group>` or a typed list written in it stand in its place, each an
    /// entry of `e`. One after a reference, text or anything else whose
    /// count of entries isn't read here is not at its place among the
    /// components: what comes before adds entries of its own. None where
    /// none is.
    fn authored_entries(&self, t: TemplateId, e: ElemId) -> Option<Vec<WrittenEntry>> {
        let ty = self.outlined(t).elems[e.index()].component_type;
        if ty.default_sel() != Some(PropSel::At(PropAt::List))
            || ty.list_width() != 1
            // The entries of the list it extends come before its own.
            || (self.outlined(t).elems[e.index()].extend.is_some()
                && !self.outlined(t).elems[e.index()].cloned)
        {
            return None;
        }
        let mut kids = Vec::new();
        self.entries_within(t, e, 0, &mut kids);
        (!kids.is_empty()).then_some(kids)
    }

    /// The components written in `e`, a list or a `<group>` in one, that
    /// are an entry each ([`Self::authored_entries`]), pushed on `out` up
    /// to the first thing that is not: whether that is all of them.
    fn entries_within(
        &self,
        t: TemplateId,
        e: ElemId,
        depth: usize,
        out: &mut Vec<WrittenEntry>,
    ) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        let mut kids = Vec::new();
        let mut whole = true;
        for c in &el.children {
            match c {
                Child::Elem(x) => kids.push(*x),
                Child::Text(s) if self.dast.strings.get(*s).trim().is_empty() => {}
                _ if depth == 0 => return false,
                _ => {
                    whole = false;
                    break;
                }
            }
        }
        // Its written children: the outline keeps no reference or text
        // written beside elements, each of which adds entries before the
        // elements after it, so only those before the first are at their
        // place among the elements.
        let d = self.dast;
        if el.node != NodeId::NONE {
            let written = d.children(el.node);
            let blank = |c: NodeId| match d.kind(c) {
                NodeKind::Element => true,
                NodeKind::Text => d.str(c).trim().is_empty(),
                _ => false,
            };
            let before = written
                .iter()
                .take_while(|&&c| blank(c))
                .filter(|&&c| d.kind(c) == NodeKind::Element)
                .count();
            whole &= written.iter().all(|&c| blank(c));
            kids.truncate(before);
        }
        for x in kids {
            let el = &self.outlined(t).elems[x.index()];
            let ty = el.component_type;
            let group = ty.plays(Role::Group);
            let list = crate::components::values::list::holds_sources(ty);
            if list && matches!(el.body, Body::Plain) && self.written_text_only(el) {
                // A list of its own text: its words, where they are plain
                // ones; else at least the first.
                if el.node == NodeId::NONE {
                    return false;
                }
                let text: String = d.children(el.node).iter().map(|&c| d.str(c)).collect();
                let plain = text
                    .chars()
                    .all(|c| c.is_alphanumeric() || c.is_whitespace());
                let n = text.split_whitespace().count();
                let known = if plain { n } else { n.min(1) };
                out.extend(std::iter::repeat_n(WrittenEntry::TextOf(x), known));
                if !plain || n == 0 {
                    return false;
                }
            } else if ty.tag() == "sequence"
                && matches!(el.body, Body::Plain)
                && el.extend.is_none()
                && !el.cloned
            {
                // A sequence of literal parameters: its values, of no hide
                // of their own and hidden with it, as a list's words are.
                let Some(n) = self.literal_sequence_count(el) else {
                    return false;
                };
                out.extend(std::iter::repeat_n(WrittenEntry::TextOf(x), n as usize));
            } else if group || list {
                // What an extend brings is as many entries as this doesn't
                // read.
                if depth >= 8
                    || !matches!(el.body, Body::Plain)
                    || el.extend.is_some()
                    || el.cloned
                    || el.children.is_empty()
                    || !self.entries_within(t, x, depth + 1, out)
                {
                    return false;
                }
            } else if !matches!(el.body, Body::Plain)
                || ty.live_len().is_some()
                || ty.gathers()
                || ty.lists_items()
                || ty.default_sel() == Some(PropSel::At(PropAt::List))
            {
                return false;
            } else {
                out.push(WrittenEntry::Component(x));
            }
        }
        whole
    }

    /// A bare `$x` (first name `name`, first part `part`) whose lookup
    /// found choice `e0` of template `t` by a name of its branches: the
    /// steps into the interface, pushed on `steps`, and where it lands.
    #[allow(clippy::too_many_arguments)]
    fn bare_iface(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e0: ElemId,
        m: NodeId,
        names: &[StrId],
        parts: &[crate::dast::PathPart],
        display: &dyn std::fmt::Display,
        steps: &mut Vec<Step>,
    ) -> Result<Option<(TemplateId, ElemId)>> {
        let d = self.dast;
        let (name, part) = (names[0], parts[0]);
        let el = &self.outlined(t).elems[e0.index()];
        let Body::Choice(cid) = el.body else {
            return Ok(None);
        };
        if el.name != StrId::NONE && self.names().id_of(d, el.name) == self.names().id_of(d, name) {
            return Ok(None);
        }
        if !self.choice(cid).reactive {
            steps.push(Step::Item(Collection::Picks, IndexPlan::constant(1)));
        }
        if self.response_in_branches(cid, names) {
            return Err(if self.settled.answers_outlined {
                self.response_in_branches_refused(
                    ar,
                    cid,
                    d.macro_path(m).len() - names.len(),
                    names,
                    m,
                )
            } else {
                Error::NoResponse(display.to_string())
            });
        }
        if let Some(error) = self.inner_name_refused(cid, names, parts, m) {
            return Err(error);
        }
        let (step, tpl, x) = self.iface_step(cid, d.strings.get(name), display)?;
        steps.push(step);
        // An index reads into the component the name stands for, in
        // whichever branch is shown, as after `$cc.x` (#3840): not yet
        // into a choice or a repeat there.
        if d.part_indices(part).next().is_some()
            && matches!(
                self.outlined(tpl).elems[x.index()].body,
                Body::Repeat { .. } | Body::Choice(_)
            )
        {
            return Err(Error::Banned(format!(
                "'${display}': an index after an interface name"
            )));
        }
        Ok(Some((tpl, x)))
    }

    /// Whether interface path `id` of choice `cid` names, in some branch,
    /// a collect whose settling failed, so it gathers nothing and is in
    /// error.
    fn iface_collects_nothing(&self, cid: ChoiceId, id: &[NameId]) -> bool {
        self.choice(cid)
            .branches
            .iter()
            .any(|&b| match self.iface_hit(b, id) {
                NameHit::One(x) => self.collects_nothing(b, x),
                _ => false,
            })
    }

    /// The collect that gathers what collect `e` of template `t` will, one
    /// not settled yet: what it is made from, in the same template, where it
    /// is an extend or a copy that writes nothing else (`<collect
    /// extend="$c"/>`), through as many of them (#5547).
    fn collect_it_extends(&self, ar: &mut Arenas, t: TemplateId, e: ElemId) -> Option<ElemId> {
        let (d, mut at) = (self.dast, e);
        for _ in 0..64 {
            let el = &self.outlined(t).elems[at.index()];
            if matches!(el.body, Body::Collect { .. }) {
                return (at != e).then_some(at);
            }
            if !self.collects_nothing(t, at)
                || el.node == NodeId::NONE
                || d.kind(el.node) != NodeKind::Element
                || !d.children(el.node).iter().all(|&n| self.is_not_content(n))
            {
                return None;
            }
            let mut from = None;
            for a in d.attrs(el.node) {
                let name = d.attr_name(a);
                if crate::dast::is_extend_attr(name) {
                    from = Some(a);
                } else if name != "name" {
                    return None;
                }
            }
            let m = self.single_macro(from?)?;
            let scope = el.name_scope;
            at = self.speculatively(ar, |ar| {
                let p = self.plan_ref_naming(ar, t, scope, m).ok()?;
                let plan = &ar.refs[p.index()];
                let whole = plan.prop.is_none() && plan.entries.is_empty() && plan.hops == 0;
                match plan.steps[..] {
                    [Step::Elem(x)] if whole => Some(x),
                    _ => None,
                }
            })?;
        }
        None
    }

    /// Whether element `e` of template `t` is a collect whose settling
    /// failed (no `componentType`, or one written with a reference), so it
    /// gathers nothing and is in error; boxed once planned.
    fn collects_nothing(&self, t: TemplateId, e: ElemId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        matches!(
            el.component_type.def().settle,
            Some(crate::components::Settle::CollectsByAttr(..))
        ) && !matches!(el.body, Body::Collect { .. })
            && el.extend.is_none()
    }

    /// The type interface path `id` of choice `cid` joins at over the
    /// branches that have it, a number beside a math a math (CHOICES-1.5).
    pub(in crate::compile) fn iface_join(
        &self,
        cid: ChoiceId,
        id: &[NameId],
    ) -> Option<ComponentType> {
        let types: Vec<ComponentType> = self
            .choice(cid)
            .branches
            .iter()
            .filter_map(|&b| match self.iface_hit(b, id) {
                NameHit::One(x) => Some(self.outlined(b).elems[x.index()].component_type),
                _ => None,
            })
            .collect();
        crate::components::types::join(&types)
    }

    /// A path ending at an interface name is read through a stand-in of
    /// its type: a type none can be made for is refused at the reference,
    /// which the choice outlives (sealing refuses the planned type).
    fn iface_stand_in(&self, steps: &[Step], ar: &Arenas) -> Result<()> {
        let (case_copy, evaluated) = (ar.case_copy, ar.evaluated);
        // A collect that gathers nothing in a branch is in error, that
        // error the one cause: sealing makes its reader report nothing
        // more and show a blank (DIAGNOSTICS-2.4, #4671).
        if let Some(Step::Iface(cid, id)) = steps.last()
            && !id.is_empty()
            && self.iface_collects_nothing(*cid, id)
        {
            return Ok(());
        }
        // A conditional in each case whose own cases hold text: what it
        // shows is no one component a stand-in could be, and would read as
        // a blank (#3840).
        if let Some(Step::Iface(cid, id)) = steps.last()
            && !id.is_empty()
            && self.iface_choice_of_text(*cid, id)
        {
            return Err(Error::Unsupported(format!(
                "a <conditionalContent> whose cases hold text, named in each case ('{}'): write each case's text in a <text>",
                self.names().path_text(id)
            )));
        }
        if let Some(Step::Iface(cid, id)) = steps.last()
            && !id.is_empty()
            && let Some(ty) = self.iface_join(*cid, id)
            // What a group or a select stands for, and whether that can be
            // copied, is sealing's to decide.
            && !ty.plays(crate::components::Role::Group)
            && !self.iface_is_choice(*cid, id)
            // A container a copy or extend reads is copied case by case
            // by outlining (#3840); read whole anywhere else, refused here.
            && !(case_copy && ty.container())
            && !(case_copy && self.iface_collection(*cid, id).is_some())
            && !self.iface_all_collections(*cid, id)
            && !(evaluated && ty.prop_index("evalExpr").is_some())
            // What waits on an action is linked to each case's (#3163).
            && !ar.waited_on
            && (!ty.copyable() || ty.symbolic() || ty.def().flags.warns_when_dropped)
        {
            return Err(Error::Unsupported(format!(
                "a <{}> in a branch interface ('{}')",
                ty.tag(),
                self.names().path_text(id)
            )));
        }
        Ok(())
    }

    /// Whether interface name `id` of choice `cid` names, in some branch,
    /// a conditional one of whose cases holds text of its own.
    fn iface_choice_of_text(&self, cid: ChoiceId, id: &[NameId]) -> bool {
        self.choice(cid).branches.iter().any(|&b| {
            let NameHit::One(x) = self.iface_hit(b, id) else {
                return false;
            };
            let Body::Choice(inner) = self.outlined(b).elems[x.index()].body else {
                return false;
            };
            let def = self.choice(inner);
            def.reactive
                && def.branches.iter().any(|&ib| {
                    self.outlined(ib).children.iter().any(|c| {
                        matches!(c, Child::Text(s) if !self.dast.strings.get(*s).trim().is_empty())
                    })
                })
        })
    }

    /// Whether interface name `id` of choice `cid` names a choice (a
    /// `<select>`) in its first branch, which stands for what it picks.
    fn iface_is_choice(&self, cid: ChoiceId, id: &[NameId]) -> bool {
        self.choice(cid).branches.first().is_some_and(|&b| {
            matches!(self.iface_hit(b, id), NameHit::One(x)
                if matches!(self.outlined(b).elems[x.index()].body, Body::Choice(_)))
        })
    }

    /// What interface path `path` of choice `cid` names in the first
    /// branch where it names one element.
    pub(in crate::compile) fn iface_path_target(
        &self,
        cid: ChoiceId,
        path: &[NameId],
    ) -> Option<(TemplateId, ElemId)> {
        self.choice(cid)
            .branches
            .iter()
            .find_map(|&b| match self.iface_hit(b, path) {
                NameHit::One(x) => Some((b, x)),
                _ => None,
            })
    }

    /// What interface path `path` names in branch `b`: the empty path is
    /// the branch's one component (an extend of a reactive choice whose
    /// cases each hold one, ADR 0076 §5).
    /// Where interface name `path` of choice `cid` is a choice `x` of
    /// template `t` in each branch, and stands for one value type with a
    /// handle (a math) in every branch, the element it stands for in its
    /// first case, followed down through choices: what an index after the
    /// name is read as. None for anything else.
    fn stood_value(
        &self,
        cid: ChoiceId,
        path: &[NameId],
        t: TemplateId,
        x: ElemId,
    ) -> Option<(TemplateId, ElemId)> {
        let ty = self.iface_stand_type(cid, path)?;
        ty.handle_sel()?;
        let (mut t, mut x) = (t, x);
        for _ in 0..8 {
            let Body::Choice(c) = self.outlined(t).elems[x.index()].body else {
                return (self.outlined(t).elems[x.index()].component_type == ty).then_some((t, x));
            };
            let b = *self.choice(c).branches.first()?;
            x = self.one_elem(b)?;
            t = b;
        }
        None
    }

    /// The element reference `p` names in the one option of a select,
    /// read through a pick (`$o[2].r`): the same element in every pick,
    /// so what is written there (#3901). None for any other path.
    pub(in crate::compile) fn one_option_target(
        &self,
        ar: &Arenas,
        p: RefId,
    ) -> Option<(TemplateId, ElemId)> {
        let plan = &ar.refs[p.index()];
        let (Some(Step::Iface(cid, path)), Some(Step::Item(Collection::Picks, _))) =
            (plan.steps.last(), plan.steps.iter().rev().nth(1))
        else {
            return None;
        };
        let def = self.choice(*cid);
        let [b] = def.branches[..] else {
            return None;
        };
        if def.reactive || plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        match self.iface_hit(b, path) {
            NameHit::One(x) => Some((b, x)),
            _ => None,
        }
    }

    /// Report each index of `m`, a reference in error, that reads
    /// the value `m` is written in (`<number name="j">$g[$j]</number>`): a
    /// cycle of its own, which only a reference that reads is found on
    /// (NAMES-1.7).
    fn index_reads_its_reader(&self, ar: &mut Arenas, t: TemplateId, scope: ElemId, m: NodeId) {
        let d = self.dast;
        // A component with a value, with `m` in its content.
        let holds = |x: ElemId| {
            let el = &self.outlined(t).elems[x.index()];
            let of = crate::components::PropType::Is(el.component_type);
            if el.node == NodeId::NONE || of.value_kind().is_none() {
                return false;
            }
            let mut inside = d.children(el.node).to_vec();
            while let Some(n) = inside.pop() {
                if n == m {
                    return true;
                }
                if d.kind(n) == NodeKind::Element {
                    inside.extend(d.children(n));
                }
            }
            false
        };
        let mut read: Vec<NodeId> = (d.macro_parts(m))
            .flat_map(|part| d.part_indices(part))
            .flatten()
            .copied()
            .collect();
        read.retain(|&n| d.kind(n) == NodeKind::Macro);
        for n in read {
            if let &[name] = d.macro_path(n)
                && matches!(self.lookup(t, scope, name), Ok(Some((0, x))) if holds(x))
            {
                ar.error_at(n, &Error::Cycle(format!("${}", d.macro_display(n))));
            }
        }
    }

    pub(in crate::compile) fn iface_hit(&self, b: TemplateId, path: &[NameId]) -> NameHit {
        if path.is_empty() {
            return self.one_elem(b).map_or(NameHit::None, NameHit::One);
        }
        match self.names().at_path(b, path) {
            NameHit::One(x) => NameHit::One(x),
            other => self
                .through_held_choice(b, path)
                .or_else(|| self.through_named_choice(b, path))
                .map_or(other, NameHit::One),
        }
    }

    /// The choice `e` of template `t`, a conditional or a select of one
    /// pick, when each of its branches holds one component, named `id`:
    /// that component in its first branch (#3894).
    fn in_each_branch_of(
        &self,
        t: TemplateId,
        e: ElemId,
        id: NameId,
    ) -> Option<(TemplateId, ElemId)> {
        let Body::Choice(c) = self.outlined(t).elems[e.index()].body else {
            return None;
        };
        let def = self.choice(c);
        if !(def.reactive || def.num_to_select == Some(1)) || def.branches.is_empty() {
            return None;
        }
        let mut first = None;
        for &b in &def.branches {
            let z = self.one_elem(b)?;
            if !matches!(self.names().at_path(b, &[id]), NameHit::One(w) if w == z)
                || self.shows_from_inside(b, z, id) && self.in_each_branch_of(b, z, id).is_none()
            {
                return None;
            }
            first.get_or_insert((b, z));
        }
        first
    }

    /// Whether element `e` of template `t`, which the name table has for
    /// `id`, is a choice that shows a component of that name inside it, not
    /// the component itself (CHOICES-1.5).
    pub(in crate::compile) fn shows_from_inside(
        &self,
        t: TemplateId,
        e: ElemId,
        id: NameId,
    ) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        matches!(el.body, Body::Choice(_))
            && (el.name == StrId::NONE || self.names().id_of(self.dast, el.name) != Some(id))
    }

    /// Whether interface path `path` names, in branch `b`, a component
    /// inside a choice there that holds more than it, so the choice is no
    /// stand-in for it: an element made for the path reads it
    /// ([`Settled::inner_names`]).
    pub(in crate::compile) fn through_inner_choice(&self, b: TemplateId, path: &[NameId]) -> bool {
        let mut scope = ROOT_SCOPE;
        for (k, &id) in path.iter().enumerate() {
            let last = k + 1 == path.len();
            // A choice found below another name (a section's) is no member
            // of the interface.
            let mut member = k == 0;
            let inner = match self.names().entry(b, scope, id) {
                Some(e) if e == crate::compile::ir::names::AMBIGUOUS => return false,
                Some(e) if self.shows_from_inside(b, e, id) => e,
                Some(e) => {
                    scope = e;
                    continue;
                }
                None if scope != ROOT_SCOPE => {
                    member = k == 1;
                    scope
                }
                None => return false,
            };
            return self.shown_inside(b, inner, &path[k..])
                && !(last && member && self.in_each_branch_of(b, inner, id).is_some());
        }
        false
    }

    /// Whether the one name of `path` is, in branch `b`, a choice there
    /// that stands for the component of that name each of its branches
    /// holds ([`Self::in_each_branch_of`]), not one of that name, and
    /// `next`, the name written after it, names no component inside any of
    /// those, nor are they groups, which hold names: a property of theirs.
    pub(in crate::compile) fn through_inner_stand_in(
        &self,
        b: TemplateId,
        path: &[NameId],
        next: StrId,
    ) -> bool {
        let &[id] = path else {
            return false;
        };
        let Some(e) = self.names().entry(b, ROOT_SCOPE, id) else {
            return false;
        };
        if e == crate::compile::ir::names::AMBIGUOUS
            || !self.shows_from_inside(b, e, id)
            || self.in_each_branch_of(b, e, id).is_none()
        {
            return false;
        }
        let Body::Choice(c) = self.outlined(b).elems[e.index()].body else {
            return false;
        };
        let Some(next) = self.names().id_of(self.dast, next) else {
            return true;
        };
        self.choice(c).branches.iter().all(|&ib| {
            self.one_elem(ib).is_some_and(|z| {
                let el = &self.outlined(ib).elems[z.index()];
                !matches!(el.body, Body::Choice(_))
                    && !el.component_type.plays(Role::Group)
                    && self.names().entry(ib, z, next).is_none()
            })
        })
    }

    /// Whether some branch of choice `e` of template `t`, one that shows
    /// its names, has a component at `path`.
    fn shown_inside(&self, t: TemplateId, e: ElemId, path: &[NameId]) -> bool {
        let Body::Choice(c) = self.outlined(t).elems[e.index()].body else {
            return false;
        };
        let def = self.choice(c);
        (def.reactive || def.num_to_select == Some(1))
            && def.branches.iter().any(|&b| {
                let mut scope = ROOT_SCOPE;
                for (k, &id) in path.iter().enumerate() {
                    match self.names().entry(b, scope, id) {
                        // Several: an error to tell there.
                        Some(e) if e == crate::compile::ir::names::AMBIGUOUS => return true,
                        Some(e) if self.shows_from_inside(b, e, id) => {
                            return self.shown_inside(b, e, &path[k..]);
                        }
                        Some(e) => scope = e,
                        None => {
                            return scope != ROOT_SCOPE && self.shown_inside(b, scope, &path[k..]);
                        }
                    }
                }
                true
            })
    }

    /// The error of reference `m`, whose names `names`, from place `i` on,
    /// reach a response of an answer in a branch of choice `cid`, and for
    /// which no element was made: a branch's own, or what isn't read yet.
    fn response_in_branches_refused(
        &self,
        ar: &mut Arenas,
        cid: ChoiceId,
        i: usize,
        names: &[StrId],
        m: NodeId,
    ) -> Error {
        let (refs, warnings) = (ar.refs.len(), ar.warnings.len());
        let own = self.names().id_of(self.dast, names[0]).and_then(|id| {
            self.choice(cid).branches.iter().find_map(|&b| {
                let NameHit::One(x) = self.names().at_path(b, &[id]) else {
                    return None;
                };
                ar.from_inside = self.shows_from_inside(b, x, id);
                let planned = self.plan_part_from(ar, b, x, m, i, i + names.len());
                ar.from_inside = false;
                planned.err()
            })
        });
        ar.warnings.truncate(warnings);
        ar.truncate_refs(refs);
        own.unwrap_or_else(|| {
            Error::Unsupported(format!(
                "'${}', responses of an <answer> in a choice that are several, or of types that differ from branch to branch",
                self.dast.macro_written(m)
            ))
        })
    }

    /// Whether `names`, read from choice `cid`, reach in some branch an
    /// answer and then its responses (`$cc.a.submittedResponse`,
    /// `$cc.a.submittedResponses.mi`, ANSWERS-1.2).
    pub(in crate::compile) fn response_in_branches(&self, cid: ChoiceId, names: &[StrId]) -> bool {
        let d = self.dast;
        let Some(k) = (1..names.len()).find(|&k| response_names(d.strings.get(names[k])).is_some())
        else {
            return false;
        };
        let path: Option<Vec<NameId>> = names[..k]
            .iter()
            .map(|&n| self.names().id_of(d, n))
            .collect();
        path.is_some_and(|path| {
            self.choice(cid).branches.iter().any(|&b| {
                matches!(self.names().at_path(b, &path), NameHit::One(x)
                    if self.outlined(b).elems[x.index()].component_type.def().machinery
                        == Some(Machinery::Answer))
            })
        })
    }

    /// The element made for the shortest interface path of choice `cid`
    /// that the names `parts` begin with, through a choice in its branches
    /// ([`Settled::inner_names`]): its name, and how many names it reads.
    /// None where an index is written after one of them.
    fn inner_name(
        &self,
        cid: ChoiceId,
        names: &[StrId],
        parts: &[crate::dast::PathPart],
    ) -> Option<(NameId, usize)> {
        if self.settled.inner_names.is_empty() {
            return None;
        }
        let d = self.dast;
        let mut path = Vec::new();
        for (&name, &part) in names.iter().zip(parts) {
            if d.part_indices(part).next().is_some() {
                return None;
            }
            path.push(self.names().id_of(d, name)?);
            if let Some(&id) = self.settled.inner_names.get(&(cid, path.as_slice().into())) {
                return Some((id, path.len()));
            }
        }
        None
    }

    /// What interface path `path` names in every branch of choice `cid`,
    /// and in every branch of a choice in one that shows it: each type,
    /// pushed on `types`, or the error of the first that lacks it.
    fn inner_types(
        &self,
        cid: ChoiceId,
        path: &[NameId],
        types: &mut Vec<ComponentType>,
    ) -> std::result::Result<(), Box<LacksName>> {
        let def = self.choice(cid);
        for (k, &b) in def.branches.iter().enumerate() {
            let mut scope = ROOT_SCOPE;
            let mut at = 0;
            let inner = loop {
                let Some(&id) = path.get(at) else {
                    break None;
                };
                match self.names().entry(b, scope, id) {
                    Some(e) if e == crate::compile::ir::names::AMBIGUOUS => {
                        return Err(Box::new(self.lacks_name(cid, k, path, true)));
                    }
                    Some(e) if self.shows_from_inside(b, e, id) => break Some(e),
                    Some(e) => (scope, at) = (e, at + 1),
                    None if scope != ROOT_SCOPE => break Some(scope),
                    None => return Err(Box::new(self.lacks_name(cid, k, path, false))),
                }
            };
            match inner.map(|e| &self.outlined(b).elems[e.index()].body) {
                None => types.push(self.stand_type_of(b, scope, 0)),
                Some(&Body::Choice(c)) => self.inner_types(c, &path[at..], types)?,
                Some(_) => return Err(Box::new(self.lacks_name(cid, k, path, false))),
            }
        }
        Ok(())
    }

    /// The label of choice `cid`, and that its branch `k` has no `path`, or
    /// several of it.
    fn lacks_name(&self, cid: ChoiceId, k: usize, path: &[NameId], several: bool) -> LacksName {
        let def = self.choice(cid);
        let choice = self.elem_label(def.at.0, def.at.1);
        let branch = if def.reactive && def.conditions.get(k).is_some_and(|c| c.is_none()) {
            format!("the `<else>` of `{choice}`")
        } else {
            let what = if def.reactive { "case" } else { "option" };
            format!("{what} {} of `{choice}`", k + 1)
        };
        let name = self.names().path_text(path);
        let else_branch = def.reactive && def.conditions.get(k).is_some_and(|c| c.is_none());
        let (reason, args) = if several {
            (
                format!("{branch} has several components named `{name}`"),
                Vec::new(),
            )
        } else {
            let what = if def.reactive { "case" } else { "option" };
            (
                format!(
                    "{branch} has no `{name}`, so what it names would change with what is shown. Give it one, or use a name every {what} has."
                ),
                crate::diagnostics::missing_name_args(&name, else_branch, def.reactive, k, &choice),
            )
        };
        (choice, reason, args)
    }

    /// Whether every branch of choice `cid`, and of a choice in one, has
    /// what `path` names, of types that join (CHOICES-1.5).
    pub(in crate::compile) fn inner_types_join(&self, cid: ChoiceId, path: &[NameId]) -> bool {
        let mut types = Vec::new();
        self.inner_types(cid, path, &mut types).is_ok()
            && crate::components::types::join(&types).is_some()
    }

    /// The error of the names `names` of reference `m`, read after choice
    /// `cid`, where they lead through a choice in a branch and no element
    /// was made for them: a branch lacks the name, its types differ, or it
    /// is not read yet.
    fn inner_name_refused(
        &self,
        cid: ChoiceId,
        names: &[StrId],
        parts: &[crate::dast::PathPart],
        m: NodeId,
    ) -> Option<Error> {
        let mut path = Vec::new();
        for (&name, &part) in names.iter().zip(parts) {
            path.push(self.names().id_of(self.dast, name)?);
            if self
                .choice(cid)
                .branches
                .iter()
                .any(|&b| self.through_inner_choice(b, &path))
            {
                break;
            }
            // An index there reads into what the name before it names.
            if path.len() == names.len() || self.dast.part_indices(part).next().is_some() {
                return None;
            }
        }
        let written = format!("${}", self.dast.macro_written(m));
        let name = self.names().path_text(&path);
        let mut types = Vec::new();
        if let Err(lacks) = self.inner_types(cid, &path, &mut types) {
            let (choice, reason, mut args) = *lacks;
            if !args.is_empty() {
                args.push(("reference", written.clone()));
            }
            return Some(Error::NameMissingInBranch {
                written: written.into(),
                choice,
                name,
                reason: reason.into(),
                mark: m,
                args: Box::new(args),
            });
        }
        if crate::components::types::join(&types).is_none()
            && let Some(error) = self.name_type_changes(cid, &path, &types, m)
        {
            return Some(error);
        }
        Some(Error::Unsupported(format!(
            "'{written}': a name inside a choice in another choice"
        )))
    }

    /// The error of reference `p`, to a name that is a `<latex>` in one
    /// branch and a text in another, read where a math is: a text there
    /// (#5615), which isn't read as the math the latex is.
    pub(in crate::compile) fn latex_beside_text(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<Error> {
        let plan = &ar.refs[p.index()];
        let Some(Step::Iface(cid, path)) = plan.steps.last() else {
            return None;
        };
        if path.is_empty() || plan.node == NodeId::NONE || plan.prop.is_some() {
            return None;
        }
        let types = self.chosen_types(ar, t, p);
        crate::components::types::latex_among_texts(&types)
            .then(|| self.name_type_changes(*cid, path, &types, plan.node))
            .flatten()
    }

    /// The error of reference `m`, to the name `path` of choice `cid`, of
    /// these types in its branches; None where they are one.
    fn name_type_changes(
        &self,
        cid: ChoiceId,
        path: &[NameId],
        types: &[ComponentType],
        m: NodeId,
    ) -> Option<Error> {
        let written = format!("${}", self.dast.macro_written(m));
        let name = self.names().path_text(path);
        let (def, type0) = (self.choice(cid), *types.first()?);
        if let Some(ty) = types.iter().find(|&&ty| ty != type0) {
            let choice = self.elem_label(def.at.0, def.at.1);
            let what = if def.reactive { "case" } else { "option" };
            let args = Box::new(crate::diagnostics::type_change_args(
                &written,
                &name,
                what,
                &choice,
                ("tags", "firstType", type0.tag(), "secondType", ty.tag()),
            ));
            return Some(Error::NameTypeChangesWithBranch {
                written: written.into(),
                reason: format!(
                    "`{name}` is a `<{}>` in one {what} of `{choice}` and a `<{}>` in another, so its type would change with what is shown. Use the same type, or different names.",
                    type0.tag(),
                    ty.tag(),
                ).into(),
                choice,
                name,
                mark: m,
                args,
            });
        }
        None
    }

    /// The element made in the first branch of the choice `e` of template
    /// `t` for the names `names` begin with, found at the choice, inside a
    /// choice in it ([`Self::inner_name`]), and how many names it reads;
    /// the steps to it from `e` are pushed on `steps`.
    fn bare_inner(
        &self,
        t: TemplateId,
        e: ElemId,
        names: &[StrId],
        parts: &[crate::dast::PathPart],
        steps: &mut Vec<Step>,
    ) -> Option<(TemplateId, ElemId, usize)> {
        let Body::Choice(cid) = self.outlined(t).elems[e.index()].body else {
            return None;
        };
        let first = self.names().id_of(self.dast, names[0])?;
        if !self.shows_from_inside(t, e, first) {
            return None;
        }
        let (id, n) = self.inner_name(cid, names, parts)?;
        let &b = self.choice(cid).branches.first()?;
        let x = self.names().entry(b, ROOT_SCOPE, id)?;
        if !self.choice(cid).reactive {
            steps.push(Step::Item(Collection::Picks, IndexPlan::constant(1)));
        }
        steps.push(Step::Iface(cid, Box::new([id])));
        Some((b, x, n))
    }

    /// The choice at `path` less its last name in branch `b`, when each of
    /// its branches holds one component of that last name (`[s, cc]`,
    /// #3894): an interface member standing for those components, as
    /// [`Self::through_held_choice`]'s is.
    fn through_named_choice(&self, b: TemplateId, path: &[NameId]) -> Option<ElemId> {
        let (&last, prefix) = path.split_last()?;
        if prefix.is_empty() {
            return None;
        }
        let NameHit::One(y) = self.names().at_path(b, prefix) else {
            return None;
        };
        self.in_each_branch_of(b, y, last).map(|_| y)
    }

    /// The element interface path `path` names in branch `b`, or, where
    /// that is a group of one component, that component (LISTS-2.4).
    pub(in crate::compile) fn iface_member(
        &self,
        b: TemplateId,
        path: &[NameId],
    ) -> Option<ElemId> {
        match self.iface_hit(b, path) {
            NameHit::One(x) => Some(self.stood_for(b, x)),
            _ => None,
        }
    }

    /// The every-branch error of reference `m` to interface name `id` of
    /// choice `cid`, read by index or copied, where it is a group holding
    /// several components in one branch and one collection, or a group of
    /// one, in another (`doenet-e0094`, LISTS-2.4). None for any others.
    pub(in crate::compile) fn iface_groups_differ(
        &self,
        cid: ChoiceId,
        id: &[NameId],
        m: NodeId,
    ) -> Option<Error> {
        if id.is_empty() {
            return None;
        }
        let def = self.choice(cid);
        let (mut one, mut several) = (None, None);
        for &b in &def.branches {
            let x = self.iface_member(b, id)?;
            let el = &self.outlined(b).elems[x.index()];
            if let Some(count) = self.several_in_group(b, x) {
                several = several.or(Some(count));
            } else if self.collection_item(b, x).is_some() {
                one = one.or(Some(el.component_type));
            }
        }
        let (one, several) = (one?, several?);
        let what = if def.reactive { "case" } else { "option" };
        let choice = self.elem_label(def.at.0, def.at.1);
        let name = self.names().path_text(id);
        let written = format!("${}", self.dast.macro_written(m));
        let args = Box::new(crate::diagnostics::type_change_args(
            &written,
            &name,
            what,
            &choice,
            ("tags", "firstType", "group", "secondType", one.tag()),
        ));
        Some(Error::NameTypeChangesWithBranch {
            written: written.into(),
            choice: choice.clone(),
            name: name.clone(),
            reason: format!(
                "`{name}` is a `<group>` of {several} components in one {what} of `{choice}` and stands for one `<{}>` in another, so its type would change with what is shown. Use the same type, or different names.",
                one.tag(),
            ).into(),
            mark: m,
            args,
        })
    }

    /// The error of reference `m`, whose walk took `steps` into the branches
    /// of a choice and can't go on at the names `rest`: the name nearest the
    /// start that a branch lacks and another has (`doenet-e0093`,
    /// CHOICES-1.5, DIAGNOSTICS-2.3, #4602). None where there is none.
    fn nearest_lacking(&self, steps: &[Step], rest: &[StrId], m: NodeId) -> Option<Error> {
        let Some(Step::Iface(cid, path)) = steps.last() else {
            return None;
        };
        if self.names().text(*path.first()?).starts_with('.') {
            return None;
        }
        let branches = &self.choice(*cid).branches;
        let mut path = path.to_vec();
        let written = path.len();
        path.extend(rest.iter().map_while(|&n| self.names().id_of(self.dast, n)));
        for n in 1..=path.len() {
            let has = |&b: &TemplateId| !matches!(self.iface_hit(b, &path[..n]), NameHit::None);
            if n > written && !branches.iter().any(has) {
                return None;
            }
            if let Some(k) = branches.iter().position(|b| !has(b)) {
                return Some(self.branch_lacks(*cid, k, &path[..n], m));
            }
        }
        None
    }

    /// Branch `k` of choice `cid` has nothing named `id`, which reference
    /// `m` reads (`doenet-e0093`).
    fn branch_lacks(&self, cid: ChoiceId, k: usize, id: &[NameId], m: NodeId) -> Error {
        let written = format!("${}", self.dast.macro_written(m));
        let (choice, reason, mut args) = self.lacks_name(cid, k, id, false);
        args.push(("reference", written.clone()));
        Error::NameMissingInBranch {
            written: written.into(),
            choice,
            name: self.names().path_text(id),
            reason: reason.into(),
            mark: m,
            args: Box::new(args),
        }
    }

    /// The every-branch error of reference `m` to interface name `id` of
    /// choice `cid` on a group's tag, as sealing gives it where a value
    /// reads the name: a branch lacks the name (`doenet-e0093`), or its
    /// components stand for types that join at none (`doenet-e0094`).
    pub(in crate::compile) fn iface_name_differs(
        &self,
        cid: ChoiceId,
        id: &[NameId],
        m: NodeId,
    ) -> Option<Error> {
        // A property each case gives in a type of its own (`$cc.value`,
        // #4514) is copied case by case.
        let [one] = id else {
            return None;
        };
        if self.names().text(*one).starts_with('.') {
            return None;
        }
        let def = self.choice(cid);
        let what = if def.reactive { "case" } else { "option" };
        let choice = self.elem_label(def.at.0, def.at.1);
        let name = self.names().path_text(id);
        let written = format!("${}", self.dast.macro_written(m));
        let mut types = Vec::with_capacity(def.branches.len());
        for (k, &b) in def.branches.iter().enumerate() {
            match self.iface_hit(b, id) {
                NameHit::One(x) => types.push(self.stand_type_of(b, x, 0)),
                NameHit::Ambiguous => return None,
                NameHit::None => return Some(self.branch_lacks(cid, k, id, m)),
            }
        }
        let first = *types.first()?;
        let other = *types.iter().find(|&&ty| ty != first)?;
        if self.iface_collection(cid, id).is_some()
            || (!types.iter().any(|ty| ty.plays(Role::Group))
                && crate::components::types::join(&types).is_some())
        {
            return None;
        }
        let args = Box::new(crate::diagnostics::type_change_args(
            &written,
            &name,
            what,
            &choice,
            ("tags", "firstType", first.tag(), "secondType", other.tag()),
        ));
        Some(Error::NameTypeChangesWithBranch {
            written: written.into(),
            reason: format!(
                "`{name}` is a `<{}>` in one {what} of `{choice}` and a `<{}>` in another, so its type would change with what is shown. Use the same type, or different names.",
                first.tag(),
                other.tag(),
            ).into(),
            choice,
            name,
            mark: m,
            args,
        })
    }

    /// The conditional and the group each of its cases names, when
    /// reference `p` reads interface name of it whole and that is a group
    /// in every case, of one component too: what a group made from it
    /// copies, case by case (LISTS-2.4, #4596).
    pub(in crate::compile) fn iface_group_cases(
        &self,
        ar: &Arenas,
        p: RefId,
    ) -> Option<(ChoiceId, Vec<ElemId>)> {
        let plan = &ar.refs[p.index()];
        let Some(Step::Iface(cid, path)) = plan.steps.last() else {
            return None;
        };
        let def = self.choice(*cid);
        if path.is_empty() || plan.prop.is_some() || !plan.entries.is_empty() || !def.reactive {
            return None;
        }
        let xs: Option<Vec<ElemId>> = def
            .branches
            .iter()
            .map(|&b| match self.iface_hit(b, path) {
                NameHit::One(x) => {
                    let el = &self.outlined(b).elems[x.index()];
                    (el.component_type.plays(Role::Group) && matches!(el.body, Body::Plain))
                        .then_some(x)
                }
                _ => None,
            })
            .collect();
        Some((*cid, xs?))
    }

    /// The type and the name of the one value the group interface name
    /// reference `p` reads holds in every case, the name none where the
    /// cases give it several.
    pub(in crate::compile) fn iface_value(
        &self,
        ar: &Arenas,
        p: RefId,
    ) -> Option<(ComponentType, StrId)> {
        let Some(Step::Iface(cid, path)) = ar.refs[p.index()].steps.last() else {
            return None;
        };
        // With no `<else>` it holds nothing while no case is shown: a
        // conditional's cases.
        if !self.choice(*cid).conditions.iter().any(Option::is_none) {
            return None;
        }
        let ty = self.iface_stand_type(*cid, path)?;
        if !ty.copyable() || ty.symbolic() || ty.plays(Role::Group) {
            return None;
        }
        let mut name = None;
        for &b in &self.choice(*cid).branches {
            let x = self.iface_member(b, path)?;
            let this = self.outlined(b).elems[x.index()].name;
            if *name.get_or_insert(this) != this {
                name = Some(StrId::NONE);
                break;
            }
        }
        Some((ty, name?))
    }

    /// Whether element `e` of template `t` is a group made from a reference
    /// an earlier compile found an error: it holds nothing, and what
    /// reads into it is blank with no error of its own.
    fn group_of_an_error(&self, ar: &Arenas, t: TemplateId, e: ElemId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        let d = self.dast;
        !ar.naming_nothing.is_empty()
            && el.component_type.plays(Role::Group)
            && el.node != NodeId::NONE
            && d.attrs(el.node).any(|a| {
                let children = d.attr_children(a);
                children.iter().any(|x| ar.naming_nothing.contains(x))
            })
    }

    /// How many components element `x` of template `t` holds, when it is a
    /// plain group of several.
    fn several_in_group(&self, t: TemplateId, x: ElemId) -> Option<usize> {
        let el = &self.outlined(t).elems[x.index()];
        if !(el.component_type.plays(Role::Group) && matches!(el.body, Body::Plain)) {
            return None;
        }
        let n = self.components(t, &el.children).len();
        (n > 1).then_some(n)
    }

    /// Whether element `at` is an extend of a value made case by case
    /// (`Settled::case_extends`).
    pub(in crate::compile) fn case_extend(&self, at: (TemplateId, ElemId)) -> bool {
        self.settled.case_extends.contains(&at)
    }

    /// Reference `p` of template `t`, or, where it names whole an extend of a
    /// value made case by case (`Settled::case_extends`, #5776), one to the
    /// component of the case shown, through the choice's interface.
    pub(in crate::compile) fn through_case_extend(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> RefId {
        let plan = &ar.refs[p.index()];
        if self.settled.case_extends.is_empty() || plan.prop.is_some() || !plan.entries.is_empty() {
            return p;
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return p;
        };
        let Ok((_, Some(at))) = self.ref_target(ar, t, p) else {
            return p;
        };
        if at.1 != x || !self.settled.case_extends.contains(&at) {
            return p;
        }
        let Body::Choice(cid) = self.outlined(at.0).elems[x.index()].body else {
            return p;
        };
        let mut plan = plan.clone();
        if !self.choice(cid).reactive {
            let one = IndexPlan::constant(1);
            plan.steps.push(Step::Item(Collection::Picks, one));
        }
        plan.steps.push(Step::Iface(cid, Box::new([])));
        ar.push_ref(plan)
    }

    /// The conditional and the element each of its cases names, when
    /// reference `p` reads interface name of a reactive choice whole, with
    /// no prop or index, and every case names an element at its root
    /// level (`$cc.p`, #3840): what a copy of it copies, case by case.
    pub(in crate::compile) fn iface_cases(
        &self,
        ar: &Arenas,
        p: RefId,
    ) -> Option<(ChoiceId, Vec<ElemId>)> {
        self.iface_cases_of(ar, p, false)
    }

    /// [`Self::iface_cases`], and with `values` one each case declares as a
    /// value or a drawn component (a line, #5776) too.
    pub(in crate::compile) fn iface_cases_of(
        &self,
        ar: &Arenas,
        p: RefId,
        values: bool,
    ) -> Option<(ChoiceId, Vec<ElemId>)> {
        let plan = &ar.refs[p.index()];
        let Some(Step::Iface(cid, path)) = plan.steps.last() else {
            return None;
        };
        // An index into collections: read in each case (ADR 0143).
        let indexed = plan.entries.len() == 1 && self.iface_indexable(*cid, path);
        if plan.prop.is_some() || !(plan.entries.is_empty() || indexed) {
            return None;
        }
        // The conditional itself (`$cc[2]`) only by an index (#4584).
        if (path.is_empty() && !indexed && !values) || !self.choice(*cid).reactive {
            return None;
        }
        // The one component each case holds, of an extend made case by case.
        if path.is_empty() && !indexed {
            let xs = (self.choice(*cid).branches.iter()).map(|&b| self.one_elem(b));
            return Some((*cid, xs.collect::<Option<_>>()?));
        }
        // Every case's stands as one type that is no value (a paragraph,
        // a group of two): one that is a value is read through the
        // interface's stand-in, and cases that differ are refused there.
        // Collections of one item type, whatever their tags, are copied
        // case by case too (ADR 0143, decision 3).
        // A property each case's component gives in a type of its own
        // (`$cc.value` of a math and a text, #4514).
        let differs = matches!(path[..], [id] if self.names().text(id).starts_with('.'))
            && self.iface_join(*cid, path).is_none();
        match self.iface_stand_type(*cid, path) {
            _ if differs => {}
            Some(ty) if ty.copyable() && !values => return None,
            Some(_) => {}
            None if self.iface_collection(*cid, path).is_none() => return None,
            None => {}
        }
        let collections = indexed || self.iface_all_collections(*cid, path);
        let xs: Option<Vec<ElemId>> = self
            .choice(*cid)
            .branches
            .iter()
            .map(|&b| match self.iface_hit(b, path) {
                // A group of one collection is that collection.
                NameHit::One(_) if collections => self.iface_member(b, path),
                NameHit::One(x) => Some(x),
                _ => None,
            })
            .collect();
        Some((*cid, xs?))
    }

    /// The choice branch `b` holds as its one element, named or not, when
    /// the one element of each of its branches is named `path` (#3840): the outer
    /// interface name is the one component it shows (CHOICES-1.5), as the
    /// inner choice is a member that stands for its cases' components.
    fn through_held_choice(&self, b: TemplateId, path: &[NameId]) -> Option<ElemId> {
        let [_] = path else {
            return None;
        };
        let y = self.one_elem(b)?;
        let el = &self.outlined(b).elems[y.index()];
        let Body::Choice(icid) = el.body else {
            return None;
        };
        let def = self.choice(icid);
        let every = !def.branches.is_empty()
            && def.branches.iter().all(|&ib| {
                self.one_elem(ib).is_some_and(
                    |z| matches!(self.names().at_path(ib, path), NameHit::One(w) if w == z),
                )
            });
        every.then_some(y)
    }

    /// The one element template `t` holds at its top, when it holds
    /// exactly one component and that is an element.
    /// The type interface name `id` of choice `cid` stands for in every
    /// branch, as sealing makes the interface and the build its stand-in
    /// (`stands_for`, `stand_type` there): a group of one is its one, a
    /// choice that shows one component of one type is that type. None
    /// when the branches differ (CORE-REQUESTS row 165).
    fn iface_stand_type(&self, cid: ChoiceId, id: &[NameId]) -> Option<ComponentType> {
        let types: Vec<ComponentType> = self
            .choice(cid)
            .branches
            .iter()
            .map(|&b| match self.iface_hit(b, id) {
                NameHit::One(x) => Some(self.stand_type_of(b, x, 0)),
                _ => None,
            })
            .collect::<Option<_>>()?;
        types.iter().all(|&ty| ty == types[0]).then(|| types[0])
    }

    /// The type element `x` of template `t` stands for in a branch
    /// interface ([`Self::iface_stand_type`]).
    fn stand_type_of(&self, t: TemplateId, mut x: ElemId, depth: u32) -> ComponentType {
        loop {
            let el = &self.outlined(t).elems[x.index()];
            if !(el.component_type.plays(Role::Group) && matches!(el.body, Body::Plain)) {
                break;
            }
            let mut one = None;
            for c in &el.children {
                match *c {
                    Child::Text(s) if self.dast.strings.get(s).trim().is_empty() => {}
                    ref c if self.uncounted(t, c) => {}
                    Child::Elem(y) if self.outlined(t).elems[y.index()].node == NodeId::NONE => {}
                    Child::Elem(y) if one.is_none() => one = Some(y),
                    _ => return el.component_type,
                }
            }
            match one {
                Some(y) => x = y,
                None => return el.component_type,
            }
        }
        let el = &self.outlined(t).elems[x.index()];
        if let Body::Choice(cid) = el.body
            && depth < 8
        {
            let def = self.choice(cid);
            if def.reactive || def.num_to_select == Some(1) {
                let mut ty = None;
                let mut same = true;
                for &b in &def.branches {
                    let Some(y) = self.one_elem(b) else {
                        same = false;
                        break;
                    };
                    let this = self.stand_type_of(b, y, depth + 1);
                    if *ty.get_or_insert(this) != this {
                        same = false;
                        break;
                    }
                }
                if same && let Some(ty) = ty {
                    return ty;
                }
            }
        }
        el.component_type
    }

    /// Whether child `c` in template `t` is a container never drawn (a
    /// setup).
    pub(in crate::compile) fn never_shown(&self, t: TemplateId, c: &Child) -> bool {
        matches!(c, Child::Elem(x)
            if self.outlined(t).elems[x.index()].component_type.is_aside())
    }

    /// Whether child `c` in template `t` isn't counted among the components
    /// of the wrapper that holds it (LISTS-2.4): a setup, what holds
    /// nothing, and what is in error beside another component.
    pub(in crate::compile) fn uncounted(&self, t: TemplateId, c: &Child) -> bool {
        let node = match c {
            Child::Text(_) => return false,
            Child::Elem(x) if self.settled.uncounted_refs.contains(&(t, *x)) => return true,
            Child::Elem(x) => self.outlined(t).elems[x.index()].node,
            Child::Macro(id) => self.outlined(t).ref_children[id.index()].node,
        };
        self.never_shown(t, c) || self.settled.uncounted.nodes.contains(&node)
    }

    /// Whether branch `b` of a choice holds what is in error and nothing
    /// else, which decides nothing about the choice (LISTS-2.4, #5009).
    pub(in crate::compile) fn holds_only_an_error(&self, b: TemplateId) -> bool {
        let tpl = self.outlined(b);
        match self.components(b, &tpl.children)[..] {
            [&Child::Elem(x)] => {
                let el = &tpl.elems[x.index()];
                el.component_type.plays(Role::Refused)
                    || self.settled.uncounted.alone_in_error.contains(&el.node)
            }
            [&Child::Macro(id)] => {
                let node = tpl.ref_children[id.index()].node;
                self.settled.uncounted.alone_in_error.contains(&node)
            }
            _ => false,
        }
    }

    /// The one component plain group `e` of template `t` holds, a setup
    /// (a container never drawn) aside: what an index after the group
    /// reads into (LISTS-2.4). None for anything else, or a group of
    /// another number of components, or one holding a reference.
    pub(in crate::compile) fn group_one_elem(&self, t: TemplateId, e: ElemId) -> Option<ElemId> {
        let el = self.outlined(t).elems.get(e.index())?;
        if !el.component_type.plays(Role::Group) || !matches!(el.body, Body::Plain) {
            return None;
        }
        let mut comps = el.children.iter().filter(|c| match c {
            Child::Text(id) => !self.dast.strings.get(*id).trim().is_empty(),
            c => !self.uncounted(t, c),
        });
        match (comps.next(), comps.next()) {
            (Some(&Child::Elem(x)), None) => Some(x),
            _ => None,
        }
    }

    /// The item type element `x` of template `t` is a collection of, in a
    /// branch interface (ADR 0143, decision 2): a typed list's item type, a
    /// repeat's iteration's one component's, a select of several's
    /// options' one component's, joined; through a group of one. None for
    /// what is no collection.
    pub(in crate::compile) fn collection_item(
        &self,
        t: TemplateId,
        x: ElemId,
    ) -> Option<ComponentType> {
        self.collection_item_within(t, x, 16)
    }

    /// [`Self::collection_item`], through at most `depth` others: one that
    /// names itself is a collection of nothing.
    fn collection_item_within(
        &self,
        t: TemplateId,
        x: ElemId,
        depth: u32,
    ) -> Option<ComponentType> {
        let depth = depth.checked_sub(1)?;
        // A group holding one `$ref` to an element (`<group>$ml</group>`),
        // or the copy made for it: the collection it names.
        let named = |(rt, r)| {
            self.collection_item_within(rt, r, depth)
                .or_else(|| self.shown_item(rt, r, depth))
        };
        if let Some(at) = self.lone_ref_elem(t, x) {
            return named(at);
        }
        let x = self.stood_for(t, x);
        if let Some(at) = self.lone_ref_elem(t, x) {
            return named(at);
        }
        let el = &self.outlined(t).elems[x.index()];
        if let Some(i) = el.component_type.list_item_type() {
            return Some(i);
        }
        // A list of components: the type its items join at (LISTS-2.5).
        if el.component_type.plays(Role::ItemList) {
            let types: Vec<ComponentType> = self
                .list_items(t, x)
                .iter()
                .map(|c| match *c {
                    Child::Elem(k) => self
                        .collection_item_within(t, k, depth)
                        .or_else(|| Some(self.outlined(t).elems[k.index()].component_type)),
                    _ => None,
                })
                .collect::<Option<_>>()?;
            return crate::components::types::join(&types);
        }
        // A sequence, or a selection from one of several picks: the type
        // its `type` lists (ADR 0074).
        if el.component_type.entries_by_type() {
            if self.selects_one(t, x) {
                return None;
            }
            return self
                .own_entry_kind(el.component_type, el.node)
                .and_then(crate::components::entry_item_type);
        }
        let one_type = |b: TemplateId| self.one_elem(b).map(|y| self.stand_type_of(b, y, 0));
        match el.body {
            Body::Repeat { template } => one_type(template),
            Body::Choice(c) => {
                let def = self.choice(c);
                if def.reactive || def.num_to_select == Some(1) {
                    return None;
                }
                let types: Vec<ComponentType> = def
                    .branches
                    .iter()
                    .map(|&b| one_type(b))
                    .collect::<Option<_>>()?;
                crate::components::types::join(&types)
            }
            _ => None,
        }
    }

    /// The type of the value of each iteration of repeat template `t`, where
    /// each shows only that value (`<repeat valueName="v">$v</repeat>`,
    /// #3840): one component of it per iteration.
    fn iteration_value_shown(&self, t: TemplateId) -> Option<ComponentType> {
        let tpl = self.outlined(t);
        let mut kids = tpl.children.iter().filter(|c| match c {
            Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
            _ => true,
        });
        let (Some(&Child::Macro(rc)), None) = (kids.next(), kids.next()) else {
            return None;
        };
        let m = tpl.ref_children[rc.index()].node;
        let d = self.dast;
        let &[name] = d.macro_path(m) else {
            return None;
        };
        if d.macro_has_index(m) {
            return None;
        }
        let (0, v) = self.lookup_in_doc(t, ROOT_SCOPE, name, 0, m).ok()?? else {
            return None;
        };
        let el = &tpl.elems[v.index()];
        el.is_iteration_value().then_some(el.component_type)
    }

    /// The item type of the collections choice `x` of template `t` shows one
    /// of: a conditional, or a select of one pick, each of whose branches
    /// holds one, joined. A group of a reference to it holds that one.
    fn shown_item(&self, t: TemplateId, x: ElemId, depth: u32) -> Option<ComponentType> {
        let types: Vec<ComponentType> = (self.one_shown_each(t, x)?.into_iter())
            .map(|(b, y)| self.collection_item_within(b, y, depth))
            .collect::<Option<_>>()?;
        crate::components::types::join(&types)
    }

    /// The one component each branch of `x` of template `t` holds, a
    /// conditional or a select of one pick.
    pub(in crate::compile) fn one_shown_each(
        &self,
        t: TemplateId,
        x: ElemId,
    ) -> Option<Vec<(TemplateId, ElemId)>> {
        let Body::Choice(cid) = self.outlined(t).elems[x.index()].body else {
            return None;
        };
        let def = self.choice(cid);
        if !def.reactive && def.num_to_select != Some(1) {
            return None;
        }
        (def.branches.iter())
            .map(|&b| Some((b, self.one_elem(b)?)))
            .collect()
    }

    /// What element `x` of template `t` stands for through groups of one
    /// reference (`<group>$g</group>`, `g` one of `$ml`): its template and
    /// element, with the name the last of them names it by.
    pub(in crate::compile) fn named_through_groups(
        &self,
        t: TemplateId,
        x: ElemId,
    ) -> (TemplateId, ElemId, Option<StrId>) {
        let mut at = (t, x, None);
        for _ in 0..8 {
            let Some((rt, r)) = self.lone_ref_elem(at.0, at.1) else {
                break;
            };
            at = (rt, r, Some(self.outlined(rt).elems[r.index()].name));
        }
        at
    }

    /// What a plain `<group>` `x` of template `t` holding one `$ref` by a
    /// bare name and nothing else (`<group>$ml</group>`) names: its
    /// template and element.
    fn lone_ref_elem(&self, t: TemplateId, x: ElemId) -> Option<(TemplateId, ElemId)> {
        let el = &self.outlined(t).elems[x.index()];
        if !(el.component_type.plays(Role::Group) && matches!(el.body, Body::Plain)) {
            return None;
        }
        self.lone_ref_child(t, x)
    }

    /// What element `x` of template `t` holding one `$ref` by a bare name
    /// and nothing else names, whatever its type (`<list>$i</list>`): its
    /// template and element.
    pub(in crate::compile) fn lone_ref_child(
        &self,
        t: TemplateId,
        x: ElemId,
    ) -> Option<(TemplateId, ElemId)> {
        let tpl = self.outlined(t);
        let el = &tpl.elems[x.index()];
        // Its one `$ref`, written as its only child: the child itself, or
        // the copy made for it, its clones perhaps not yet made, or none
        // while it is planned.
        let mut owned = tpl.ref_children.iter().filter(|r| r.owner == Some(x));
        let (Some(rc), None) = (owned.next(), owned.next()) else {
            return None;
        };
        let mut kids = el.children.iter().filter(|c| match c {
            Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
            _ => true,
        });
        match (kids.next(), kids.next()) {
            (None, _) | (Some(Child::Macro(_)), None) => {}
            (Some(&Child::Elem(y)), None) => {
                // One written here, not made for the `$ref`.
                let node = tpl.elems[y.index()].node;
                let written = el.node != NodeId::NONE
                    && self.dast.children(el.node).contains(&node)
                    && self.dast.kind(node) == NodeKind::Element;
                if written {
                    return None;
                }
            }
            _ => return None,
        }
        let m = rc.node;
        let d = self.dast;
        let &[name] = d.macro_path(m) else {
            return None;
        };
        if d.macro_has_index(m) {
            return None;
        }
        let (hops, r) = self.lookup(t, x, name).ok()??;
        (r != x).then(|| (self.template_up(t, hops), r))
    }

    /// A group of one component, through any number of them: that
    /// component; else `x` itself.
    pub(in crate::compile) fn stood_for(&self, t: TemplateId, mut x: ElemId) -> ElemId {
        for _ in 0..8 {
            let el = &self.outlined(t).elems[x.index()];
            if !(el.component_type.plays(Role::Group) && matches!(el.body, Body::Plain)) {
                break;
            }
            let mut one = None;
            for c in &el.children {
                match *c {
                    Child::Text(s) if self.dast.strings.get(s).trim().is_empty() => {}
                    Child::Elem(y) if one.is_none() => one = Some(y),
                    _ => return x,
                }
            }
            match one {
                Some(y) => x = y,
                None => break,
            }
        }
        x
    }

    /// The item type every branch's element named `id` of choice `cid` is a
    /// collection of, joined (a number beside a math a math), when every
    /// branch's is a collection (ADR 0143, decision 2).
    pub(in crate::compile) fn iface_collection(
        &self,
        cid: ChoiceId,
        id: &[NameId],
    ) -> Option<ComponentType> {
        let types: Vec<ComponentType> = self
            .choice(cid)
            .branches
            .iter()
            .map(|&b| match self.iface_hit(b, id) {
                NameHit::One(x) => self.collection_item(b, x).or_else(|| {
                    // A conditional the case holds, that shows the name
                    // from inside it: its own (#5142).
                    let Body::Choice(c) = self.outlined(b).elems[x.index()].body else {
                        return None;
                    };
                    (self.choice(c).reactive && !id.is_empty())
                        .then(|| self.iface_collection(c, &id[id.len() - 1..]))
                        .flatten()
                }),
                _ => None,
            })
            .collect::<Option<_>>()
            .or_else(|| self.iface_repeats_of_values(cid, id))?;
        crate::components::types::join(&types)
    }

    /// Where interface name `id` of choice `cid` is in every branch a
    /// repeat each of whose iterations shows only its value
    /// (`<repeat valueName="v">$v</repeat>`, #3840): their item types, one
    /// type its `for` gives when planned. Beside any other collection they
    /// may differ, so only where every branch's is one.
    fn iface_repeats_of_values(&self, cid: ChoiceId, id: &[NameId]) -> Option<Vec<ComponentType>> {
        self.choice(cid)
            .branches
            .iter()
            .map(|&b| match self.iface_hit(b, id) {
                NameHit::One(x) => match self.outlined(b).elems[x.index()].body {
                    Body::Repeat { template } => self.iteration_value_shown(template),
                    _ => None,
                },
                _ => None,
            })
            .collect()
    }

    /// Whether branch `b` of a choice holds other than one component,
    /// through groups of one; with the reference a group holding several
    /// was written from (`<group extend="$g2"/>`), if any.
    fn branch_holds_several(&self, ar: &Arenas, b: TemplateId) -> Option<Option<String>> {
        let kids = |children: &[Child]| -> Vec<Child> {
            children
                .iter()
                .filter(|c| match c {
                    Child::Text(id) => !self.dast.strings.get(*id).trim().is_empty(),
                    _ => true,
                })
                .cloned()
                .collect()
        };
        let mut children = kids(&self.outlined(b).children);
        let mut source = None;
        loop {
            let [Child::Elem(x)] = children[..] else {
                return (children.len() != 1).then_some(source);
            };
            let el = &self.outlined(b).elems[x.index()];
            if !el.component_type.plays(Role::Group) || !matches!(el.body, Body::Plain) {
                return None;
            }
            // One made for a reference (`<option>$g2</option>`): that
            // reference.
            if el.node == NodeId::NONE
                && let Some(p) = el.extend
                && let n = ar.refs[p.index()].node
                && n != NodeId::NONE
                && self.dast.kind(n) == crate::dast::NodeKind::Macro
            {
                source = Some(format!("${}", self.dast.macro_written(n)));
            }
            if el.node != NodeId::NONE
                && let Some(a) = ["extend", "copy"]
                    .iter()
                    .find_map(|k| self.dast.attr_peek(el.node, k))
            {
                source = self
                    .dast
                    .attr_children(a)
                    .iter()
                    .find(|&&k| self.dast.kind(k) == crate::dast::NodeKind::Macro)
                    .map(|&k| format!("${}", self.dast.macro_written(k)));
            }
            children = kids(&el.children);
        }
    }

    /// The error of a property (or of index `index`, 0-based among those of
    /// its part) after choice `cid`, or after a pick of it (`picked`), at
    /// name `i` of reference `m`, where some branch holds several
    /// components (`doenet-e0095`, LISTS-2.4, #4514): it says which, and
    /// what to write. None where no branch does.
    fn after_branches_of_several(
        &self,
        ar: &Arenas,
        cid: ChoiceId,
        i: usize,
        index: Option<usize>,
        picked: bool,
        m: NodeId,
    ) -> Option<Error> {
        let def = self.choice(cid);
        let several: Vec<usize> = (0..def.branches.len())
            .filter(|&k| {
                let b = def.branches[k];
                // One holding nothing shows nothing (VALUES-1.2).
                self.outlined(b)
                    .children
                    .iter()
                    .any(|c| !self.is_blank_text(c))
                    && self.branch_holds_several(ar, b).is_some()
            })
            .collect();
        if several.is_empty() {
            return None;
        }
        let d = self.dast;
        let (branch, shown) = match (def.reactive, picked) {
            (true, _) => ("case", "case shown"),
            (false, true) => ("option", "pick"),
            (false, false) => ("option", "option picked"),
        };
        let named = name_put_in(d, m, i, index, "P");
        let label = self.elem_label(def.at.0, def.at.1);
        // No choice the author wrote: an item a repeat goes over, which
        // holds them all.
        if self.outlined(def.at.0).elems[def.at.1.index()].node == NodeId::NONE
            && def.branches.len() == 1
        {
            return Some(Error::IndexIntoBranches {
                code: "doenet-w0191",
                written: format!("${}", d.macro_written(m)),
                reason: format!(
                    "`{label}` is an item that holds several components, and {} is read of one alone. Give the component meant a name that no other in the item has, such as `P`, and write `${named}`.",
                    if index.is_some() {
                        "an index"
                    } else {
                        "a property"
                    },
                ),
                mark: m,
                args: Box::default(),
            });
        }
        let mut args = self.branch_args(def, &label, &several);
        args.extend([
            ("reference", format!("${}", d.macro_written(m))),
            (
                "what",
                if index.is_some() { "index" } else { "property" }.to_string(),
            ),
            ("hasSuggestion", "true".to_string()),
            ("suggestion", format!("${named}")),
        ]);
        Some(Error::IndexIntoBranches {
            // reference-branches-hold-several
            code: "doenet-w0191",
            written: format!("${}", d.macro_written(m)),
            reason: format!(
                "{} after a `<{}>` reads what the {shown} holds, which must be one component in every {branch}, and {} several. To use a component inside, give it a name in each, such as `P`, and write `${named}`.",
                if index.is_some() {
                    "an index"
                } else {
                    "a property"
                },
                self.outlined(def.at.0).elems[def.at.1.index()]
                    .component_type
                    .tag(),
                who_holds(def, &several),
            ),
            mark: m,
            args: Box::new(args),
        })
    }

    /// The values that say which branches of choice `def`, labelled `label`,
    /// a message is about: those numbered `which`, the `<else>` apart.
    fn branch_args(
        &self,
        def: &ChoiceDef,
        label: &str,
        which: &[usize],
    ) -> Vec<(&'static str, String)> {
        let unnamed = label.starts_with('<');
        let (otherwise, numbered): (Vec<usize>, Vec<usize>) =
            which.iter().partition(|&&k| is_else(def, k));
        let flag = |yes: bool| if yes { "true" } else { "other" }.to_string();
        vec![
            (
                "branch",
                if def.reactive { "case" } else { "option" }.to_string(),
            ),
            ("hasName", flag(!unnamed)),
            (
                "container",
                match unnamed {
                    true => self.outlined(def.at.0).elems[def.at.1.index()]
                        .component_type
                        .tag()
                        .to_string(),
                    false => label.to_string(),
                },
            ),
            ("withElse", flag(!otherwise.is_empty())),
            (
                "ordinals",
                numbered
                    .iter()
                    .map(|k| (k + 1).to_string())
                    .collect::<Vec<_>>()
                    .join(","),
            ),
        ]
    }

    /// Whether child `c` is text of nothing but spaces.
    fn is_blank_text(&self, c: &Child) -> bool {
        matches!(c, Child::Text(s) if self.dast.strings.get(*s).trim().is_empty())
    }

    /// The error of property `name`, at place `i` of reference `m`, after a
    /// wrapper that holds `children`, several components, in template `t`
    /// (LISTS-2.4, #4514): a `<group>`, or an iteration of a `<repeat>`. It
    /// says what to write to read it of one of them. None where they are
    /// not several.
    fn after_several(
        &self,
        t: TemplateId,
        children: &[Child],
        ty: ComponentType,
        i: usize,
        name: &str,
        m: NodeId,
    ) -> Option<Error> {
        let d = self.dast;
        let (group, tag) = (ty.plays(Role::Group), ty.tag());
        let held: Vec<&Child> = children
            .iter()
            .filter(|c| !self.is_blank_text(c) && !self.uncounted(t, c))
            .collect();
        if held.len() < 2 {
            return None;
        }
        let has = |ty: ComponentType| {
            names_prop(ty, name) || named_entry(name).is_some() && ty.handle_sel().is_some()
        };
        // The first that has a name and the property; else the first
        // reference to one that has it, written as a tag with a name; else
        // a name to give.
        let mut own = None;
        let mut by_ref = None;
        for c in &held {
            let (ty, node) = match **c {
                Child::Elem(x) => {
                    let el = &self.outlined(t).elems[x.index()];
                    if own.is_none() && el.name != StrId::NONE && has(el.component_type) {
                        own = Some(d.strings.get(el.name).trim().to_string());
                    }
                    (Some(el.component_type), el.node)
                }
                Child::Macro(id) => {
                    let node = self.outlined(t).ref_children[id.index()].node;
                    let ty = match self.lookup(t, ROOT_SCOPE, d.macro_path(node)[0]) {
                        Ok(Some((hops, e))) if d.macro_path(node).len() == 1 => Some(
                            self.outlined(self.template_up(t, hops)).elems[e.index()]
                                .component_type,
                        ),
                        _ => None,
                    };
                    (ty, node)
                }
                Child::Text(_) => (None, NodeId::NONE),
            };
            if by_ref.is_none()
                && node != NodeId::NONE
                && d.kind(node) == NodeKind::Macro
                && let Some(ty) = ty.filter(|&ty| has(ty))
            {
                by_ref = Some(format!(
                    "<{} extend=\"${}\" name=\"P\"/>",
                    ty.tag(),
                    d.macro_written(node)
                ));
            }
        }
        let put = |p: &str| format!("${}", name_put_in(d, m, i, None, p));
        let suggestion = put(own.as_deref().unwrap_or("P"));
        let (child, made) = match (own, by_ref) {
            (Some(_), _) => ("named", None),
            (None, Some(tag)) => ("reference", Some(tag)),
            (None, None) => ("unnamed", None),
        };
        let advice = match (child, &made) {
            ("named", _) => format!("To read the property of a child, write `{suggestion}`."),
            (_, Some(tag)) => format!(
                "To read the property of a child, write it as a tag with a name, such as `{tag}`, and write `{suggestion}`."
            ),
            (_, None) => format!(
                "To read the property of a child, give it a name, such as `name=\"P\"`, and write `{suggestion}`."
            ),
        };
        let n = held.len();
        Some(Error::PropertyAfterSeveral {
            written: format!("${}", d.macro_written(m)),
            reason: if group {
                format!(
                    "the `<{tag}>` holds {n} components, and a property passes into a group only when it holds one. {advice}"
                )
            } else {
                format!(
                    "what is written inside the `<{tag}>` holds {n} components, so each item holds {n}, and a property applies to an item only when it is one component. {advice}"
                )
            },
            args: vec![
                ("reference", format!("${}", d.macro_written(m))),
                ("suggestion", suggestion),
                ("child", child.to_string()),
                ("tag", made.unwrap_or_default()),
                (
                    "container",
                    if group { "group" } else { "iteration" }.to_string(),
                ),
                ("component", tag.to_string()),
                ("count", n.to_string()),
            ],
        })
    }

    /// The error of an index after conditional `e` of template `t`
    /// (choice `cid`), written `display` at `mark`, whose cases don't each
    /// hold one component of one type (`doenet-e0095`).
    fn index_into_branches(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        cid: ChoiceId,
        display: impl std::fmt::Display,
        mark: NodeId,
    ) -> Error {
        let def = self.choice(cid);
        let label = self.elem_label(t, e);
        let container = if label.starts_with('<') {
            format!("the {label}")
        } else {
            format!("`{label}`")
        };
        let (branch, shown) = if def.reactive {
            ("case", "case shown")
        } else {
            ("option", "pick")
        };
        let held: Vec<Option<Option<String>>> = def
            .branches
            .iter()
            .map(|&b| self.branch_holds_several(ar, b))
            .collect();
        let several: Vec<usize> = (0..def.branches.len())
            .filter(|&k| held[k].is_some())
            .collect();
        let source = held.iter().flatten().flatten().next().cloned();
        let mut args = self.branch_args(def, &label, &several);
        args.push(("reference", format!("${}", self.dast.macro_written(mark))));
        let detail = if several.is_empty() {
            // One holding no component holds text.
            let mut tags = def.branches.iter().map(|&b| {
                self.one_elem(b).map_or("text", |x| {
                    self.outlined(b).elems[x.index()].component_type.tag()
                })
            });
            let first = tags.next().unwrap_or("text");
            // Text in each: an index into a text (NAMES-1.3).
            let Some(second) = tags.find(|&tag| tag != first) else {
                return Error::AtNode {
                    mark,
                    error: Box::new(Error::NotIndexable(display.to_string())),
                };
            };
            args.extend([
                ("reason", "types".to_string()),
                ("firstType", first.to_string()),
                ("secondType", second.to_string()),
            ]);
            format!("one holds a `<{first}>` and another a `<{second}>`. Hold one type in each.")
        } else {
            let who = who_holds(def, &several);
            args.extend([
                ("reason", "several".to_string()),
                (
                    "byReference",
                    if source.is_some() { "true" } else { "other" }.to_string(),
                ),
            ]);
            args.extend(source.clone().map(|s| ("source", s)));
            match &source {
                Some(source) => format!(
                    "{who} several. To use a component inside, write the group as `<group name=\"h\" extend=\"{source}\"/>` in each, and refer to the component by both names: a name inside `{source}` is the copy's own."
                ),
                None => format!(
                    "{who} several. To use a component inside, give it a name in each and refer to it by that name."
                ),
            }
        };
        Error::IndexIntoBranches {
            code: INTO_BRANCHES,
            written: format!("${}", self.dast.macro_written(mark)),
            reason: format!(
                "an index after {container} reaches into what the {shown} holds, which must be one component of one type in every {branch}, and {detail}"
            ),
            mark,
            args: Box::new(args),
        }
    }

    /// The error of an index after interface name `id` of choice `cid`,
    /// written `display` at `mark`, where it names a conditional or a
    /// select of one pick in every branch (`$s.cc[1]`): in one of them the
    /// index names no one component of one type, or their types differ
    /// (`doenet-e0095`, CHOICES-1.8). None where they are one type.
    fn index_into_named_choices(
        &self,
        ar: &Arenas,
        cid: ChoiceId,
        id: &[NameId],
        display: impl std::fmt::Display + Copy,
        mark: NodeId,
    ) -> Option<Error> {
        let def = self.choice(cid);
        let mut first: Option<ComponentType> = None;
        let mut differs = None;
        for &b in &def.branches {
            let NameHit::One(x) = self.iface_hit(b, id) else {
                return None;
            };
            let Body::Choice(ic) = self.outlined(b).elems[x.index()].body else {
                return None;
            };
            let inner = self.choice(ic);
            if !(inner.reactive || inner.num_to_select == Some(1)) || inner.branches.is_empty() {
                return None;
            }
            let one_each = inner.branches.iter().all(|&ib| self.one_elem(ib).is_some());
            let Some(ty) = self.branches_one_type(&inner.branches).filter(|_| one_each) else {
                return Some(self.index_into_branches(ar, b, x, ic, display, mark));
            };
            match first {
                Some(ty0) if crate::components::types::join(&[ty0, ty]).is_none() => {
                    differs = differs.or(Some((ty0, ty)));
                }
                Some(_) => {}
                None => first = Some(ty),
            }
        }
        let (a, b) = differs?;
        let (what, shown) = if def.reactive {
            ("case", "what is shown")
        } else {
            ("option", "the pick")
        };
        let choice = self.elem_label(def.at.0, def.at.1);
        let mut args = self.branch_args(def, &self.names().path_text(id).to_string(), &[]);
        args.extend([
            ("reference", format!("${}", self.dast.macro_written(mark))),
            ("reason", "types".to_string()),
            ("firstType", a.tag().to_string()),
            ("secondType", b.tag().to_string()),
        ]);
        Some(Error::IndexIntoBranches {
            code: INTO_BRANCHES,
            written: format!("${}", self.dast.macro_written(mark)),
            reason: format!(
                "`{}` shows a `<{}>` in one {what} of `{choice}` and a `<{}>` in another, so what the index reaches into would change with {shown}. Hold one type in each.",
                self.names().path_text(id),
                a.tag(),
                b.tag(),
            ),
            mark,
            args: Box::new(args),
        })
    }

    /// Whether an index into interface name `id` of choice `cid` is read
    /// case by case: every branch's element a repeat, a select of several
    /// or a list of points, of item types that join (ADR 0143, decision 3).
    pub(in crate::compile) fn iface_indexable(&self, cid: ChoiceId, id: &[NameId]) -> bool {
        self.choice(cid).reactive
            && self.iface_collection(cid, id).is_some()
            && self.iface_members_indexable(cid, id)
    }

    /// [`Self::iface_indexable`] for an index with names after it
    /// (`$cc.r[1].t`): what each case's names read there is joined, so
    /// the iterations of a repeat may hold several components (#5616).
    pub(in crate::compile) fn iface_indexable_by(
        &self,
        cid: ChoiceId,
        id: &[NameId],
        names_follow: bool,
    ) -> bool {
        self.iface_indexable(cid, id)
            || names_follow
                && self.choice(cid).reactive
                && self.choice(cid).branches.iter().all(|&b| {
                    self.iface_member(b, id).is_some_and(|x| {
                        matches!(self.outlined(b).elems[x.index()].body, Body::Repeat { .. })
                    })
                })
    }

    /// Whether every branch's element for interface name `id` of `cid` is
    /// one an index reads into case by case.
    fn iface_members_indexable(&self, cid: ChoiceId, id: &[NameId]) -> bool {
        self.choice(cid)
            .branches
            .iter()
            .all(|&b| match self.iface_member(b, id) {
                Some(x) => match self.outlined(b).elems[x.index()].body {
                    Body::Repeat { .. } => true,
                    // A conditional in the case that shows the name from
                    // inside it: indexable where its own is (#5142).
                    Body::Choice(c) if self.choice(c).reactive => {
                        self.iface_indexable(c, &id[id.len() - 1..])
                    }
                    Body::Choice(c) => !self.choice(c).reactive,
                    // A list of points: each is a point of its own.
                    // One of components: each is one (LISTS-2.5).
                    _ => {
                        let ty = self.elem(b, x).component_type;
                        ty.holds_list_points() || ty.plays(Role::ItemList)
                    }
                },
                None => false,
            })
    }

    /// The plan of reference `m`, `steps` its path as far as the interface
    /// name at place `at` with one index after it, into a collection every
    /// case declares ([`Self::iface_indexable`], ADR 0143, decision 3):
    /// what the elements made in the cases for it read, else, where it
    /// ends there, the index each case's is read at, copied case by case.
    /// None for any other path.
    #[allow(clippy::too_many_arguments)]
    fn index_each_case(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        hops: u32,
        steps: &[Step],
        m: NodeId,
        at: usize,
        display: Written,
    ) -> Result<Option<RefId>> {
        let d = self.dast;
        let part = d.macro_parts(m).nth(at).expect("a part at each name");
        let mut indices = d.part_indices(part);
        let (Some(expr), None) = (indices.next(), indices.next()) else {
            return Ok(None);
        };
        let Some((Step::Iface(cid, path), before)) = steps.split_last() else {
            return Ok(None);
        };
        let names_follow = self.names_after(m, at).is_some_and(|rest| !rest.is_empty());
        if !self.iface_indexable_by(*cid, path, names_follow) {
            return Ok(None);
        }
        let index = self.plan_index(ar, t, scope, expr, display)?;
        if let Some(error) = self.past_every_case(ar, *cid, path, &index, m) {
            self.at_reference(ar, m, Err(error))?;
            return Ok(Some(self.nothing(ar, m)));
        }
        let ends = at + 1 == d.macro_path(m).len();
        let mut steps = steps.to_vec();
        let entries = if let Some(rest) = self.names_after(m, at)
            && let Some(id) = self.branch_item(ar, *cid, path, &index, &rest, hops, before)
        {
            *steps.last_mut().expect("an interface name") = Step::Iface(*cid, Box::new([id]));
            Vec::new()
        } else if index.is_dynamic() {
            // Copied case by case, the copy would be of a component a cell
            // names.
            return Err(Error::Unsupported(format!(
                "`${display}`: an index that changes as the document runs, into a collection each case declares, reads only a value, and only where every case's collection is a repeat"
            )));
        } else if ends {
            vec![EntryIndex { index, width: 1 }]
        } else {
            return Ok(None);
        };
        Ok(Some(ar.push_ref(RefPlan {
            then: None,
            hops,
            steps,
            prop: None,
            entries,
            display: RefDisplay::Written,
            node: m,
        })))
    }

    /// The conditional reference `p` reads through an index after a name
    /// its cases declare, and the elements made in them for it, where what
    /// it names in each is a group.
    pub(in crate::compile) fn group_items(
        &self,
        ar: &Arenas,
        p: RefId,
    ) -> Option<(ChoiceId, Vec<ElemId>)> {
        let plan = &ar.refs[p.index()];
        let Some(Step::Iface(cid, path)) = plan.steps.last() else {
            return None;
        };
        let [id] = path[..] else {
            return None;
        };
        let item = self.settled.branch_items.get(cid)?;
        item.iter().find(|item| item.id == id && item.of_groups)?;
        let xs: Option<Vec<ElemId>> = self
            .choice(*cid)
            .branches
            .iter()
            .map(|&b| match self.iface_hit(b, path) {
                NameHit::One(x) => Some(x),
                _ => None,
            })
            .collect();
        Some((*cid, xs?))
    }

    /// The names of reference `m` after the one at place `at`, a `.` before
    /// each; None when one of them has an index.
    pub(in crate::compile) fn names_after(&self, m: NodeId, at: usize) -> Option<String> {
        let d = self.dast;
        let mut out = String::new();
        for (part, &name) in d.macro_parts(m).zip(d.macro_path(m)).skip(at + 1) {
            if d.part_indices(part).next().is_some() {
                return None;
            }
            out.push('.');
            out.push_str(d.strings.get(name).trim());
        }
        Some(out)
    }

    /// Whether interface path `path` of choice `cid` is one made for an
    /// index into what its branches declare ([`Self::branch_item`]).
    pub(in crate::compile) fn is_branch_item(&self, cid: ChoiceId, path: &[NameId]) -> bool {
        let items = self.settled.branch_items.get(&cid);
        matches!(path[..], [id] if items.is_some_and(|items| items.iter().any(|x| x.id == id)))
    }

    /// The name of the elements made in the cases of `cid` for `index`,
    /// read `hops` templates above the reference and through steps
    /// `before`, after interface path `path`, with names `rest` after it.
    #[allow(clippy::too_many_arguments)]
    fn branch_item(
        &self,
        ar: &Arenas,
        cid: ChoiceId,
        path: &[NameId],
        index: &IndexPlan,
        rest: &str,
        hops: u32,
        before: &[Step],
    ) -> Option<NameId> {
        // A cell is the same one where the path only names elements beside
        // the conditional.
        let beside = before.iter().all(|s| matches!(s, Step::Elem(_)));
        self.settled
            .branch_items
            .get(&cid)?
            .iter()
            .find(|item| {
                (*item.path == *path
                    // Read from the conditional itself, held in a case of
                    // another (`$cc.r[2]`, #5142): its item for the name
                    // each case's one element carries.
                    || path.is_empty()
                        && self.choice(cid).branches.iter().all(|&b| {
                            matches!(self.iface_hit(b, &item.path), NameHit::One(x)
                                if self.one_elem(b) == Some(x))
                        }))
                    && *item.rest == *rest
                    && (item.index == *index && index.constant_value().is_some()
                        || beside && same_index(ar, index, hops, &item.index, 1))
            })
            .map(|item| item.id)
    }

    /// How many items `c`, an item of a list of components in template `t`,
    /// makes, where the DoenetML fixes it.
    fn items_made(&self, t: TemplateId, c: &Child) -> Option<i64> {
        let Child::Elem(x) = *c else {
            return None;
        };
        match self.outlined(t).elems[x.index()].body {
            Body::Repeat { .. } => self.written_iterations(t, x),
            Body::Collect { .. } => None,
            Body::Choice(cid) if !self.choice(cid).reactive => {
                self.choice(cid).num_to_select.map(i64::from)
            }
            Body::Choice(_) => None,
            // A copy of a sort of components: as many as it orders.
            _ if self.orders_components(t, x).is_some() => {
                i64::try_from(self.elem_children(t, x).len()).ok()
            }
            _ => Some(1),
        }
    }

    /// The error of literal `index`, written in reference `m`, into
    /// interface name `id` of choice `cid` ([`Self::iface_indexable`]) when
    /// it is past what each branch's collection makes, as their DoenetML
    /// fixes it: it names nothing in any state (DIAGNOSTICS-2.7). None
    /// where some branch may have it.
    fn past_every_case(
        &self,
        ar: &Arenas,
        cid: ChoiceId,
        id: &[NameId],
        index: &IndexPlan,
        m: NodeId,
    ) -> Option<Error> {
        let k = index.constant_value()?;
        if k < 1 {
            return Some(Error::IndexBelowOne(self.dast.macro_written(m)));
        }
        let mut most: Option<(i64, TemplateId, ElemId, crate::error::Holds)> = None;
        let mut inner = None;
        for &b in &self.choice(cid).branches {
            let x = self.iface_member(b, id)?;
            let (t, e) = self.linked_member(ar, b, x);
            let (n, what) = match self.outlined(t).elems[e.index()].body {
                Body::Repeat { .. } => (
                    self.written_iterations(t, e)?,
                    crate::error::Holds::Iterations as fn(usize) -> crate::error::Holds,
                ),
                // A conditional showing the name from inside it: past
                // every case of its own, said there (#5142).
                Body::Choice(c) if self.choice(c).reactive => {
                    let last = &id[id.len().saturating_sub(1)..];
                    inner = Some(self.past_every_case(ar, c, last, index, m)?);
                    continue;
                }
                Body::Choice(c) => (
                    i64::from(self.choice(c).num_to_select?),
                    crate::error::Holds::Picks as fn(usize) -> crate::error::Holds,
                ),
                // A list of components: as many as each of its items makes.
                _ if self.outlined(t).elems[e.index()]
                    .component_type
                    .plays(Role::ItemList) =>
                {
                    let items = self.list_items(t, e);
                    let counts = items.iter().map(|c| self.items_made(t, c));
                    (
                        counts.sum::<Option<i64>>()?,
                        crate::error::Holds::Items as fn(usize) -> crate::error::Holds,
                    )
                }
                _ => return None,
            };
            if k <= n {
                return None;
            }
            if most.is_none_or(|(least, ..)| n > least) {
                most = Some((n, t, e, what(usize::try_from(n).unwrap_or(0))));
            }
        }
        match most {
            Some((_, t, e, has)) => Some(self.past_made(m, t, e, k, has)),
            None => inner,
        }
    }

    /// Whether every branch's element named `id` of choice `cid` is a
    /// collection, whatever its item type: sealing compares them by their
    /// items (ADR 0143, decision 2), so outlining refuses none of them.
    fn iface_all_collections(&self, cid: ChoiceId, id: &[NameId]) -> bool {
        !id.is_empty()
            && (self
                .choice(cid)
                .branches
                .iter()
                .all(|&b| match self.iface_hit(b, id) {
                    NameHit::One(x) => self.collection_item(b, x).is_some(),
                    _ => false,
                })
                || self.iface_repeats_of_values(cid, id).is_some())
    }

    /// Whether the branches' elements named `id` of choice `cid` are
    /// collections of two tags, one of whose items are one component each
    /// and another's several (`<repeat>` of a math and a text beside a
    /// `<select>` of maths): sealing's every-branch error, by their tags.
    /// Of one tag, sealing would tell them the same: not this.
    fn iface_several_beside_one(&self, cid: ChoiceId, id: &[NameId]) -> bool {
        let mut tags = Vec::new();
        let (mut one, mut several) = (false, false);
        for &b in &self.choice(cid).branches {
            let NameHit::One(x) = self.iface_hit(b, id) else {
                return false;
            };
            let el = &self.outlined(b).elems[x.index()];
            tags.push(el.component_type);
            if self.collection_item(b, x).is_some() {
                one = true;
            } else if match el.body {
                Body::Repeat { .. } => true,
                Body::Choice(c) => {
                    let def = self.choice(c);
                    !def.reactive && def.num_to_select.is_some_and(|n| n >= 2)
                }
                _ => false,
            } {
                several = true;
            } else {
                return false;
            }
        }
        !id.is_empty() && one && several && tags.iter().any(|&t| t != tags[0])
    }

    /// The every-branch error for reference `m` (written `display`) to
    /// interface name `id` of choice `cid`, whose branches' collections
    /// hold items of types that join at nothing, read by index (ADR 0143,
    /// decision 2): None when they join, or are not all collections.
    fn iface_items_differ(
        &self,
        cid: ChoiceId,
        id: &[NameId],
        m: NodeId,
        display: &dyn std::fmt::Display,
    ) -> Option<Error> {
        if !self.iface_all_collections(cid, id) || self.iface_collection(cid, id).is_some() {
            return None;
        }
        let def = self.choice(cid);
        let items: Vec<ComponentType> = def
            .branches
            .iter()
            .filter_map(|&b| match self.iface_hit(b, id) {
                NameHit::One(x) => self.collection_item(b, x),
                _ => None,
            })
            .collect();
        let i0 = *items.first()?;
        let i1 = *items
            .iter()
            .find(|&&i| crate::components::types::join(&[i0, i]).is_none())?;
        let what = if def.reactive { "case" } else { "option" };
        let choice = self.elem_label(def.at.0, def.at.1);
        let name = self.names().path_text(id);
        let written = format!("${display}");
        let args = Box::new(crate::diagnostics::type_change_args(
            &written,
            &name,
            what,
            &choice,
            (
                "items",
                "firstItemType",
                i0.tag(),
                "secondItemType",
                i1.tag(),
            ),
        ));
        Some(Error::NameTypeChangesWithBranch {
            written: written.into(),
            choice: choice.clone(),
            name: name.clone(),
            reason: format!(
                "`{name}` is a collection of `<{}>` in one {what} of `{choice}` and of `<{}>` in another, so its type would change with what is shown. Use the same type, or different names.",
                i0.tag(),
                i1.tag(),
            ).into(),
            mark: m,
            args,
        })
    }

    /// The conditional or the select of one pick that is all branch `b` of
    /// a choice shows, through groups of one.
    pub(in crate::compile) fn choice_shown(&self, b: TemplateId) -> Option<ChoiceId> {
        let x = self.stood_for(b, self.one_elem(b)?);
        match self.outlined(b).elems[x.index()].body {
            Body::Choice(c) if self.shows_one_branch(c) => Some(c),
            _ => None,
        }
    }

    /// Whether choice `c` shows one of its branches at a time: a
    /// conditional, or a select that picks one.
    fn shows_one_branch(&self, c: ChoiceId) -> bool {
        self.choice(c).reactive || self.choice(c).num_to_select == Some(1)
    }

    /// Whether branch `b` of a choice shows nothing, whatever is chosen: it
    /// is empty, or holds one empty group, or a choice whose every branch
    /// is so (VALUES-1.7).
    pub(in crate::compile) fn shows_nothing(&self, b: TemplateId) -> bool {
        if self.components(b, &self.outlined(b).children).is_empty() {
            return true;
        }
        if let Some(c) = self.choice_shown(b) {
            return self
                .choice(c)
                .branches
                .iter()
                .all(|&ib| self.shows_nothing(ib));
        }
        let Some(x) = self.one_elem(b) else {
            return false;
        };
        let x = self.stood_for(b, x);
        let el = &self.outlined(b).elems[x.index()];
        el.component_type.plays(Role::Group)
            && matches!(el.body, Body::Plain)
            && !self.is_container_copy_pending(b, x)
            && self.components(b, &el.children).is_empty()
    }

    /// Whether group `x` of template `b` is made from another, whose
    /// content it may not hold yet.
    fn is_container_copy_pending(&self, b: TemplateId, x: ElemId) -> bool {
        let el = &self.outlined(b).elems[x.index()];
        el.extend.is_some()
            || el.node != NodeId::NONE
                && ["extend", "copy", "copyWithState"]
                    .iter()
                    .any(|a| self.dast.attr_peek(el.node, a).is_some())
    }

    /// Whether choice `cid`, which shows one branch at a time, has one that
    /// shows nothing, itself or through a choice inside it, and otherwise
    /// one component in each, of types that join: an index after it reads
    /// into the one shown, and names nothing while there is none
    /// (CHOICES-1.5, VALUES-1.7, #5514).
    pub(in crate::compile) fn nothing_in_some(&self, cid: ChoiceId) -> bool {
        let (mut types, mut nothing) = (Vec::new(), false);
        self.types_shown(cid, 0, &mut types, &mut nothing)
            && nothing
            && !types.is_empty()
            && (types.iter().all(|&ty| ty == types[0])
                || crate::components::types::join(&types).is_some())
    }

    /// The types of the one component each branch of choice `cid` shows,
    /// pushed on `types`, and whether any shows nothing; false where one
    /// holds other than one element.
    fn types_shown(
        &self,
        cid: ChoiceId,
        depth: u32,
        types: &mut Vec<ComponentType>,
        nothing: &mut bool,
    ) -> bool {
        depth < 8
            && self.shows_one_branch(cid)
            && self.choice(cid).branches.iter().all(|&b| {
                if self.shows_nothing(b) {
                    *nothing = true;
                    return true;
                }
                if let Some(c) = self.choice_shown(b) {
                    return self.types_shown(c, depth + 1, types, nothing);
                }
                let Some(x) = self.one_elem(b) else {
                    return false;
                };
                let ty = self.outlined(b).elems[self.stood_for(b, x).index()].component_type;
                types.push(ty);
                !ty.plays(Role::Group)
            })
    }

    /// The type branches `branches` each holding one component show as
    /// one: the type theirs join in, or the one type every branch's
    /// component has (a repeat in each, a list in each). None when they
    /// differ, or a branch holds other than one.
    pub(in crate::compile) fn branches_alike(
        &self,
        branches: &[TemplateId],
    ) -> Option<ComponentType> {
        // A repeat or a collect is read through a branch interface by its
        // iterations, which isn't done yet.
        self.branches_one_type(branches)
            .filter(|ty| !ty.lists_items() || self.branches_type(branches).is_some())
    }

    /// Where `steps`, the last of them in template `t`, end at a pick of a
    /// select whose options hold one component each, not all of the type
    /// they join at (a number beside a math), end them at what the pick
    /// shows, of that type. The select, where they end at a pick.
    pub(in crate::compile) fn join_pick(
        &self,
        t: TemplateId,
        steps: &mut Vec<Step>,
    ) -> Option<ChoiceId> {
        let [.., Step::Elem(x), Step::Item(Collection::Picks, _)] = steps[..] else {
            return None;
        };
        let Body::Choice(cid) = self.outlined(t).elems[x.index()].body else {
            return None;
        };
        let types = self.option_types(cid);
        // A group of one is the stand-in's to see through: its `hide` isn't
        // what it holds (#3668).
        if types.iter().any(|&ty| ty != types[0])
            && !(types.iter().flatten()).any(|ty| ty.stands_for_its_one())
            && let Some(ty) = self.branches_type(&self.choice(cid).branches)
            && ty.copyable()
        {
            steps.push(Step::Iface(cid, Box::new([])));
        }
        Some(cid)
    }

    /// Whether `cid` is a conditional each case of which shows a list of
    /// points.
    pub(in crate::compile) fn shows_lists_of_points(&self, cid: ChoiceId) -> bool {
        let def = self.choice(cid);
        def.reactive
            && def.branches.iter().all(|&b| {
                self.iface_member(b, &[])
                    .is_some_and(|x| self.elem(b, x).component_type.holds_list_points())
            })
    }

    /// Whether select `cid` picks several, of options that hold one
    /// component each, of types that join in none.
    pub(in crate::compile) fn unlike_options(&self, cid: ChoiceId) -> bool {
        let def = self.choice(cid);
        !def.reactive
            && def.num_to_select != Some(1)
            && !def.branches.is_empty()
            && def.branches.iter().all(|&b| self.one_elem(b).is_some())
            && self.branches_type(&def.branches).is_none()
    }

    /// The error of reference `m`, which names a pick of select `cid` by
    /// its index, where the options hold one component each, of types that
    /// join in none: a text beside a math.
    fn unlike_pick(&self, cid: ChoiceId, m: NodeId) -> Option<Error> {
        let types: Vec<ComponentType> =
            (self.option_types(cid).into_iter()).collect::<Option<_>>()?;
        let (&a, rest) = types.split_first()?;
        let b = rest.iter().find(|&&b| b != a)?;
        if types.iter().any(|ty| ty.default_sel().is_none())
            || crate::components::types::join(&types).is_some()
        {
            return None;
        }
        let written = format!("${}", self.dast.macro_written(m));
        Some(Error::IndexIntoBranches {
            // list-item-type-unknown
            code: "doenet-w0213",
            reason: format!(
                "its type isn't known when the document loads, as one option holds a `<{}>` and another a `<{}>`. Hold one type in each.",
                a.tag(),
                b.tag()
            ),
            args: Box::new(vec![
                ("item", written.clone()),
                ("kind", "reference".to_string()),
            ]),
            written,
            mark: m,
        })
    }

    /// [`Self::branches_alike`], a repeat or a collect in each branch
    /// included: whether an index after the choice is no every-branch
    /// error (`doenet-e0095`).
    fn branches_one_type(&self, branches: &[TemplateId]) -> Option<ComponentType> {
        if let Some(ty) = self.branches_type(branches) {
            return Some(ty);
        }
        let mut types = branches.iter().map(|&b| {
            self.one_elem(b)
                .map(|x| self.outlined(b).elems[x.index()].component_type)
        });
        // A group stands for what it holds, which is not one type.
        let first = types.next()??;
        (!first.plays(Role::Group) && types.all(|ty| ty == Some(first))).then_some(first)
    }

    /// The components among `children` of template `t`: all but blank text
    /// and a setup, a container never drawn (LISTS-2.4).
    fn components<'c>(&self, t: TemplateId, children: &'c [Child]) -> Vec<&'c Child> {
        children
            .iter()
            .filter(|c| match c {
                Child::Text(id) => !self.dast.strings.get(*id).trim().is_empty(),
                c => !self.uncounted(t, c),
            })
            .collect()
    }

    /// The option and the one component it holds of element `e` of template
    /// `t`, a select that picks one from one option.
    fn sole_option(&self, t: TemplateId, e: ElemId) -> Option<(TemplateId, ElemId)> {
        let Body::Choice(cid) = self.outlined(t).elems[e.index()].body else {
            return None;
        };
        let def = self.choice(cid);
        let &[b] = &def.branches[..] else {
            return None;
        };
        if def.reactive || def.num_to_select != Some(1) {
            return None;
        }
        match self.components(b, &self.outlined(b).children)[..] {
            [&Child::Elem(x)] => Some((b, x)),
            _ => None,
        }
    }

    /// The branch, and the `$ref` that is all it holds, of element `e` of
    /// template `t`: a select that picks one from one option, or a
    /// conditional whose one case is written always shown.
    fn sole_branch_ref(&self, t: TemplateId, e: ElemId) -> Option<(TemplateId, RefChildId)> {
        let Body::Choice(cid) = self.outlined(t).elems[e.index()].body else {
            return None;
        };
        let def = self.choice(cid);
        let &[b] = &def.branches[..] else {
            return None;
        };
        let always = if def.reactive {
            def.conditions.first().is_some_and(|c| {
                c.is_none_or(|a| {
                    self.attr_text(a)
                        .is_some_and(|v| v.trim().eq_ignore_ascii_case("true"))
                })
            })
        } else {
            def.num_to_select == Some(1)
        };
        match self.components(b, &self.outlined(b).children)[..] {
            [&Child::Macro(id)] if always => Some((b, id)),
            _ => None,
        }
    }

    /// What `$ref` child `id` of template `b`, a branch's or an iteration's,
    /// names when that is one component outside `b` reached by names and
    /// literal indices: the path to it, from `b`. None for anything else.
    fn through_sole_ref(
        &self,
        ar: &mut Arenas,
        b: TemplateId,
        id: RefChildId,
    ) -> Result<Option<Reached>> {
        let node = self.outlined(b).ref_children[id.index()].node;
        let q = self.plan_ref_naming(ar, b, ROOT_SCOPE, node)?;
        if ar.refs[q.index()].hops == 0 {
            return Ok(None);
        }
        Ok(self.reached_by(ar, b, q))
    }

    /// Where reference `q` of template `b` ends, when it is reached by names
    /// and literal indices alone.
    fn reached_by(&self, ar: &Arenas, b: TemplateId, q: RefId) -> Option<Reached> {
        let plan = &ar.refs[q.index()];
        if plan.then.is_some() || plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let mut t = self.template_up(b, plan.hops);
        let mut at = None;
        let mut after_iface = false;
        for step in &plan.steps {
            match step {
                Step::Elem(x) => at = Some(*x),
                // `$cc.x`: the value list each branch gives that name, the
                // shown one's (#3811).
                Step::Iface(cid, path) if !path.is_empty() => {
                    let of = |b: TemplateId| {
                        self.iface_member(b, path).filter(|&x| {
                            let ty = self.elem(b, x).component_type;
                            // Of points, its items are components.
                            ty.list().is_some() && !ty.lists_points()
                        })
                    };
                    let branches = &self.choice(*cid).branches;
                    if !branches.iter().all(|&b| of(b).is_some()) {
                        return None;
                    }
                    t = branches[0];
                    at = of(t);
                    after_iface = true;
                }
                Step::Iter(ip) if ip.constant_value().is_some() => {
                    let x = at.take()?;
                    let Body::Repeat { template } = self.outlined(t).elems[x.index()].body else {
                        return None;
                    };
                    t = template;
                }
                _ => return None,
            }
        }
        at.map(|e| Reached {
            hops: plan.hops,
            steps: plan.steps.clone(),
            t,
            e,
            after_iface,
        })
    }

    /// The value list every branch of a choice gives a name that a group
    /// stands for, `e` of template `t`: one holding only its reference
    /// (`<group>$cc.x</group>`), a copy of one, or one made from an
    /// iteration that does (LISTS-2.4, #3811).
    fn branches_list_in_group(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        mut e: ElemId,
    ) -> Result<Option<Reached>> {
        let macro_of = |children: &[Child]| match self.components(t, children)[..] {
            [&Child::Macro(id)] => Some(id),
            _ => None,
        };
        for _ in 0..16 {
            let el = self.outlined(t).elems[e.index()].clone();
            if !el.component_type.plays(Role::Group) || !matches!(el.body, Body::Plain) {
                return Ok(None);
            }
            if let Some(&q) = self.settled.iteration_copies.get(&(t, e)) {
                let steps = ar.refs[q.index()].steps.clone();
                let [names @ .., Step::Elem(r), Step::Iter(_)] = &steps[..] else {
                    return Ok(None);
                };
                let Body::Repeat { template } = self.outlined(t).elems[r.index()].body else {
                    return Ok(None);
                };
                if ar.refs[q.index()].hops != 0
                    || !names.iter().all(|s| matches!(s, Step::Elem(_)))
                    || !self.within_written_iterations(template, &steps)
                {
                    return Ok(None);
                }
                let [&Child::Macro(id)] =
                    self.components(template, &self.outlined(template).children)[..]
                else {
                    return Ok(None);
                };
                let to = self.through_sole_ref(ar, template, id)?;
                return Ok(to
                    .filter(|to| to.after_iface && to.hops == 1)
                    .map(|to| Reached { hops: 0, ..to }));
            }
            if let Some(id) = macro_of(&el.children) {
                let node = self.outlined(t).ref_children[id.index()].node;
                let q = self.plan_ref_naming(ar, t, e, node)?;
                let to = self.reached_by(ar, t, q);
                return Ok(to.filter(|to| to.after_iface && to.hops == 0));
            }
            match self.extended_original(ar, t, e)? {
                Some((ot, oe)) if ot == t && oe != e => e = oe,
                _ => return Ok(None),
            }
        }
        Ok(None)
    }

    /// Whether `steps`, names and then an index into the repeat whose
    /// iteration template `t` is, reach an iteration its DoenetML says it
    /// makes.
    fn within_written_iterations(&self, t: TemplateId, steps: &[Step]) -> bool {
        let Some((pt, pe)) = self.outlined(t).parent else {
            return false;
        };
        let Some((Step::Iter(ip), names)) = steps.split_last() else {
            return false;
        };
        names.iter().all(|s| matches!(s, Step::Elem(_)))
            && ip
                .constant_value()
                .zip(self.written_iterations(pt, pe))
                .is_some_and(|(k, n)| (1..=n).contains(&k))
    }

    /// The error of index `k` written at `m` past what collection `e` of
    /// template `t` makes, which is `has`.
    /// The largest index `ip`, planned in template `t`, takes where it is
    /// not one literal: literals and the positions of iterations of
    /// repeats whose count the DoenetML fixes. None where a cell gives
    /// one of its terms, or it is a literal (checked as one).
    pub(in crate::compile) fn largest_index(&self, t: TemplateId, ip: &IndexPlan) -> Option<i64> {
        if ip.constant_value().is_some() {
            return None;
        }
        ip.terms.iter().try_fold(0i64, |sum, term| {
            let k = match *term {
                IndexTerm::Const(k) => k,
                IndexTerm::Iter(hops) => {
                    let (pt, re) = self.outlined(self.template_up(t, hops)).parent?;
                    self.written_iterations(pt, re)?
                }
                IndexTerm::Holding(h) => {
                    let (pt, re) = self.outlined(self.template_up(t, h.hops)).parent?;
                    h.of(self.written_iterations(pt, re)?)
                }
                IndexTerm::Cell(..) => return None,
            };
            sum.checked_add(k)
        })
    }

    pub(in crate::compile) fn past_made(
        &self,
        m: NodeId,
        t: TemplateId,
        e: ElemId,
        k: i64,
        has: crate::error::Holds,
    ) -> Error {
        let written = self.dast.macro_written(m);
        let end = format!("[{k}]");
        let display = match written.find(&end) {
            Some(at) => written[..at].to_string(),
            None => self.elem_label(t, e).to_string(),
        };
        Error::NoEntry {
            display,
            entry: k,
            referent: format!("the `<{}>`", self.written_tag(t, e)),
            has,
        }
    }

    /// The error of `index`, the last of reference `m`, into a wrapper
    /// holding the several components `held` of template `t`, a group or
    /// an `iteration` of a repeat, whose tag is `tag`: it names the one the
    /// index would pick.
    fn index_into_several(
        &self,
        m: NodeId,
        t: TemplateId,
        held: &[&Child],
        index: &IndexPlan,
        tag: String,
        iteration: bool,
    ) -> Error {
        let written = self.dast.macro_written(m);
        let child = index
            .constant_value()
            .and_then(|k| held.get(usize::try_from(k).ok()?.checked_sub(1)?))
            .and_then(|c| match c {
                Child::Elem(x) => Some(self.outlined(t).elems[x.index()].name),
                _ => None,
            })
            .filter(|&name| name != StrId::NONE)
            .map(|name| self.dast.strings.get(name).to_string());
        Error::IndexIntoSeveral {
            written,
            tag,
            iteration,
            count: held.len(),
            child,
        }
    }

    /// The error of reference `m`, whose first name `name` finds nothing:
    /// an index after a branch's own name (`$o[1]` of an `<option>`), which
    /// makes no component, says what it indexes.
    fn unknown_name(&self, m: NodeId, name: StrId) -> Error {
        let d = self.dast;
        let name = d.strings.get(name);
        let indexed = d
            .macro_parts(m)
            .next()
            .is_some_and(|p| d.part_indices(p).next().is_some());
        if indexed
            && let Some(n) = crate::compile::Names::default().only(d, name)
            && matches!(d.str(n), "option" | "case" | "else")
        {
            return Error::IndexSelectsNothing {
                reference: d.reference_written(m),
                tag: d.str(n).to_string(),
            };
        }
        // The branch itself, named whole (`$o`), is no component
        // (REFERENCES-1.9, #4990).
        if !indexed
            && d.macro_path(m).len() == 1
            && let Some(n) = crate::compile::Names::default().only(d, name)
            && let Some(error) = crate::compile::part_of_a_choice(match d.str(n) {
                // An `<else>` is read as a case with no condition.
                "case" if d.attr_peek(n, "condition").is_none() => "else",
                tag => tag,
            })
        {
            return Error::AtNode {
                mark: m,
                error: Box::new(error),
            };
        }
        Error::UnknownName(name.into())
    }

    /// The tag element `e` of template `t` is written with.
    /// Whether element `e`, of type `ty`, has the prop `name` names by the
    /// type its tag is written as: a `<polygon>` made as a copy of a
    /// rectangle has a polygon's props, not its source's.
    fn tag_has_prop(&self, t: TemplateId, e: ElemId, ty: ComponentType, name: &str) -> bool {
        let node = self.outlined(t).elems[e.index()].node;
        if node == NodeId::NONE || self.dast.kind(node) != NodeKind::Element {
            return true;
        }
        match ComponentType::from_tag(self.dast.str(node)) {
            Some(tag) if tag != ty && crate::components::types::is_a(ty, tag) => {
                tag.named_prop(name).is_some()
            }
            _ => true,
        }
    }

    pub(in crate::compile) fn written_tag(&self, t: TemplateId, e: ElemId) -> String {
        let el = &self.outlined(t).elems[e.index()];
        let d = self.dast;
        [el.node, el.source()]
            .into_iter()
            .find(|&n| n != NodeId::NONE && d.kind(n) == NodeKind::Element)
            .map_or_else(
                || el.component_type.tag().to_string(),
                // A `<section>` is loaded as a `<division>` of that type.
                |n| {
                    let tag = d.str(n);
                    (d.attr_peek(n, "type").filter(|_| tag == "division"))
                        .and_then(|a| self.attr_text(a))
                        .map_or_else(|| tag.to_string(), |ty| ty.trim().to_string())
                },
            )
    }

    /// The name after an entry of a list over a value that is the entry
    /// itself, where `t` is such a list's item: a vector list's
    /// `displacement`, which its `value` reads (#4378, #2989).
    fn item_itself(&self, t: TemplateId) -> Option<&'static str> {
        let (pt, e) = self.outlined(t).parent?;
        self.outlined(pt).elems[e.index()]
            .component_type
            .entry_itself()
    }

    /// Whether template `t` holds a component, or a reference to one, and
    /// text beside it.
    pub(in crate::compile) fn holds_text_beside(&self, t: TemplateId) -> bool {
        let held = &self.outlined(t).children;
        held.iter().any(|c| !matches!(c, Child::Text(_)))
            && held.iter().any(
                |c| matches!(c, Child::Text(s) if !self.dast.strings.get(*s).trim().is_empty()),
            )
    }

    /// How many values template `t` holds for a list: its components, and
    /// what its text would split into.
    pub(in crate::compile) fn values_held(&self, t: TemplateId) -> usize {
        (self.outlined(t).children.iter())
            .map(|c| match c {
                Child::Text(id) => {
                    let text = self.dast.strings.get(*id).trim();
                    match text.is_empty() {
                        true => 0,
                        false => crate::components::values::list::split_pieces(text).len(),
                    }
                }
                c => usize::from(!self.uncounted(t, c)),
            })
            .sum()
    }

    /// Whether template `t` holds a reference among its children.
    pub(in crate::compile) fn holds_a_reference(&self, t: TemplateId) -> bool {
        (self.outlined(t).children.iter()).any(|c| matches!(c, Child::Macro(_)))
    }

    /// The one element template `t` holds, a setup aside (LISTS-2.4).
    pub(in crate::compile) fn one_elem(&self, t: TemplateId) -> Option<ElemId> {
        let mut comps = self
            .outlined(t)
            .children
            .iter()
            .filter(|c| !matches!(c, Child::Text(_)) && !self.uncounted(t, c));
        match (comps.next(), comps.next()) {
            (Some(Child::Elem(e)), None) => Some(*e),
            _ => None,
        }
    }
}

/// Whether branch `k` of choice `def` is its `<else>`.
fn is_else(def: &ChoiceDef, k: usize) -> bool {
    def.reactive && def.conditions.get(k).is_some_and(Option::is_none)
}

/// The code of an index after a choice, or after what a name in each of its
/// branches shows, that names no one component (reference-index-into-branches).
const INTO_BRANCHES: &str = "doenet-e0095";

/// Which of choice `def`'s branches `several` hold several, for a message:
/// `options 2 and 3 hold`, `case 1 and the &lt;else&gt; hold`.
fn who_holds(def: &ChoiceDef, several: &[usize]) -> String {
    let branch = if def.reactive { "case" } else { "option" };
    let cases: Vec<String> = several
        .iter()
        .filter(|&&k| !is_else(def, k))
        .map(|k| (k + 1).to_string())
        .collect();
    let with_else = several.iter().any(|&k| is_else(def, k));
    let cases = match cases.len() {
        0 => String::new(),
        1 => format!("{branch} {}", cases[0]),
        _ => {
            let (last, before) = cases.split_last().expect("several");
            format!("{branch}s {} and {last}", before.join(", "))
        }
    };
    match (cases.is_empty(), with_else) {
        (true, true) => "the `<else>` holds".to_string(),
        (false, true) => format!("{cases} and the `<else>` hold"),
        (false, false) if several.len() == 1 => format!("{cases} holds"),
        _ => format!("{cases} hold"),
    }
}

/// Reference `m` as written, with `name` put before the name at place `i`
/// of its path (`$g.P.x` for `$g.x`), or before index `index` of that
/// place (`$s[1].P[2]` for `$s[1][2]`).
fn name_put_in(d: &Dast, m: NodeId, i: usize, index: Option<usize>, name: &str) -> String {
    let written = d.macro_written(m);
    let (mut depth, mut dots, mut opened) = (0, 0, 0);
    let mut at = written.len();
    for (k, c) in written.char_indices() {
        match c {
            '.' if depth == 0 => {
                dots += 1;
                if index.is_none() && dots == i {
                    at = k;
                    break;
                }
            }
            '[' => {
                if depth == 0 && dots == i {
                    if index == Some(opened) {
                        at = k;
                        break;
                    }
                    opened += 1;
                }
                depth += 1;
            }
            ']' => depth -= 1,
            _ => {}
        }
    }
    format!("{}.{name}{}", &written[..at], &written[at..])
}

/// What a wrapper's one `$ref` names ([`SourceReader::through_sole_ref`]):
/// element `e` of template `t`, `steps` from `hops` templates up.
struct Reached {
    hops: u32,
    steps: Vec<Step>,
    t: TemplateId,
    e: ElemId,
    /// Whether `steps` end with a name every branch of a choice declares
    /// (`$cc.x`), `e` the first branch's.
    after_iface: bool,
}

/// The error of an extend of, or a reference to, a `<tag>` that is part of
/// a choice; None for any other tag.
pub(in crate::compile) fn part_of_a_choice(tag: &str) -> Option<Error> {
    let parent = match tag {
        "option" => "select",
        "case" | "else" => "conditionalContent",
        _ => return None,
    };
    Some(Error::PartOfAChoice {
        tag: tag.to_string(),
        parent,
    })
}

/// Whether planning a reference failed because it names nothing, which is an
/// error at the reference that boxes nothing, and the missing value (DIAGNOSTICS-2.7,
/// ADR 0046): a name no
/// component has or several share, a property or an index the referent
/// does not have.
pub(in crate::compile) fn is_names_nothing(e: &Error) -> bool {
    matches!(
        e,
        Error::UnknownName(_)
            | Error::AmbiguousName(_)
            | Error::NotInInterface { .. }
            | Error::UnknownProp { .. }
            | Error::CollectionHasNoProp { .. }
            | Error::NotIndexable(_)
            | Error::NoEntry { .. }
            | Error::IndexBelowOne(_)
            | Error::IndexIntoSeveral { .. }
            | Error::IndexSelectsNothing { .. }
            | Error::IndexThroughProp(..)
            | Error::PathTooDeep(_)
            | Error::NameMissingInBranch { .. }
            | Error::NameTypeChangesWithBranch { .. }
            | Error::IndexIntoBranches { .. }
            | Error::PropertyAfterSeveral { .. }
            | Error::ResponsesByIndex { .. }
    )
}

/// The entry the current core's name for one names (`x`, `y`, `z`; `x1`,
/// `x2`, ...): its number, 1-based.
pub(in crate::compile) fn named_entry(name: &str) -> Option<i64> {
    match name {
        "x" => Some(1),
        "y" => Some(2),
        "z" => Some(3),
        _ => name
            .strip_prefix('x')?
            .parse::<i64>()
            .ok()
            .filter(|&k| k >= 1),
    }
}

/// Whether `name` names an entry of a value (`x`, `y2`), as
/// [`named_entry`] does.
pub(in crate::compile) fn names_an_entry(name: &str) -> bool {
    named_entry(name).is_some()
}

/// Whether `name` after an answer reaches its responses (ANSWERS-1.2): `(record,
/// submitted)`, `record` for `submittedResponses` and `currentResponses`
/// (a field names the response), `submitted` for the submitted ones.
pub(in crate::compile) fn response_names(name: &str) -> Option<(bool, bool)> {
    match name {
        "submittedResponses" => Some((true, true)),
        "currentResponses" => Some((true, false)),
        "submittedResponse" => Some((false, true)),
        "currentResponse" => Some((false, false)),
        _ => None,
    }
}

/// Whether node `n` is a reference through an answer's responses
/// (`$a.submittedResponse`, `$a.currentResponses.mi`).
pub(crate) fn names_responses(d: &Dast, n: NodeId) -> bool {
    n != NodeId::NONE
        && d.kind(n) == NodeKind::Macro
        && (d.macro_path(n).iter().skip(1))
            .any(|&name| response_names(d.strings.get(name).trim()).is_some())
}

/// A named sequence read whole whose length changes
/// ([`SourceReader::live_sequence`]).
#[derive(Debug, Clone, Copy)]
pub(in crate::compile) struct LiveSequence {
    /// The sequence.
    pub prop: RefProp,
    /// The prop holding how many of its entries are live.
    pub live: RefProp,
    /// How many entries it has, live or not, where the records tell.
    pub entries: Option<usize>,
    /// Whether it is of a choice input that selects several.
    pub several: bool,
}

impl SourceReader<'_> {
    /// Whether element `x` of template `t` records a list response: an
    /// answer whose choice input selects several, by its own
    /// `selectMultiple` or, the one its `<choice>`s are sugar for, the
    /// answer's (ADR 0077, amended; ADR 0088).
    fn records_list(&self, ar: &Arenas, t: TemplateId, x: ElemId) -> bool {
        let elems = &self.outlined(t).elems;
        if elems[x.index()]
            .component_type
            .def()
            .submit
            .is_none_or(|s| s.lists.is_none())
        {
            return false;
        }
        self.elem_children(t, x).into_iter().any(|k| {
            let row = &elems[k.index()];
            crate::components::is_choice_input(row.component_type)
                && if row.node == NodeId::NONE {
                    self.answer_selects_several(ar, t, x)
                } else {
                    self.chooses_several(ar, t, k)
                }
        })
    }

    /// Whether answer `x` of template `t` is written `selectMultiple`: a
    /// clone's own, else its original's.
    fn answer_selects_several(&self, ar: &Arenas, t: TemplateId, x: ElemId) -> bool {
        let (mut t, mut x) = (t, x);
        for _ in 0..16 {
            let el = self.elem(t, x);
            if el.node != NodeId::NONE && self.dast.attr_peek(el.node, "selectMultiple").is_some() {
                return self.attr_on(el.node, "selectMultiple");
            }
            if !el.cloned {
                return false;
            }
            match self.extended_original(ar, t, x) {
                Ok(Some(original)) => (t, x) = original,
                _ => return false,
            }
        }
        false
    }

    /// The responses reference `p` of template `t` reads when it names an
    /// answer's whole record of several (`$a.submittedResponses`, one per
    /// response, in the order the answer makes them), and whether it reads
    /// the submitted ones. None for anything else, and for an answer with
    /// a response per iteration of a repeat, whose count is the run's.
    pub(in crate::compile) fn record_responses(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<(Vec<ElemId>, bool)> {
        let rp = ar.refs[p.index()].prop?;
        if rp.of.def().machinery != Some(crate::components::Machinery::Answer) {
            return None;
        }
        let (plural, submitted) = response_names(&rp.name())?;
        let (rt, e) = self.static_target(ar, t, p)?;
        if !plural || self.iteration_responses_of(rt, e).next().is_some() {
            return None;
        }
        let made = self.responses_in_order(ar, rt, e);
        (made.len() > 1).then_some((made, submitted))
    }

    /// The responses answer `e` of template `t` makes, in the order its
    /// record holds them (ANSWERS-1.2): those of its `forAnswer` inputs, of
    /// the inputs a copy has from its source, then of the inputs written in
    /// it as written (COPIES-1.10, #5857), then of what it records from
    /// outside it.
    /// A copy's clones of them are in its source's order.
    pub(in crate::compile) fn responses_in_order(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Vec<ElemId> {
        let children = self.elem_children(t, e);
        let mut made: Vec<ElemId> = (children.iter().copied())
            .filter(|&k| {
                let row = &self.outlined(t).elems[k.index()];
                row.written() == NodeId::NONE && row.component_type.plays(Role::Response)
            })
            .collect();
        let inputs = self.answer_responses_of(t, e);
        if inputs.is_empty()
            && let Some(p) = self.outlined(t).elems[e.index()].extend
            && let Some(source) = self.plan_elem_target(ar, t, p).filter(|&s| s != e)
        {
            let order = self.responses_in_order(ar, t, source);
            made.order_by_key(|&r| {
                let of = (self.outlined(t).elems[r.index()].extend)
                    .and_then(|p| self.plan_elem_target(ar, t, p));
                order.iter().position(|&o| Some(o) == of)
            });
            return made;
        }
        let named = self.for_answer(t, e);
        made.order_by_key(|&r| {
            let Some(&((hops, x), _)) = inputs.iter().find(|&&(_, x)| x == r) else {
                // What a `<parsons>` records is at the `<parsons>`.
                let recorder = (self.value_responses_of(t, e).iter())
                    .find(|v| v.1 == r)
                    .and_then(|&(p, _)| match ar.refs[p.index()] {
                        RefPlan {
                            hops: 0, ref steps, ..
                        } => match steps[..] {
                            [Step::Elem(x)] => Some(x),
                            _ => None,
                        },
                        _ => None,
                    })
                    .filter(|&x| {
                        (self.outlined(t).elems[x.index()].component_type).records_on_submit()
                    });
                let Some(x) = recorder else {
                    return (3, NodeId::NONE);
                };
                let recorder = &self.outlined(t).elems[x.index()];
                return match (children.contains(&x), recorder.cloned) {
                    (true, true) => (1, recorder.source()),
                    (true, false) => (2, recorder.node),
                    (false, _) => (0, NodeId::NONE),
                };
            };
            let input = &self.outlined(t).elems[x.index()];
            if named.iter().any(|&(k, _)| k == (hops, x)) {
                (0, NodeId::NONE)
            } else if self.records_outside(t, e, r) {
                (3, NodeId::NONE)
            } else if input.cloned {
                (1, input.source())
            } else {
                (2, input.node)
            }
        });
        made
    }

    /// Response `k`, from 1, of the whole record reference `p` names
    /// ([`Self::record_responses`]), as a reference to it.
    pub(in crate::compile) fn record_entry(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
        k: usize,
    ) -> Option<RefPlan> {
        let (made, submitted) = self.record_responses(ar, t, p)?;
        let &r = made.get(k.checked_sub(1)?)?;
        let mut one = ar.refs[p.index()].clone();
        let name = if submitted { "submitted" } else { "response" };
        one.prop = RefProp::named(Role::Response.ty(), name);
        one.steps.push(Step::Elem(r));
        Some(one)
    }

    /// The response answer `e` of template `t` records, and its prop, for
    /// `$a.submittedResponses.mi` (`field`, the input's name, resolved as
    /// a reference from the answer is) or, with no field, its one response
    /// (ANSWERS-1.2): the `response` it made for that input, else its
    /// own when it reads its one input itself. `doenet-e0101` for a field
    /// naming no response of it, `doenet-e0102` for no field with several.
    fn response_at(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        (plural, submitted): (bool, bool),
        field: &[StrId],
        display: Written<'_>,
    ) -> Result<(ElemId, PropSel)> {
        let made: &[(InputKey, ElemId)] = self
            .settled
            .answer_responses
            .get(&(t, e))
            .map_or(&[], Vec::as_slice);
        // An extend, the same answer again (REFERENCES-1.9), records none
        // of the values its referent records: its responses are the
        // referent's (ADR 0098).
        let row = &self.outlined(t).elems[e.index()];
        // A copy of an answer (`copy`, or one in a copy or an extend of
        // what holds it) records into its own clone of each value
        // response its referent makes, which its own submit fills: the
        // record it reads is that clone, not the referent's (#3705).
        if made.is_empty()
            && self.settled.answers_outlined
            && !self.settled.value_responses.contains_key(&(t, e))
            && let Some(r) = row.extend.and_then(|p| self.plan_elem_target(ar, t, p))
            && r != e
            && let Ok((x, sel)) = self.response_at(ar, t, r, (plural, submitted), field, display)
            && let Some(k) = if x == r {
                // All of several, bare: the copy's own record of them, once
                // it has them.
                let several = |e| self.responses_in_order(ar, t, e).len() > 1;
                let all = plural && field.is_empty() && several(r);
                // Planned again once it has (`Outlining::response_extends`).
                if all && !several(e) {
                    return Err(Error::NoResponse(display.to_string()));
                }
                all.then_some(e)
            } else {
                let own = self.elem_children(t, e).into_iter().find(|&k| {
                    let kid = &self.outlined(t).elems[k.index()];
                    kid.cloned
                        && kid.node == NodeId::NONE
                        && kid.extend.and_then(|p| self.plan_elem_target(ar, t, p)) == Some(x)
                });
                if own.is_none()
                    && row.copy.unlinked()
                    && self.outlined(t).elems[x.index()]
                        .component_type
                        .plays(Role::Response)
                {
                    return Err(Error::NoResponse(display.to_string()));
                }
                own
            }
        {
            return Ok((k, sel));
        }
        if made.is_empty()
            && self.settled.answers_outlined
            && row.cloned
            && row.copy == crate::dast::CopyKind::Extend
            && !self.settled.value_responses.contains_key(&(t, e))
            && let Some(r) = row.extend.and_then(|p| self.plan_elem_target(ar, t, p))
            && r != e
        {
            return self.response_at(ar, t, r, (plural, submitted), field, display);
        }
        let prop_of = |x: ElemId| {
            let ty = self.outlined(t).elems[x.index()].component_type;
            // A list response, the whole list (ANSWERS-1.2, ADR 0077,
            // amended).
            let name = match (submitted, self.records_list(ar, t, x)) {
                (true, false) => "submitted",
                (false, false) => "response",
                (true, true) => "submittedIndices",
                (false, true) => "responseIndices",
            };
            ty.resolve_prop(name)
                .map(|sel| (x, sel))
                .ok_or_else(|| Error::Internal(format!("<{}> has no `{name}`", ty.tag())))
        };
        let Some((&first, rest)) = field.split_first() else {
            // Its one response: an input's, else a value's it records
            // (ADR 0098), else its own.
            let values: &[(RefId, ElemId)] = self
                .settled
                .value_responses
                .get(&(t, e))
                .map_or(&[], Vec::as_slice);
            // Of types, or in places, only the run knows (TYPES-2.3).
            if self.settled.undecided_responses.contains_key(&(t, e)) {
                return Err(Error::ResponseTypesUndecided {
                    written: format!("${display}"),
                    mark: self.made_from_or(display.1),
                });
            }
            // Those a repeat in its whens, or one it considers, makes, one
            // per iteration (#3715): none of them its own either.
            if self
                .considered_repeats_of(t, e)
                .iter()
                .any(|(_, _, refs)| !refs.is_empty())
            {
                return Err(if plural {
                    Error::Unsupported(format!(
                        "'${display}', all the responses of an <answer> that a <repeat> makes some of"
                    ))
                } else {
                    Error::SeveralResponses(display.to_string())
                });
            }
            // A response per iteration of a repeat in it, as many as the
            // run counts: no field reads them whole yet, and the answer's
            // own response is none of them.
            // All of them whole, of repeats whose counts are written: their
            // values joined, as of several (#3680).
            if plural && self.iteration_record(t, e).is_some() {
                let ty = self.outlined(t).elems[e.index()].component_type;
                let name = if submitted {
                    "submittedResponses"
                } else {
                    "currentResponses"
                };
                return ty
                    .prop_index(name)
                    .map(|pi| (e, PropSel::At(PropAt::Position(pi))))
                    .ok_or_else(|| Error::SeveralResponses(display.to_string()));
            }
            // With a `<considerAsResponses>`, the values it names are its
            // responses, the inputs in the repeat none of them
            // (answer.consider-as-responses, #3680).
            let designated = !values.is_empty() && {
                let node = self.outlined(t).elems[e.index()].written();
                node != NodeId::NONE
                    && self.dast.children(node).iter().any(|&c| {
                        self.dast.kind(c) == NodeKind::Element
                            && self.dast.str(c) == "considerAsResponses"
                    })
            };
            if !designated && self.iteration_responses_of(t, e).next().is_some() {
                return Err(if plural {
                    Error::Unsupported(format!(
                        "'${display}', all the responses of an <answer> with an input in a <repeat>: name one, as ${display}.r[1].mi"
                    ))
                } else {
                    Error::SeveralResponses(display.to_string())
                });
            }
            return match (made, values) {
                // Its responses not yet made: an extend naming it is
                // planned again once they are.
                ([], []) if !self.settled.answers_outlined => {
                    Err(Error::NoResponse(display.to_string()))
                }
                ([], []) => self
                    .own_choice_text(ar, t, e, submitted)
                    .map_or_else(|| prop_of(e), Ok),
                ([(_, r)], []) | ([], [(_, r)]) => prop_of(*r),
                // The record of several, bare (`$a.submittedResponses`):
                // their values joined, as the current core shows its list
                // (row 100); the one response of several is an error.
                _ if plural => {
                    let ty = self.outlined(t).elems[e.index()].component_type;
                    let name = if submitted {
                        "submittedResponses"
                    } else {
                        "currentResponses"
                    };
                    // Private: read by position.
                    ty.prop_index(name)
                        .map(|pi| (e, PropSel::At(PropAt::Position(pi))))
                        .ok_or_else(|| Error::SeveralResponses(display.to_string()))
                }
                _ => Err(Error::SeveralResponses(display.to_string())),
            };
        };
        let none = || Error::NoResponse(display.to_string());
        // A value it records whose reference is written as the field
        // (`$m2` for `.m2`), with no index: one the path from the answer
        // can't reach, or whose target only the run knows, an input in a
        // case (#3680).
        let by_path = || {
            let d = self.dast;
            self.settled
                .value_responses
                .get(&(t, e))
                .into_iter()
                .flatten()
                .find(|&&(p, _)| {
                    let node = ar.refs[p.index()].node;
                    let path = d.macro_path(node);
                    node != NodeId::NONE
                        && path.len() == field.len()
                        && path
                            .iter()
                            .zip(field)
                            .all(|(&a, &b)| d.strings.get(a).trim() == d.strings.get(b).trim())
                        && d.macro_parts(node)
                            .all(|part| d.part_indices(part).next().is_none())
                })
                .map(|&(_, r)| r)
                .or_else(|| self.considered_list_named(ar, t, e, field))
                .or_else(|| self.marked_response_named(ar, t, e, field))
        };
        // The path from the answer, as a reference resolves it: its first
        // name from the answer, each after it a name inside the last.
        let Some((hops, mut x)) = self.lookup(t, e, first)? else {
            return by_path().map_or_else(|| Err(none()), prop_of);
        };
        let xt = self.template_up(t, hops);
        for &name in rest {
            // A name in a conditional's cases is no one element's.
            let Some(inside) = self.child_named(xt, x, name)? else {
                return by_path().map_or_else(|| Err(none()), prop_of);
            };
            x = inside;
        }
        let key = (hops, x);
        if let Some(&(_, r)) = made.iter().find(|(k, _)| *k == key) {
            return prop_of(r);
        }
        // Its responses not yet made: an extend naming one is planned
        // again once they are (TYPES-2.2), not as the answer's own.
        if made.is_empty() && !self.settled.answers_outlined {
            return Err(Error::NoResponse(display.to_string()));
        }
        // A value it records (ADR 0098): the response made for it.
        if let Some(&(_, r)) = self
            .settled
            .value_responses
            .get(&(t, e))
            .into_iter()
            .flatten()
            .find(|&&(p, _)| self.static_target(ar, t, p) == Some((xt, x)))
        {
            return prop_of(r);
        }
        // An answer that reads its one input itself: its own response. An
        // input outside it is no field of it (#3706).
        // A copy's inputs are its referent's.
        let own_input = self.outlined(t).elems[e.index()].extend.is_some()
            || self.elem_children(t, e).into_iter().any(|k| {
                k == key.1
                    || self
                        .inputs_inside(t, k)
                        .is_some_and(|inside| inside.contains(&key.1))
            });
        if made.is_empty()
            && key.0 == 0
            && own_input
            && self.outlined(t).elems[key.1.index()]
                .component_type
                .response()
                .is_some()
        {
            return self
                .own_choice_text(ar, t, e, submitted)
                .map_or_else(|| prop_of(e), Ok);
        }
        by_path().map_or_else(|| Err(none()), prop_of)
    }

    /// The response of answer `e` of template `t` for the component marked
    /// `isResponse` that `field` names, made from one reference
    /// (`<math name="r1" extend="$mi" isResponse/>`): the one made for what
    /// it refers to, else the answer's own (ANSWERS-1.2, #3683).
    fn marked_response_named(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        field: &[StrId],
    ) -> Option<ElemId> {
        let &[field] = field else { return None };
        let name = |n: StrId| self.dast.strings.get(n).trim();
        let is_field = |n: StrId| name(n) == name(field);
        if let Some((&(.., key), _)) = (self.settled.marked_inputs.iter())
            .find(|&(&(at, x, _), &n)| (at, x) == (t, e) && is_field(n))
        {
            return match self.settled.answer_responses.get(&(t, e)) {
                Some(made) if !made.is_empty() => {
                    made.iter().find(|&&(k, _)| k == key).map(|&(_, r)| r)
                }
                _ => Some(e),
            };
        }
        (self.settled.value_responses.get(&(t, e))?.iter())
            .find(|&&(p, _)| {
                (self.settled.marked_names.get(&ar.refs[p.index()].node))
                    .is_some_and(|&n| is_field(n))
            })
            .map(|&(_, r)| r)
    }

    /// The response of answer `e` of template `t` for the list made around
    /// a collection its `<considerAsResponses>` holds
    /// ([`crate::dast::Dast::with_shown_items`]), by the path `field` that
    /// names it there, or its own name (#3412).
    fn considered_list_named(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        field: &[StrId],
    ) -> Option<ElemId> {
        let d = self.dast;
        let same = |path: &[StrId]| {
            path.len() == field.len()
                && (path.iter().zip(field))
                    .all(|(&a, &b)| d.strings.get(a).trim() == d.strings.get(b).trim())
        };
        self.settled
            .value_responses
            .get(&(t, e))?
            .iter()
            .find(|&&(p, _)| {
                let item = self
                    .static_target(ar, t, p)
                    .and_then(|(at, x)| d.shown_list_item(self.outlined(at).elems[x.index()].node));
                item.is_some_and(|item| match d.kind(item) {
                    NodeKind::Macro => same(d.macro_path(item)),
                    _ => matches!(field, &[name] if d.written_name(item)
                        == Some(d.strings.get(name).trim())),
                })
            })
            .map(|&(_, r)| r)
    }

    /// Whether response `x` of answer `e` of template `t` (the answer
    /// itself for its own response) records a text: a text answer's own,
    /// a text input's, or a value that is a text.
    /// The choice input selecting several that value response `x` of
    /// answer `e` of template `t` records, named in the answer's template
    /// by elements alone: its type, that path and its `selectedValues`.
    fn several_choices_named(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        x: ElemId,
    ) -> Option<(ComponentType, Vec<Step>, PropSel)> {
        let &(p, _) = self
            .settled
            .value_responses
            .get(&(t, e))?
            .iter()
            .find(|&&(_, r)| r == x)?;
        let plan = &ar.refs[p.index()];
        if plan.hops != 0 || plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let Some(&Step::Elem(c)) = plan.steps.last() else {
            return None;
        };
        if !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        let row = &self.outlined(t).elems[c.index()];
        (crate::components::is_choice_input(row.component_type) && self.chooses_several(ar, t, c))
            .then_some(())?;
        let vsel = row.component_type.resolve_prop("selectedValues")?;
        Some((row.component_type, plan.steps.clone(), vsel))
    }

    /// The response of `answer` that records what the names of reference `m`
    /// from place `i` on, with an index among them, are the path to from the
    /// answer (`$a.submittedResponses.r[1].mi`, ANSWERS-1.2); None where it
    /// records no such.
    fn response_by_path(
        &self,
        ar: &mut Arenas,
        answer: (TemplateId, ElemId),
        m: NodeId,
        i: usize,
    ) -> Option<ElemId> {
        let (t, e) = answer;
        let made = self.settled.value_responses.get(&answer)?;
        let scope = self.outlined(t).elems[e.index()].name_scope;
        let head = self.dast.macro_path(m)[i];
        let (hops, x) = self.lookup_in_doc(t, scope, head, 0, m).ok()??;
        if hops != 0 {
            return None;
        }
        let planned = ar.refs.len();
        let (said, unnamed) = (ar.warnings.len(), ar.naming_nothing.clone());
        // An index on its first name is read too.
        let d = self.dast;
        let part = d.macro_parts(m).nth(i)?;
        if let Some(expr) = d.part_indices(part).next() {
            let index = self.plan_index(ar, t, scope, expr, Written(d, m)).ok()?;
            ar.index_given = Some((*expr.first()?, index));
        }
        let p = self.plan_from(ar, t, x, m, i).ok();
        ar.index_given = None;
        let key = p.and_then(|p| self.value_key(ar, t, p));
        let found = key.and_then(|key| {
            (made
                .iter()
                .find(|&&(p, _)| self.value_key(ar, t, p).as_ref() == Some(&key)))
            .map(|&(_, x)| x)
        });
        ar.truncate_refs(planned);
        ar.warnings.truncate(said);
        ar.naming_nothing = unnamed;
        found
    }

    /// Whether response `x` of answer `e` of template `t` records a value
    /// from outside the answer: one `<considerAsResponses>` names, an
    /// input or another value, not an input the answer holds (#3706).
    fn records_outside(&self, t: TemplateId, e: ElemId, x: ElemId) -> bool {
        if self
            .settled
            .value_responses
            .get(&(t, e))
            .is_some_and(|v| v.iter().any(|&(_, r)| r == x))
        {
            return true;
        }
        let Some(&((hops, input), _)) = self
            .settled
            .answer_responses
            .get(&(t, e))
            .into_iter()
            .flatten()
            .find(|&&(_, r)| r == x)
        else {
            return false;
        };
        hops != 0
            || !self.elem_children(t, e).into_iter().any(|k| {
                k == input
                    || self
                        .inputs_inside(t, k)
                        .is_some_and(|inside| inside.contains(&input))
            })
    }

    fn response_is_text(&self, ar: &Arenas, t: TemplateId, e: ElemId, x: ElemId) -> bool {
        if x == e {
            let node = self.outlined(t).elems[e.index()].node;
            return node != NodeId::NONE && matches!(self.answer_is_text(t, e, node), Ok(true));
        }
        if let Some(&((hops, input), _)) = self
            .settled
            .answer_responses
            .get(&(t, e))
            .into_iter()
            .flatten()
            .find(|&&(_, r)| r == x)
        {
            let it = self.template_up(t, hops);
            return matches!(
                self.outlined(it).elems[input.index()]
                    .component_type
                    .response(),
                Some(ResponseKind::Text(_))
            );
        }
        self.settled
            .value_responses
            .get(&(t, e))
            .into_iter()
            .flatten()
            .find(|&&(_, r)| r == x)
            .is_some_and(|&(p, _)| self.ref_value_kind(ar, t, p) == Some(ValueKind::Text))
    }

    /// The text answer `e` of template `t` records of a choice input of
    /// its own that selects one, its own response: the input's
    /// `responseValue`, or the `submittedValue` its submit leaves, each the
    /// choice's text, blank for none, as the current core's response. The answer's own
    /// `submitted` is the place chosen, a number.
    fn own_choice_text(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        submitted: bool,
    ) -> Option<(ElemId, PropSel)> {
        // Its one input, a choice input: a choice answer.
        let inputs: Vec<ElemId> = self
            .elem_children(t, e)
            .into_iter()
            .filter(|&k| {
                self.outlined(t).elems[k.index()]
                    .component_type
                    .response()
                    .is_some()
            })
            .collect();
        let &[ci] = inputs.as_slice() else {
            return None;
        };
        if !matches!(
            self.outlined(t).elems[ci.index()].component_type.response(),
            Some(crate::components::ResponseKind::Index(_))
        ) {
            return None;
        }
        let ty = self.outlined(t).elems[ci.index()].component_type;
        // One that selects several: its chosen texts joined (#3762).
        let name = match (self.records_list(ar, t, e), submitted) {
            (false, true) => "submittedValue",
            (false, false) => "responseValue",
            (true, true) => "submittedValues",
            (true, false) => "responseValues",
        };
        // Private: read by position.
        let pi = ty.prop_index(name)?;
        Some((ci, PropSel::At(PropAt::Position(pi))))
    }
}

/// The attributes a repeat's count follows.
const REPEAT_COUNT_ATTRS: &[&str] = &[
    "for",
    "from",
    "to",
    "step",
    "length",
    "exclude",
    "numIterates",
];

#[cfg(test)]
mod tests {
    use super::parse_index;

    /// `parse_index` reads as `str::parse` does a `plan_index` term
    /// (whitespace stripped, leading `+`s dropped) and a
    /// `plan_entry_index` literal (trimmed).
    #[test]
    fn index_text_reads_as_parse_does() {
        let cases = [
            "1",
            " 2 ",
            "+ 1",
            " - 1",
            "-1",
            "+-1",
            "-+1",
            "++3",
            "+",
            "-",
            "",
            "  ",
            "1 2",
            "12a",
            "a",
            "007",
            "-0",
            "1.5",
            "9223372036854775807",
            "9223372036854775808",
            "-9223372036854775808",
            "-9223372036854775809",
            "\u{a0}4\u{a0}",
            "٣",
            "1\t",
            "+ -",
        ];
        for case in cases {
            let stripped: String = case.chars().filter(|c| !c.is_whitespace()).collect();
            let old = stripped.trim_start_matches('+').parse::<i64>().ok();
            let chars = case
                .chars()
                .filter(|c| !c.is_whitespace())
                .skip_while(|&c| c == '+');
            assert_eq!(parse_index(chars), old, "term {case:?}");
            let old = case.trim().parse::<i64>().ok();
            let chars = case.chars().skip_while(|c| c.is_whitespace());
            assert_eq!(parse_index(chars), old, "literal {case:?}");
        }
    }
}

/// A name a spreadsheet's cells go by (ADR 0134), with the row and column
/// it names, 1-based, when the name gives them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GridAddress {
    /// `cellB3`.
    Cell(i64, i64),
    /// `cells` and `rows`, indexed row then column.
    Rows,
    /// `columns`, indexed column then row.
    Columns,
    /// `row3`, `rowC`, indexed by column.
    Row(i64),
    /// `column2`, `columnB`, indexed by row.
    Column(i64),
    /// `rangeB2C3`: the places between two corners, either order; whole
    /// only.
    Range((i64, i64), (i64, i64)),
}

/// How a spreadsheet's place is read through a prefixed address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReadAs {
    /// Its formula computed (`evaluatedCellB1`).
    Evaluated,
    /// Its text as a point (`pointsInCellA1`).
    Point,
}

/// The places a whole row, column, range or grid of a spreadsheet names
/// (`SourceReader::grid_lines`): the part they make, and their places row
/// by row, each a row and column from 1.
pub(in crate::compile) struct GridLines {
    pub(in crate::compile) part: crate::components::containers::spreadsheet::placement::Part,
    pub(in crate::compile) lines: Vec<Vec<(i64, i64)>>,
    /// The row of a `Part::Row`, or the column of a `Part::Column`, that an
    /// index a value gives names (`$s.rows[$n]`, #3367): its place in
    /// `lines` is 0, and the reference ends at this index.
    pub(in crate::compile) at: Option<IndexPlan>,
    /// Whether each place is read once its formula is computed
    /// (`$s.evaluatedRow1`, #2970).
    pub(in crate::compile) evaluated: bool,
}

/// A spreadsheet's element tree as outlining made it, for placing its
/// cells at compile: `unknown` once something a build decides is met (a
/// `$ref` child, a copy); `going` once it holds a whole row or column an
/// index a value gives names (`$s.rows[$n]`, #3367), whose cells are there
/// only while the index names one, and are not placed here.
struct OutlinePlaces<'r, 'a> {
    rd: &'r SourceReader<'a>,
    t: TemplateId,
    unknown: std::cell::Cell<bool>,
    going: std::cell::Cell<bool>,
    /// The references planned so far, where a cell made of such a row or
    /// column is told by its own.
    refs: &'r [RefPlan],
}

impl crate::components::containers::spreadsheet::placement::PlaceTree for OutlinePlaces<'_, '_> {
    type C = ElemId;

    fn part(&self, c: ElemId) -> crate::components::containers::spreadsheet::placement::Part {
        use crate::components::containers::spreadsheet::placement::{Part, part_of};
        let el = &self.rd.outlined(self.t).elems[c.index()];
        let part = part_of(el.component_type);
        // A cell a whole row or column an index names made: there only
        // while the index names one.
        if part == Part::Cell
            && el.node == NodeId::NONE
            && el.extend.is_some_and(|p| {
                self.refs.get(p.index()).is_some_and(|plan| {
                    plan.steps
                        .iter()
                        .any(|s| matches!(s, Step::Iter(ix) if ix.constant_value().is_none()))
                })
            })
        {
            self.going.set(true);
            return Part::Other;
        }
        // What places: a copy, a repeat or a choice is a build's.
        if part != Part::Other && (el.extend.is_some() || !matches!(el.body, Body::Plain)) {
            self.unknown.set(true);
        }
        part
    }

    fn children(&self, c: ElemId) -> Vec<ElemId> {
        let el = &self.rd.outlined(self.t).elems[c.index()];
        el.children
            .iter()
            .filter_map(|k| match k {
                Child::Elem(k) => Some(*k),
                Child::Macro(k) => {
                    let m = self.rd.outlined(self.t).ref_children[k.index()].node;
                    if names_grid_cells(self.rd.dast, m) && index_from_a_value(self.rd.dast, m) {
                        self.going.set(true);
                    } else {
                        self.unknown.set(true);
                    }
                    None
                }
                Child::Text(_) => None,
            })
            .collect()
    }

    fn attr(&self, c: ElemId, name: &str) -> Option<String> {
        let node = self.rd.outlined(self.t).elems[c.index()].node;
        if node == NodeId::NONE {
            return None;
        }
        crate::components::containers::spreadsheet::placement::written_attr(
            self.rd.dast,
            node,
            name,
        )
    }
}

impl SourceReader<'_> {
    /// At reference `m`, planned as `p` from template `t`: when it names a
    /// place of a spreadsheet's grid at a literal row and column
    /// (`$s.cellC1`), whether that is past the grid's edge
    /// ([`Self::past_grid_edge`]).
    /// The count of coordinates element `e` of template `t` writes, a
    /// point's or a vector's fixed at the load (#2989): the entries of the
    /// literal tuple that is its content or its `coords`, one for a lone
    /// value there, three with a `z` and no content, as many as a literal
    /// `xs` has; `None` when the source doesn't fix it.
    pub(in crate::compile) fn written_dims(&self, t: TemplateId, e: ElemId) -> Option<usize> {
        let row = self.elem(t, e);
        let (d, node) = (self.dast, row.node);
        if !matches!(
            row.component_type.text_kind(),
            Some(crate::components::TextKind::Coords(..))
        ) || node == NodeId::NONE
        {
            return None;
        }
        let given = |names: &[&str]| names.iter().any(|a| d.attr_peek(node, a).is_some());
        if given(&["extend", "copy", "copyWithState"]) {
            return None;
        }
        let children = d.children(node);
        // Attributes alone (#3444).
        if given(&["coords", "xs", "x", "y", "z"]) {
            let bare = (children.iter()).all(|&n| {
                self.is_not_content(n) || d.kind(n) == NodeKind::Text && d.str(n).trim().is_empty()
            });
            if !bare || given(&["tail", "head", "displacement"]) {
                return None;
            }
            if given(&["z"]) {
                return Some(3);
            }
            if given(&["x", "y"]) {
                return None;
            }
            if let Some(a) = d.attr_peek(node, "coords") {
                return self.literal_coord_count(d.attr_children(a));
            }
            let xs = self.attr_text(d.attr_peek(node, "xs")?)?;
            return (!xs.contains(['(', ',', '$'])).then(|| xs.split_whitespace().count());
        }
        // A vector of no content: its literal pieces, when they agree.
        if children.is_empty() {
            let pieces = ["tail", "head", "displacement"];
            if !["tail", "head"]
                .iter()
                .any(|a| d.attr_peek(node, a).is_some())
            {
                return None;
            }
            let mut dims = None;
            for name in pieces {
                let Some(a) = d.attr_peek(node, name) else {
                    continue;
                };
                let n = self.literal_tuple_len(d.attr_children(a))?;
                if dims.is_some_and(|m| m != n) {
                    return None;
                }
                dims = Some(n);
            }
            return dims;
        }
        self.literal_coord_count(children)
    }

    /// The entries of the literal tuple `nodes` write, or one for a lone
    /// value (`w`), text alone.
    fn literal_coord_count(&self, nodes: &[NodeId]) -> Option<usize> {
        self.literal_tuple_len(nodes).or_else(|| {
            let d = self.dast;
            let text: String = (nodes.iter())
                .map(|&n| (d.kind(n) == NodeKind::Text).then(|| d.str(n)))
                .collect::<Option<_>>()?;
            let lone = !text.trim().is_empty() && !text.contains([',', '(', '[', '{', '⟨', '\\']);
            (lone && self.math_text(nodes).is_ok()).then_some(1)
        })
    }

    /// The entries of the literal tuple `nodes` write, text alone with no
    /// reference in it.
    fn literal_tuple_len(&self, nodes: &[NodeId]) -> Option<usize> {
        if nodes.is_empty() || nodes.iter().any(|&c| self.dast.kind(c) != NodeKind::Text) {
            return None;
        }
        let mt = self.math_text(nodes).ok()?;
        if mt.tokens().iter().any(|t| matches!(t, Token::Cell(_))) {
            return None;
        }
        expr::tuple_entries(mt.tokens()).map(|e| e.len())
    }

    /// The check of a literal index into the entries of a math by one of
    /// its names for them (`$w.list[3]` of `(3,4)`, `$u.matrix[1][3]`),
    /// against what the math is written with, as an index into the math
    /// itself is checked (DIAGNOSTICS-2.7, #2674).
    fn check_entry_of_part(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        m: NodeId,
    ) -> Result<()> {
        let plan = &ar.refs[p.index()];
        let Some(part) = plan.prop.map(|rp| rp.name()) else {
            return Ok(());
        };
        if plan.entries.is_empty() || !matches!(&*part, "list" | "vector" | "matrix" | "rows") {
            return Ok(());
        }
        let lists = matches!(&*part, "list" | "vector");
        let last = match plan.steps.last() {
            Some(&Step::Elem(e)) if plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) => e,
            _ => return Ok(()),
        };
        let at = (self.template_up(t, plan.hops), last);
        let path: Option<Vec<usize>> = (plan.entries.iter())
            .map(|x| usize::try_from(x.index.constant_value()?).ok())
            .collect();
        let Some(path) = path.filter(|path| !path.contains(&0)) else {
            return Ok(());
        };
        // As it is written, without the indices after the name.
        let written = self.dast.macro_written(m);
        let shown = (path.iter()).fold(written.as_str(), |shown, _| {
            shown.rsplit_once('[').map_or(shown, |(before, _)| before)
        });
        for (i, &k) in path.iter().enumerate() {
            let inside = &path[..i];
            let index = IndexPlan::constant(k as i64);
            match self.written_entries_at(ar, at.0, at.1, inside) {
                // One value is a list of itself.
                Some(0) if i == 0 => return Ok(()),
                // A tuple's matrix is one column: each row has one entry.
                Some(0) if i == 1 && !lists && k == 1 => return Ok(()),
                _ if i > 1 && !lists => return Ok(()),
                Some(n) => {
                    let r = self.entry_written_at(&index, n, at.0, at.1, shown, inside);
                    if r.is_err() {
                        return self.unless_it_changes(ar, m, at, r);
                    }
                }
                None => return Ok(()),
            }
        }
        Ok(())
    }

    /// `r`, the check of reference `m`'s literal index against the entries
    /// math `e` is written with: where it is past them, and the math is a
    /// value something can change, the graph says whether anything does
    /// ([`Arenas::past_written`], #5341). A matrix written with its rows
    /// keeps its size.
    fn unless_it_changes(
        &self,
        ar: &mut Arenas,
        m: NodeId,
        (t, e): (TemplateId, ElemId),
        r: Result<()>,
    ) -> Result<()> {
        match r {
            Err(_)
                if !ar.never_given.contains(&m)
                    && !self.elem(t, e).component_type.def().flags.matrix =>
            {
                ar.past_written.insert(m);
                Ok(())
            }
            r => r,
        }
    }

    /// `r`, the check of reference `m` written past an end the DoenetML
    /// fixes: an error that boxes what holds it where it is content, and
    /// one at the reference alone in an attribute, which leaves its tag
    /// made (`bindValueTo="$tt[1][3]"`, DIAGNOSTICS-2.7).
    fn at_reference(&self, ar: &mut Arenas, m: NodeId, r: Result<()>) -> Result<()> {
        match r {
            Err(error) if self.settled.attr_owner.contains_key(&m) => {
                ar.error_at(m, &error);
                Ok(())
            }
            r => r,
        }
    }

    /// Where the point `p`, planned from `t`, names whole starts, where a
    /// reader can drag it from there: one written with two numbers in its
    /// content (`<point name="A">(1,2)</point>`), with nothing that says
    /// whether it moves.
    pub(in crate::compile) fn dragged_from(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<[f64; 2]> {
        if ar.refs[p.index()].prop.is_some() {
            return None;
        }
        let (t, e) = self.static_target(ar, t, p)?;
        let (el, d) = (self.elem(t, e), self.dast);
        if el.component_type.tag() != "point"
            || el.node == NodeId::NONE
            || d.kind(el.node) != NodeKind::Element
            || d.attrs(el.node).any(|a| d.attr_name(a) != "name")
        {
            return None;
        }
        let mut said = (d.children(el.node).iter().copied())
            .filter(|&n| d.kind(n) != NodeKind::Text || !d.str(n).trim().is_empty());
        let (Some(n), None) = (said.next(), said.next()) else {
            return None;
        };
        if d.kind(n) != NodeKind::Text {
            return None;
        }
        let inner = d.str(n).trim().strip_prefix('(')?.strip_suffix(')')?;
        let (x, y) = inner.split_once(',')?;
        Some([x.trim().parse().ok()?, y.trim().parse().ok()?])
    }

    /// A literal index past the coordinates a point's DoenetML fixes
    /// (`$P.xs[3]` of `<point>(1,2)</point>`) names nothing in any state:
    /// an error where it is written (DIAGNOSTICS-2.7, #2989), and so does
    /// one by its name (`$P.z`, #2674).
    fn check_coord_index(&self, ar: &mut Arenas, t: TemplateId, p: RefId, m: NodeId) -> bool {
        let plan = &ar.refs[p.index()];
        // A literal index into `xs` is planned as that coordinate's place.
        let Some(RefProp {
            of,
            sel: PropSel::At(PropAt::Position(pi)),
        }) = plan.prop
        else {
            return false;
        };
        if !plan.entries.is_empty() {
            return false;
        }
        // A point of a list of points written as text (`$pl[2].xs[3]`):
        // the coordinates of the piece it picks.
        let item = match &plan.steps[..] {
            [Step::Elem(x), Step::Item(_, index)] => match index.constant_value() {
                Some(k) if k >= 1 => Some((*x, k as usize)),
                _ => return false,
            },
            // One of a list of points of different sizes.
            [Step::Elem(x), Step::Iter(index), Step::Elem(_)]
                if crate::components::values::over_value::is_over_value(
                    self.elem(self.template_up(t, plan.hops), *x).component_type,
                ) =>
            {
                match index.constant_value() {
                    Some(k) if k >= 1 => Some((*x, k as usize)),
                    _ => return false,
                }
            }
            steps if (steps.iter()).all(|s| matches!(s, Step::Elem(_) | Step::Iter(_))) => None,
            _ => return false,
        };
        let Some(xs) = RefProp::named(of, "xs").filter(|x| matches!(x.sel, PropSel::Parts { .. }))
        else {
            return false;
        };
        // The first coordinate is always there.
        let Some(j) = xs.sel.parts().iter().position(|&q| q as usize == pi) else {
            return false;
        };
        if j == 0 {
            return false;
        }
        if let Some((x, k)) = item {
            let rt = self.template_up(t, plan.hops);
            if let Some(n) = self.written_list_piece_dims(rt, x, k, &[])
                && j >= n
            {
                self.error_no_coordinate(ar, m, n, 1);
                return true;
            }
            // One written in it as a component (`$pl[1].z`).
            if let Some(n) = self.dims_written_at(ar, rt, x, k)
                && j >= n
            {
                self.error_no_coordinate(ar, m, n, 1);
                return true;
            }
            return false;
        }
        let Some((rt, re)) = self.target_in_iterations(ar, t, p) else {
            return false;
        };
        if self.elem(rt, re).component_type != of {
            return false;
        }
        // How many brackets hold an iteration's index (`$r[2].P.y`).
        let iterations = (ar.refs[p.index()].steps.iter())
            .filter(|s| matches!(s, Step::Iter(_)))
            .count();
        if let Some(n) = self.fixed_coordinates(ar, rt, re)
            && j >= n
        {
            self.error_no_coordinate(ar, m, n, iterations);
            return true;
        }
        false
    }

    /// The count of coordinates of entry `k`, 1 the first, of list `x` of
    /// template `t`, where the DoenetML fixes it and as many points and
    /// vectors are written before it and nothing else: as components,
    /// references to one (`$A`) and tuples. By what is written: a list of
    /// points of different sizes holds references to them, no longer the
    /// points.
    pub(super) fn dims_written_at(
        &self,
        ar: &Arenas,
        t: TemplateId,
        x: ElemId,
        k: usize,
    ) -> Option<usize> {
        let (row, d) = (self.elem(t, x), self.dast);
        if row.node == NodeId::NONE || (row.extend.is_some() && !row.cloned) {
            return None;
        }
        let elems = &self.outlined(t).elems;
        let is_point = |t: TemplateId, e: ElemId| {
            RefProp::named(self.elem(t, e).component_type, "xs")
                .is_some_and(|xs| xs.sel.is_list_parts())
        };
        let mut before = k - 1;
        for &c in d.children(row.node) {
            let (pt, e) = match d.kind(c) {
                NodeKind::Text => {
                    let text = d.str(c);
                    if text.trim().is_empty() {
                        continue;
                    }
                    // Apart from the tags and references beside it.
                    if !text.starts_with(char::is_whitespace) && c != d.children(row.node)[0] {
                        return None;
                    }
                    for piece in crate::components::values::list::split_pieces(text) {
                        let piece = piece.trim();
                        if piece.is_empty() {
                            continue;
                        }
                        let n = tuple_dims(piece)?;
                        if before == 0 {
                            return Some(n);
                        }
                        before -= 1;
                    }
                    continue;
                }
                NodeKind::Macro if d.macro_path(c).len() == 1 && !d.macro_has_index(c) => {
                    self.source_named(t, row.name_scope, c)?.1
                }
                _ => (
                    t,
                    ElemId::from_index(elems.iter().position(|el| el.node == c)?),
                ),
            };
            if !is_point(pt, e) {
                return None;
            }
            if before == 0 {
                return self.fixed_coordinates(ar, pt, e);
            }
            before -= 1;
        }
        None
    }

    /// The error at reference `m`, to a coordinate past the `dims` there
    /// are: by its index (`$P.xs[3]`), where more brackets are written than
    /// the `before` the names before it take, else by its name (`$P.z`,
    /// #2674), which then has no warning that the name is an old one.
    fn error_no_coordinate(&self, ar: &mut Arenas, m: NodeId, dims: usize, before: usize) {
        let written = self.dast.macro_written(m);
        if written.matches('[').count() > before {
            ar.error_at(m, &Error::IndexPastEnd(written));
        } else {
            ar.warnings
                .retain(|w| w.node != Some(m) || w.code != "cells-entry-name");
            ar.error_at(m, &Error::NoCoordinate { written, dims });
        }
    }

    /// The count of coordinates of element `e` of template `t`, a point or
    /// a vector, where the DoenetML fixes it: what it writes
    /// ([`Self::written_dims`]), a tuple with a reference to one number in
    /// it too (`($i, 2)`), or what one it only copies has.
    fn fixed_coordinates(&self, ar: &Arenas, t: TemplateId, e: ElemId) -> Option<usize> {
        let (mut t, mut e) = (t, e);
        // Along the chain of its extends.
        for _ in 0..64 {
            if let Some(n) = self.written_dims(t, e) {
                return Some(n);
            }
            let row = self.outlined(t).elems.get(e.index())?;
            let (d, node) = (self.dast, row.node);
            let gives = |a: &&str| node != NodeId::NONE && d.attr_peek(node, a).is_some();
            // Its coordinates in one attribute, none by its own (`xs="3 1"`).
            if node != NodeId::NONE
                && row.extend.is_none()
                && d.children(node).is_empty()
                && !["coords", "x", "y", "z", "copy"].iter().any(gives)
                && let Some(text) = d.attr_peek(node, "xs").and_then(|a| self.attr_text(a))
                && !text.contains(['(', '[', '{', '⟨'])
            {
                let n = crate::components::values::list::split_pieces(&text)
                    .iter()
                    .filter(|p| !p.trim().is_empty())
                    .count();
                return (n > 0).then_some(n);
            }
            if let Some(at) = self.point_iterated(t, e) {
                (t, e) = at;
                continue;
            }
            if [
                "coords",
                "xs",
                "x",
                "y",
                "z",
                "head",
                "tail",
                "displacement",
            ]
            .iter()
            .any(gives)
            {
                return None;
            }
            let children: &[NodeId] = match node {
                NodeId::NONE => &[],
                node => d.children(node),
            };
            if let Some(q) = row.extend {
                if !children.is_empty() {
                    return None;
                }
                (t, e) = self.target_in_iterations(ar, t, q)?;
                continue;
            }
            matches!(
                row.component_type.text_kind(),
                Some(crate::components::TextKind::Coords(..))
            )
            .then_some(())?;
            return self.tuple_of_numbers(t, children);
        }
        None
    }

    /// The one component each iteration of a repeat holds, where element
    /// `e` of template `t` is the value of an iteration of a repeat over
    /// that repeat's (`valueName="ev"` with `for="$r"`).
    fn point_iterated(&self, t: TemplateId, e: ElemId) -> Option<(TemplateId, ElemId)> {
        let d = self.dast;
        let item = &self.outlined(t).elems[e.index()];
        if !item.is_iteration_value() {
            return None;
        }
        let (pt, pe) = self.outlined(t).parent?;
        let over = &self.outlined(pt).elems[pe.index()];
        let a = d.attr_peek(over.attr_node(d, "for"), "for")?;
        let &[n] = d.attr_children(a) else {
            return None;
        };
        if !d.is_macro(n) || d.macro_path(n).len() != 1 || d.macro_has_index(n) {
            return None;
        }
        let (hops, r) = (self.lookup(pt, over.name_scope, d.macro_path(n)[0])).ok()??;
        let rt = self.template_up(pt, hops);
        let x = self.point_per_iteration(rt, r, item.component_type)?;
        let Body::Repeat { template } = self.outlined(rt).elems[r.index()].body else {
            return None;
        };
        Some((template, x))
    }

    /// The entries of the tuple `nodes` of template `t` write, text with no
    /// reference in it but to a number.
    fn tuple_of_numbers(&self, t: TemplateId, nodes: &[NodeId]) -> Option<usize> {
        let d = self.dast;
        let one_number = |n: NodeId| {
            let path = d.macro_path(n);
            path.len() == 1
                && !d.macro_has_index(n)
                && matches!(self.lookup(t, ROOT_SCOPE, path[0]), Ok(Some((hops, x)))
                if {
                    let row = &self.outlined(self.template_up(t, hops)).elems[x.index()];
                    row.component_type.plays(Role::Index) && matches!(row.body, Body::Plain)
                })
        };
        let read = |&n: &NodeId| match d.kind(n) {
            NodeKind::Text => true,
            NodeKind::Macro => one_number(n),
            _ => false,
        };
        if nodes.is_empty() || !nodes.iter().all(read) {
            return None;
        }
        let mt = self.math_text(nodes).ok()?;
        expr::tuple_entries(mt.tokens()).map(|e| e.len())
    }

    /// The width of the next entry after `entries` an author's index names
    /// inside the value math `e` of template `t` holds: a scalar has none
    /// (NAMES-1.3, #3816), but the value of a `<mathInput list>` holding
    /// one is that one, its first entry.
    fn width_inside(&self, ar: &Arenas, t: TemplateId, e: ElemId, entries: &[EntryIndex]) -> u8 {
        let ty = self.elem(t, e).component_type;
        if entries.is_empty()
            && crate::components::inputs::math_input::list_attr_makes_a_list(ty)
            && !self.holds_one_entry(ar, t, e)
        {
            EntryIndex::ITEM
        } else {
            EntryIndex::INSIDE
        }
    }

    /// The most entries an item of value list `e` of template `t` is
    /// written with; none where the first isn't written with its entries.
    pub(in crate::compile) fn most_written_entries(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<usize> {
        (1..)
            .map_while(|k| self.written_item_entries(ar, t, e, k, &[]))
            .max()
    }

    /// How many entries item `k` (from 1) of value list `e` of template
    /// `t`, or the entry `inside` names in it, is written with: a piece of
    /// its text, or a component written in it. Of a sort or a shuffle, whose
    /// order the run decides, the most any of its items is written with.
    /// None where one that may be the item isn't written with its entries.
    fn written_item_entries(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        k: usize,
        inside: &[usize],
    ) -> Option<usize> {
        let ordered = self.elem(t, e).component_type.reads_literals_as_math();
        if !ordered && let Some(n) = self.written_list_piece_dims(t, e, k, inside) {
            return Some(n);
        }
        let ty = self.outlined(t).elems[e.index()].component_type;
        if ty.default_sel() != Some(PropSel::At(PropAt::List))
            || ty.list_width() != 1
            || self.outlined(t).elems[e.index()].extend.is_some()
        {
            return None;
        }
        // A sort of plain words alone: whichever is there has none (#2674).
        let row = &self.outlined(t).elems[e.index()];
        if ordered
            && inside.is_empty()
            && row.node != NodeId::NONE
            && self.written_text_only(row)
            && (self.dast.children(row.node).iter()).all(|&c| {
                self.dast
                    .str(c)
                    .chars()
                    .all(|c| c.is_alphanumeric() || c.is_whitespace())
            })
        {
            return Some(0);
        }
        let mut items = Vec::new();
        let whole = self.entries_within(t, e, 0, &mut items);
        let of = |item: &WrittenEntry| match *item {
            // A number has none.
            WrittenEntry::Component(x)
                if inside.is_empty()
                    && crate::components::PropType::Is(self.elem(t, x).component_type)
                        .value_kind()
                        == Some(ValueKind::Number) =>
            {
                Some(0)
            }
            WrittenEntry::Component(x) => self.written_entries_at(ar, t, x, inside),
            WrittenEntry::TextOf(_) => None,
        };
        if !ordered {
            return of(items.get(k.checked_sub(1)?)?);
        }
        if !whole {
            return None;
        }
        let counts = items.iter().map(of).collect::<Option<Vec<usize>>>()?;
        counts.into_iter().max()
    }

    /// How many entries entry `k` (from 1) of list `e` of template `t`, or
    /// the entry `inside` names in it, is written with: a list of points or of math whose content is its own
    /// text alone, its piece `k` a parenthesized tuple of no brackets
    /// inside (`(1,2)`). `None` for any other.
    fn written_list_piece_dims(
        &self,
        t: TemplateId,
        e: ElemId,
        k: usize,
        inside: &[usize],
    ) -> Option<usize> {
        use crate::components::EntryKind;
        let row = self.elem(t, e);
        let (d, node) = (self.dast, row.node);
        if node == NodeId::NONE
            || row.extend.is_some()
            || !matches!(
                row.component_type.list_entry(),
                Some(EntryKind::Point | EntryKind::Math)
            )
            || d.attr_peek(node, "copy").is_some()
        {
            return None;
        }
        let children = d.children(node);
        if children.iter().any(|&c| d.kind(c) != NodeKind::Text) {
            return None;
        }
        let text: String = children.iter().map(|&c| d.str(c)).collect();
        let pieces = crate::components::values::list::split_pieces(&text);
        let brackets = [
            '(', ')', '[', ']', '{', '}', '⟨', '⟩', '<', '>', '|', ',', '$', '\\',
        ];
        let scalar = |piece: &str| !piece.trim().is_empty() && !piece.contains(brackets);
        let piece = pieces.get(k.checked_sub(1)?)?.trim();
        // One number or symbol has no entries (`$ml[2][1]` of `(1,2) c`,
        // NAMES-1.3, #3816), nor has an entry of a tuple of them.
        if row.component_type.list_entry() == Some(EntryKind::Math)
            && inside.is_empty()
            && scalar(piece)
        {
            return Some(0);
        }
        let inner = piece.strip_prefix('(')?.strip_suffix(')')?;
        if inner.contains(['(', ')', '[', ']', '{', '}', '$']) {
            return None;
        }
        match *inside {
            [] => Some(inner.split(',').count()),
            [j] => inner
                .split(',')
                .nth(j.checked_sub(1)?)
                .is_some_and(scalar)
                .then_some(0),
            _ => None,
        }
    }

    /// A literal index past the points a shape's DoenetML fixes
    /// (`$pg.vertices[4]` of a polygon of three written vertices, or
    /// `$l.points[3]` of a line's two) names nothing in any state: an
    /// error where it is written (DIAGNOSTICS-2.7, #3075).
    /// A literal index past the two coordinates of a point of a shape's
    /// points or vertices (`$l.points[1][3]`, `$pg.vertices[1].xs[3]`),
    /// each two cells wide (ADR 0041), names nothing in any state: an
    /// error where it is written (DIAGNOSTICS-2.7, #3075), by its name
    /// (`$l.points[1].z`, #2674) too.
    fn check_shape_point_coord(&self, ar: &mut Arenas, t: TemplateId, p: RefId, m: NodeId) -> bool {
        let plan = &ar.refs[p.index()];
        let (Some(rp), [entry]) = (plan.prop, &plan.entries[..]) else {
            return false;
        };
        // Its latex or its text after it (`.xs[3].latex`) too.
        if !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return false;
        }
        // One point of a table's points (`$l.points[1]`) or of the type's
        // given list (`$pg.vertices[1]`), where its DoenetML writes every
        // point of two coordinates: one may have three (`vertices="$F
        // (1,2,3)"`).
        let shape_point = match rp.sel {
            PropSel::Parts {
                len: 2,
                list: false,
                ..
            } => rp
                .of
                .list()
                .is_some_and(|l| matches!(l.points, crate::components::ListPoints::Table(_))),
            PropSel::At(PropAt::Item(_)) => rp.of.list_width() == 2,
            _ => false,
        };
        let rt = self.template_up(t, plan.hops);
        let point = shape_point
            && matches!(plan.steps.last(), Some(&Step::Elem(e))
                if self.elem(rt, e).component_type == rp.of
                    && self.written_given_dims(rt, e) == Some(2));
        // By an index after the point's or after its `xs`, or by its name.
        if point && entry.index.constant_value().is_some_and(|k| k > 2) {
            self.error_no_coordinate(ar, m, 2, 1);
            return true;
        }
        false
    }

    fn check_point_index(&self, ar: &mut Arenas, t: TemplateId, p: RefId, m: NodeId) -> bool {
        let plan = &ar.refs[p.index()];
        let Some(rp) = plan.prop else {
            return false;
        };
        if !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return false;
        }
        // The entry the index names: an item of the type's list
        // (`vertices[4]`), or the first entry into a list of the table's
        // points (`points[3]`).
        let k = match rp.sel {
            PropSel::At(PropAt::Item(k) | PropAt::Coord(k, _)) if plan.entries.is_empty() => k,
            PropSel::Parts { .. } => match plan.entries.first() {
                Some(x) if table_points(rp, x.width.into()).is_some() => {
                    match x.index.constant_value() {
                        Some(k) if k >= 1 => k as usize,
                        _ => return false,
                    }
                }
                _ => return false,
            },
            _ => return false,
        };
        // The element the names end at (the steps are all elements).
        let Some(&Step::Elem(re)) = plan.steps.last() else {
            return false;
        };
        let rt = self.template_up(t, plan.hops);
        if self.elem(rt, re).component_type != rp.of {
            return false;
        }
        let fixed = match rp.sel {
            PropSel::Parts { .. } => table_points(rp, 2),
            _ => self.written_points(rt, re),
        };
        if fixed.is_some_and(|n| k > n) {
            let written = self.dast.macro_written(m);
            if written.contains('[') {
                ar.error_at(m, &Error::IndexPastEnd(written));
                return true;
            }
        }
        false
    }

    /// The count of points element `e` of template `t` holds as its
    /// DoenetML fixes them: the literal points of the attribute that gives
    /// them, up to its type's most; `None` when the source doesn't fix it
    /// (a reference among them, an extend), or the type makes points of
    /// its own (a triangle's defaults, a rectangle's corners).
    /// The coordinates every point written in the attribute that gives
    /// shape `e` of template `t` its points has, each a literal tuple
    /// (`vertices="(1,2) (3,4)"`): None where any is not, or they differ.
    fn written_given_dims(&self, t: TemplateId, e: ElemId) -> Option<usize> {
        let el = self.elem(t, e);
        let (d, node) = (self.dast, el.node);
        if node == NodeId::NONE
            || ["extend", "copy"]
                .iter()
                .any(|a| d.attr_peek(node, a).is_some())
        {
            return None;
        }
        // The attribute that gives the points, else, of a shape whose
        // points are its table's (a line's), every attribute written: none
        // a reference, which may be a point of three.
        let given = el.component_type.given_from();
        let attrs: Vec<_> = match given {
            Some((attribute, _)) => vec![d.attr_peek(node, attribute.name())?],
            None => d.attrs(node).collect(),
        };
        let mut text = String::new();
        for a in attrs {
            let nodes = d.attr_children(a);
            if nodes.iter().any(|&c| d.kind(c) != NodeKind::Text) {
                return None;
            }
            let written: String = nodes.iter().map(|&c| d.str(c)).collect();
            if written.contains('(') || given.is_some() {
                text.push_str(&written);
                text.push(' ');
            }
        }
        let (mut depth, mut dims, mut entries) = (0i32, None, 1usize);
        for c in text.chars() {
            match c {
                '(' => depth += 1,
                ')' if depth == 1 => {
                    depth = 0;
                    if dims.is_some_and(|n| n != entries) {
                        return None;
                    }
                    dims = Some(entries);
                    entries = 1;
                }
                ')' => depth -= 1,
                ',' if depth == 1 => entries += 1,
                c if depth == 0 && !c.is_whitespace() => return None,
                '$' | '[' | '{' => return None,
                _ => {}
            }
        }
        (depth == 0).then_some(dims).flatten()
    }

    fn written_points(&self, t: TemplateId, e: ElemId) -> Option<usize> {
        let el = self.elem(t, e);
        let (d, node) = (self.dast, el.node);
        if !["polygon", "polyline", "circle"].contains(&el.component_type.tag())
            || node == NodeId::NONE
            || ["extend", "copy"]
                .iter()
                .any(|a| d.attr_peek(node, a).is_some())
        {
            return None;
        }
        let (attribute, max) = el.component_type.given_from()?;
        let a = d.attr_peek(node, attribute.name())?;
        let nodes = d.attr_children(a);
        if nodes.is_empty() || nodes.iter().any(|&c| d.kind(c) != NodeKind::Text) {
            return None;
        }
        // A vertex may be written as a symbol (`(1,2) A (5,6)`), which the
        // count of parentheses misses: only points in parentheses count.
        let mut depth = 0i32;
        for c in nodes.iter().flat_map(|&c| d.str(c).chars()) {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                c if depth == 0 && !c.is_whitespace() && c != ',' => return None,
                _ => {}
            }
        }
        let n = self.count_points_in_attr(node, attribute.name()).ok()?;
        Some(max.map_or(n, |max| n.min(max)))
    }

    fn check_grid_address(&self, ar: &mut Arenas, t: TemplateId, p: RefId, m: NodeId) {
        use crate::components::containers::spreadsheet::placement::Sheet;
        let plan = &ar.refs[p.index()];
        let rt = self.template_up(t, plan.hops);
        // The spreadsheet, then its grid, a row, an item and a column;
        // only elements before them, so the sheet is in template `rt`.
        let lead = plan
            .steps
            .iter()
            .take_while(|s| matches!(s, Step::Elem(_)))
            .count();
        let found = plan.steps[lead.saturating_sub(2)..]
            .windows(4)
            .take(1)
            .find_map(|w| match w {
                [
                    Step::Elem(sheet),
                    Step::Elem(grid),
                    Step::Iter(r),
                    Step::Elem(_),
                ] => {
                    let els = &self.outlined(rt).elems;
                    let ty = els.get(sheet.index())?.component_type;
                    (Sheet::of(ty)?.grid == els.get(grid.index())?.component_type)
                        .then(|| (*sheet, r.constant_value()))
                }
                _ => None,
            });
        let Some((sheet, Some(r))) = found else {
            return;
        };
        let col = plan.steps.iter().rev().find_map(|s| match s {
            Step::Iter(c) => Some(c.constant_value()),
            _ => None,
        });
        if let Some(Some(c)) = col {
            self.past_grid_edge(ar, rt, sheet, m, r, c);
        }
    }

    /// The places a reference that ends at a spreadsheet's grid names (a
    /// whole row, column, range or grid, planned where a copy reads it as
    /// cells, `Arenas::whole_grid`): the part they make and their places,
    /// row by row, each a row and column from 1. None for a reference to
    /// anything else. A row, column or grid needs the grid's size, which
    /// only a spreadsheet whose DoenetML fixes it gives (a literal least
    /// size, cells every build places alike); for another it is refused.
    pub(in crate::compile) fn grid_lines(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<Result<GridLines>> {
        use crate::components::containers::spreadsheet::placement::{Part, is_grid};
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || plan.node == NodeId::NONE {
            return None;
        }
        // A row or column an index names ends at that index (#3367).
        let (grid, at) = match plan.steps[..] {
            [.., Step::Elem(grid), Step::Iter(ref ix)] => (grid, Some(ix.clone())),
            [.., Step::Elem(grid)] => (grid, None),
            _ => return None,
        };
        let rt = self.template_up(t, plan.hops);
        let els = &self.outlined(rt).elems;
        if !els
            .get(grid.index())
            .is_some_and(|g| is_grid(g.component_type))
        {
            return None;
        }
        let &name = self.dast.macro_path(plan.node).last()?;
        let name = self.dast.strings.get(name).trim();
        let (address, read_as) = GridAddress::of(name)
            .map(|a| (a, None))
            .or_else(|| GridAddress::read_as(name).map(|(a, r)| (a, Some(r))))?;
        let evaluated = read_as == Some(ReadAs::Evaluated);
        let display = self.dast.macro_display(plan.node);
        let span = |a: i64, b: i64| a.min(b)..=a.max(b);
        let size = || -> Result<(i64, i64)> {
            let sheet = els
                .iter()
                .position(|el| {
                    el.children
                        .iter()
                        .any(|c| matches!(*c, Child::Elem(k) if k == grid))
                })
                .map(ElemId::from_index);
            sheet.and_then(|s| self.fixed_size(rt, s)).ok_or_else(|| {
                Error::Unsupported(format!(
                    "'${display}': a whole row, column or grid of a spreadsheet whose size a build decides"
                ))
            })
        };
        let lines = (|| -> Result<GridLines> {
            Ok(match address {
                _ if at.is_some()
                    && !matches!(address, GridAddress::Rows | GridAddress::Columns) =>
                {
                    return Err(Error::Internal(
                        "an index ends only a grid's rows or columns".into(),
                    ));
                }
                GridAddress::Range((r1, c1), (r2, c2)) => GridLines {
                    part: Part::Block,
                    lines: span(r1, r2)
                        .map(|r| span(c1, c2).map(|c| (r, c)).collect())
                        .collect(),
                    at: None,
                    evaluated,
                },
                GridAddress::Row(r) => GridLines {
                    part: Part::Row,
                    lines: vec![(1..=size()?.1).map(|c| (r, c)).collect()],
                    at: None,
                    evaluated,
                },
                GridAddress::Column(c) => GridLines {
                    part: Part::Column,
                    lines: (1..=size()?.0).map(|r| vec![(r, c)]).collect(),
                    at: None,
                    evaluated,
                },
                GridAddress::Rows if at.is_some() => GridLines {
                    part: Part::Row,
                    lines: vec![(1..=size()?.1).map(|c| (0, c)).collect()],
                    at: at.clone(),
                    evaluated,
                },
                GridAddress::Columns if at.is_some() => GridLines {
                    part: Part::Column,
                    lines: (1..=size()?.0).map(|r| vec![(r, 0)]).collect(),
                    at: at.clone(),
                    evaluated,
                },
                GridAddress::Rows | GridAddress::Columns => {
                    let (rows, cols) = size()?;
                    GridLines {
                        part: Part::Block,
                        lines: (1..=rows)
                            .map(|r| (1..=cols).map(|c| (r, c)).collect())
                            .collect(),
                        at: None,
                        evaluated,
                    }
                }
                GridAddress::Cell(..) => {
                    return Err(Error::Internal("a place is not a whole grid".into()));
                }
            })
        })();
        Some(lines)
    }

    /// The places a reference to a spreadsheet's whole grid, row, column
    /// or range read as points names (`$s.pointsInCells`, planned where a
    /// list extends it, `Arenas::whole_points`): a reference to each
    /// place's point, row by row (by column for `pointsInColumns`), a
    /// blank where it holds none (#5253). One place's is that place's.
    /// None for a reference to anything else. With them, for the places of
    /// a row or column an index a value gives names, how many it has.
    pub(in crate::compile) fn grid_point_refs(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<Result<(Vec<RefId>, Option<RefId>)>> {
        use crate::components::containers::spreadsheet::placement::Part;
        let plan = ar.refs[p.index()].clone();
        let &name = self.dast.macro_path(plan.node).last()?;
        let (address, _) = GridAddress::read_as(self.dast.strings.get(name).trim())
            .filter(|&(_, r)| r == ReadAs::Point)?;
        // One place (`$s.pointsInCellA2`, `$s.pointsInRow1[$n]`): its point.
        if (plan.prop.as_ref()).is_some_and(|prop| prop.name() == "point") {
            return Some(Ok((vec![p], None)));
        }
        let lines = match self.grid_lines(ar, t, p)? {
            Ok(lines) => lines,
            Err(error) => return Some(Err(error)),
        };
        // A row or column an index names ends at that index (#2970).
        let mut plan = plan;
        if lines.at.is_some() {
            plan.steps.pop();
        }
        let Some(&Step::Elem(grid)) = plan.steps.last() else {
            return None;
        };
        let rt = self.template_up(t, plan.hops);
        let item = ElemId::from_index(0);
        let Body::Repeat { template: rows } = self.outlined(rt).elems[grid.index()].body else {
            return None;
        };
        let Body::Repeat { template: cols } = self.outlined(rows).elems[item.index()].body else {
            return None;
        };
        let place_ty = self.outlined(cols).elems[item.index()].component_type;
        let point = RefProp::named(place_ty, "point")?;
        // Row by row, or by column for `pointsInColumns`, as the current
        // core groups them.
        let (at, part) = (lines.at, lines.part);
        let mut places: Vec<(i64, i64)> = lines.lines.into_iter().flatten().collect();
        if matches!(address, GridAddress::Columns) {
            places.order_by_key(|&(r, c)| (c, r));
        }
        let mut one = |(r, c): (i64, i64), prop: RefProp| {
            let (row, col) = match (&at, part) {
                (Some(ix), Part::Row) => (ix.clone(), IndexPlan::constant(c)),
                (Some(ix), _) => (IndexPlan::constant(r), ix.clone()),
                (None, _) => (IndexPlan::constant(r), IndexPlan::constant(c)),
            };
            let mut one = plan.clone();
            one.steps.extend([
                Step::Iter(row),
                Step::Elem(item),
                Step::Iter(col),
                Step::Elem(item),
            ]);
            one.prop = Some(prop);
            ar.push_ref(one)
        };
        let length = match (&at, places.first()) {
            (Some(ix), Some(&first)) if ix.constant_value().is_none() => {
                let name = match part {
                    Part::Row => "rowLength",
                    _ => "columnLength",
                };
                Some(one(
                    first,
                    RefProp::of(
                        place_ty,
                        PropSel::At(PropAt::Position(place_ty.prop_index(name)?)),
                    ),
                ))
            }
            _ => None,
        };
        let refs = places.into_iter().map(|at| one(at, point)).collect();
        Some(Ok((refs, length)))
    }

    /// The rows and columns of spreadsheet `e` of template `t` when its
    /// DoenetML fixes them: its literal least size, or more to hold cells
    /// every build places alike. None where a value or a build decides.
    fn fixed_size(&self, t: TemplateId, e: ElemId) -> Option<(i64, i64)> {
        use crate::components::containers::spreadsheet::placement;
        let el = &self.outlined(t).elems[e.index()];
        if el.extend.is_some() || el.node == NodeId::NONE {
            return None;
        }
        let tree = OutlinePlaces {
            rd: self,
            t,
            unknown: std::cell::Cell::new(false),
            going: std::cell::Cell::new(false),
            refs: &[],
        };
        let placed = placement::place(&tree, e);
        if tree.unknown.get() || tree.going.get() || placed.looked_through {
            return None;
        }
        let least = |name: &str| -> Option<i64> {
            let Some(text) = placement::written_attr(self.dast, el.node, name) else {
                return Some(4);
            };
            if self
                .dast
                .attr_peek(el.node, name)
                .is_some_and(|a| self.attr_text(a).is_none())
            {
                return None;
            }
            Some(match text.trim().parse::<f64>() {
                Ok(n) if n.is_finite() && (n + 0.5).floor() >= 0.0 => (n + 0.5).floor() as i64,
                _ => 4,
            })
        };
        Some((
            least("minNumRows")?.max(placed.rows),
            least("minNumColumns")?.max(placed.cols),
        ))
    }

    /// At reference `m`, to the place at row `r` and column `c` (from 1)
    /// of spreadsheet `e` of template `t`: an error when it is past an
    /// edge the DoenetML fixes, a literal least size and cells every build
    /// places alike; an info when it is past the cells' reach and a value
    /// decides the least size, for while it is past (DIAGNOSTICS-2.7,
    /// DIAGNOSTICS-2.2). Nothing where a build decides where cells land.
    fn past_grid_edge(&self, ar: &mut Arenas, t: TemplateId, e: ElemId, m: NodeId, r: i64, c: i64) {
        use crate::components::containers::spreadsheet::placement;
        let el = &self.outlined(t).elems[e.index()];
        if el.extend.is_some() || el.node == NodeId::NONE || r < 1 || c < 1 {
            return;
        }
        let tree = OutlinePlaces {
            rd: self,
            t,
            unknown: std::cell::Cell::new(false),
            going: std::cell::Cell::new(false),
            refs: &ar.refs,
        };
        let placed = placement::place(&tree, e);
        if tree.unknown.get() || placed.looked_through {
            return;
        }
        // Past the rest, a place is named only while the row or column an
        // index names is there (#3367).
        let going = tree.going.get();
        // A least size: its literal number, rounded a half up, the default
        // when below 0 or not a number; None when a value decides it.
        let least = |name: &str| -> Option<i64> {
            let Some(text) = placement::written_attr(self.dast, el.node, name) else {
                return Some(4);
            };
            let has_ref = self
                .dast
                .attr_peek(el.node, name)
                .is_some_and(|a| self.attr_text(a).is_none());
            if has_ref {
                return None;
            }
            Some(match text.trim().parse::<f64>() {
                Ok(n) if n.is_finite() && (n + 0.5).floor() >= 0.0 => (n + 0.5).floor() as i64,
                _ => 4,
            })
        };
        let (min_rows, min_cols) = (least("minNumRows"), least("minNumColumns"));
        let past = |min: Option<i64>, reach: i64, k: i64| match min {
            Some(min) => (k > min.max(reach)).then_some(!going),
            None => (k > reach).then_some(false),
        };
        let (pr, pc) = (
            past(min_rows, placed.rows, r),
            past(min_cols, placed.cols, c),
        );
        let written = self.dast.macro_written(m);
        if pr == Some(true) || pc == Some(true) {
            ar.error_at(m, &Error::IndexPastEnd(written));
        } else if pr.is_some() || pc.is_some() {
            let message = if going {
                format!(
                    "'${written}' names nothing while the row or column an index gives in the spreadsheet isn't there: it shows a blank then"
                )
            } else {
                format!(
                    "'${written}' names nothing while the spreadsheet is smaller, and its size is read from a value: it shows a blank then"
                )
            };
            // Marked as an index a reader enters is (#3367).
            let at = if going { self.extend_mark(m) } else { m };
            ar.warn(at, "doenet-i0054", &message);
        }
    }
}

impl GridAddress {
    /// The address `name` spells after `evaluated` (`evaluatedCellB1`,
    /// `evaluatedRows`), a place once its formula is computed (#2970); a
    /// whole row, column or range is no evaluated cell yet.
    /// And after `pointsIn` (`pointsInCellA1`), a place read as a point.
    fn read_as(name: &str) -> Option<(GridAddress, ReadAs)> {
        for (prefix, read_as) in [
            ("evaluated", ReadAs::Evaluated),
            ("pointsIn", ReadAs::Point),
        ] {
            let n = prefix.len();
            if let Some(rest) = name
                .get(n..)
                .filter(|_| name[..n].eq_ignore_ascii_case(prefix))
            {
                return GridAddress::of(rest).map(|a| (a, read_as));
            }
        }
        None
    }

    /// The address `name` spells, in any case; none for any other name.
    fn of(name: &str) -> Option<GridAddress> {
        let lower = name.to_ascii_lowercase();
        match lower.as_str() {
            "cells" | "rows" => return Some(GridAddress::Rows),
            "columns" => return Some(GridAddress::Columns),
            _ => {}
        }
        if let Some(rest) = lower.strip_prefix("column") {
            return line_index(rest).map(GridAddress::Column);
        }
        if let Some(rest) = lower.strip_prefix("range") {
            let (a, rest) = cell_address(rest)?;
            let (b, rest) = cell_address(rest)?;
            return rest.is_empty().then_some(GridAddress::Range(a, b));
        }
        if let Some(rest) = lower.strip_prefix("row") {
            return line_index(rest).map(GridAddress::Row);
        }
        let rest = lower.strip_prefix("cell")?;
        let split = rest.find(|ch: char| ch.is_ascii_digit())?;
        let (letters, digits) = rest.split_at(split);
        if letters.is_empty() || !letters.chars().all(|ch| ch.is_ascii_alphabetic()) {
            return None;
        }
        let row = digits.parse::<i64>().ok().filter(|&r| r >= 1)?;
        Some(GridAddress::Cell(row, letters_index(letters)?))
    }

    /// The row and column, from the indices written after it; none for
    /// a whole row, column or grid.
    fn place(self, indices: Vec<IndexPlan>) -> Option<(IndexPlan, IndexPlan)> {
        let mut ix = indices.into_iter();
        let (row, col) = match self {
            GridAddress::Cell(r, c) => (IndexPlan::constant(r), IndexPlan::constant(c)),
            GridAddress::Rows => {
                let r = ix.next()?;
                (r, ix.next()?)
            }
            GridAddress::Columns => {
                let c = ix.next()?;
                (ix.next()?, c)
            }
            GridAddress::Row(r) => (IndexPlan::constant(r), ix.next()?),
            GridAddress::Column(c) => (ix.next()?, IndexPlan::constant(c)),
            GridAddress::Range(..) => return None,
        };
        // An index past the two is no place.
        ix.next().is_none().then_some((row, col))
    }
}

/// Whether an index at the end of macro `m` is given by a value (`[$n]`).
fn index_from_a_value(d: &Dast, m: NodeId) -> bool {
    (d.macro_parts(m).last()).is_some_and(|p| {
        (d.part_indices(p)).any(|ix| ix.iter().any(|&c| d.kind(c) != NodeKind::Text))
    })
}

/// Whether macro `m` ends at a name for cells of a spreadsheet, as its
/// formulas are written or computed: a whole row, column, range or grid
/// (`$s.rangeB2C3`, `$s.row2`, `$s.cells`, `$s.evaluatedRow1`) or one place
/// ([`names_grid_place`]), which another spreadsheet holds as cells.
pub(in crate::compile) fn names_grid_cells(d: &Dast, m: NodeId) -> bool {
    grid_name(d, m).is_some_and(|(written, indices)| written <= indices)
}

/// Whether it ends at a name for one of them (`$s.cellB3`,
/// `$s.evaluatedCells[1][$n]`).
pub(in crate::compile) fn names_grid_place(d: &Dast, m: NodeId) -> bool {
    let ranged = |&n: &StrId| {
        let name = d.strings.get(n).trim().to_ascii_lowercase();
        name.trim_start_matches("evaluated").starts_with("range")
    };
    !d.macro_path(m).last().is_some_and(ranged)
        && grid_name(d, m).is_some_and(|(written, indices)| written == indices)
}

/// The indices written after such a name, all at the end of macro `m`, and
/// how many of them name one place. One alone after the grid's name is a
/// row or column an index names (`$s.rows[$n]`, #3367).
fn grid_name(d: &Dast, m: NodeId) -> Option<(usize, usize)> {
    let name = d.strings.get(*d.macro_path(m).last()?).trim();
    let address = GridAddress::of(name).or_else(|| {
        GridAddress::read_as(name)
            .filter(|&(_, r)| r == ReadAs::Evaluated)
            .map(|(a, _)| a)
    })?;
    let mut parts = d.macro_parts(m).rev();
    let written = parts.next().map_or(0, |p| d.part_indices(p).count());
    (d.macro_path(m).len() > 1 && parts.all(|p| d.part_indices(p).next().is_none())).then_some((
        written,
        match address {
            GridAddress::Cell(..) | GridAddress::Range(..) => 0,
            GridAddress::Row(_) | GridAddress::Column(_) => 1,
            GridAddress::Rows | GridAddress::Columns => 2,
        },
    ))
}

/// A place's letters and digits at the start of `rest` (`B2` of
/// `B2C3`): its row and column, and what follows.
fn cell_address(rest: &str) -> Option<((i64, i64), &str)> {
    let digits_at = rest.find(|ch: char| ch.is_ascii_digit())?;
    let (letters, more) = rest.split_at(digits_at);
    let end = more
        .find(|ch: char| !ch.is_ascii_digit())
        .unwrap_or(more.len());
    let (digits, after) = more.split_at(end);
    let row = digits.parse::<i64>().ok().filter(|&r| r >= 1)?;
    Some(((row, letters_index(letters)?), after))
}

/// A row or column's number after `row` or `column`: digits, or column
/// letters; none for anything else.
fn line_index(rest: &str) -> Option<i64> {
    if rest.is_empty() {
        return None;
    }
    if rest.chars().all(|ch| ch.is_ascii_digit()) {
        return rest.parse::<i64>().ok().filter(|&k| k >= 1);
    }
    letters_index(rest)
}

/// Column letters as a number from 1 (`a` 1, `aa` 27).
fn letters_index(letters: &str) -> Option<i64> {
    if letters.is_empty()
        || letters.len() > 4
        || !letters.chars().all(|ch| ch.is_ascii_alphabetic())
    {
        return None;
    }
    Some(letters.bytes().fold(0i64, |n, b| {
        n * 26 + i64::from(b.to_ascii_lowercase() - b'a' + 1)
    }))
}

/// The coordinate a name after an index into points names: `x` the
/// first, `y` the second (`x1`, `x2` alike).
fn point_coord(name: &str) -> Option<i64> {
    match name.trim().to_ascii_lowercase().as_str() {
        "x" | "x1" => Some(1),
        "y" | "x2" => Some(2),
        _ => None,
    }
}

/// The property a component of type `ty` is indexed through, where an
/// index written on it names nothing (`doenet-w0182`): a spreadsheet's
/// `cells`, a solver's `solutions`.
fn index_through(ty: ComponentType) -> Option<&'static str> {
    if crate::components::containers::spreadsheet::placement::Sheet::of(ty).is_some() {
        return Some("cells");
    }
    (ty.prop_index("solutions").is_some()).then_some("solutions")
}

/// How many points the list `rp` names has, when they are its type's
/// table props (a line's `points`, two): the parts of them all, read an
/// entry `width` wide.
fn table_points(rp: RefProp, width: usize) -> Option<usize> {
    let crate::components::ListPoints::Table(points) = rp.of.list()?.points else {
        return None;
    };
    let PropSel::Parts { len, list, .. } = rp.sel else {
        return None;
    };
    (!list && width == 2 && len as usize == 2 * points.len()).then_some(points.len())
}

/// The type of the row a list of points holds for an entry
/// (`Step::Item(Collection::ListPoints, _)`, ADR 0041, decision 4): a
/// vector for a list of vectors, as the build makes it, else a point.
pub(in crate::compile) fn list_row_type(
    list: crate::components::ComponentType,
) -> crate::components::ComponentType {
    list.points_row_type()
        .unwrap_or_else(|| Role::ListPoint.ty())
}

/// Whether index `a`, read `up` templates below a place, and `b`, read
/// `down` below it, are one: the same terms, of cells the same path from
/// there reads.
pub(in crate::compile) fn same_index(
    ar: &Arenas,
    a: &IndexPlan,
    up: u32,
    b: &IndexPlan,
    down: u32,
) -> bool {
    let level = |k: u32, below: u32| k.checked_sub(below);
    let cell = |p: RefId, q: RefId| {
        let (p, q) = (&ar.refs[p.index()], &ar.refs[q.index()]);
        level(p.hops, up).is_some()
            && level(p.hops, up) == level(q.hops, down)
            && p.steps == q.steps
            && p.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            && p.prop == q.prop
            && p.entries.is_empty()
            && q.entries.is_empty()
            && p.then.is_none()
            && q.then.is_none()
    };
    a.terms.len() == b.terms.len()
        && a.terms.iter().zip(&b.terms).all(|(x, y)| match (x, y) {
            (IndexTerm::Const(x), IndexTerm::Const(y)) => x == y,
            (IndexTerm::Iter(x), IndexTerm::Iter(y)) => {
                level(*x, up).is_some() && level(*x, up) == level(*y, down)
            }
            (IndexTerm::Holding(p), IndexTerm::Holding(q)) => {
                (p.skip, p.each) == (q.skip, q.each)
                    && level(p.hops, up).is_some()
                    && level(p.hops, up) == level(q.hops, down)
            }
            (IndexTerm::Cell(p, n), IndexTerm::Cell(q, o)) => n == o && cell(*p, *q),
            _ => false,
        })
}

/// A choice's label, why a branch of it lacks a name, and the values that
/// fill the code's message, but the reference.
type LacksName = (String, String, Vec<(&'static str, String)>);

/// Step `s`, read from `by` template levels further down than it was
/// planned from: each index cell's reference with `by` more hops.
fn shift_cells(ar: &mut Arenas, s: &Step, by: u32) -> Step {
    if by == 0 {
        return s.clone();
    }
    let mut shift = |ix: &IndexPlan| IndexPlan {
        terms: ix
            .terms
            .iter()
            .map(|t| match *t {
                IndexTerm::Cell(c, neg) => {
                    let mut plan = ar.refs[c.index()].clone();
                    plan.hops += by;
                    IndexTerm::Cell(ar.push_ref(plan), neg)
                }
                ref other => other.clone(),
            })
            .collect(),
    };
    match s {
        Step::Iter(ix) => Step::Iter(shift(ix)),
        Step::Item(c, ix) => Step::Item(*c, shift(ix)),
        other => other.clone(),
    }
}

/// Whether node `m` is written inside element `node`: among its children
/// or its attributes' contents, at any depth.
fn written_within(d: &crate::dast::Dast, node: NodeId, m: NodeId) -> bool {
    let mut inside = d.children(node).to_vec();
    inside.extend(
        d.attrs(node)
            .flat_map(|a| d.attr_children(a).iter().copied()),
    );
    while let Some(n) = inside.pop() {
        if n == m {
            return true;
        }
        if d.kind(n) == NodeKind::Element {
            inside.extend(d.children(n));
            inside.extend(d.attrs(n).flat_map(|a| d.attr_children(a).iter().copied()));
        }
    }
    false
}

/// Whether `name` is a prop a reference to a `ty` reads but for its case: not
/// as the prop is named, nor as the language spells it where that is another
/// name of it (a regular polygon's `circumRadius`).
fn in_another_case(ty: ComponentType, name: &str) -> bool {
    // What a collect names so is an item's.
    !ty.gathers_components()
        && item_spelling(ty, name).is_some_and(|own| {
            let spelled = (ty.alternate_names())
                .find(|(from, to)| *to == own && from.eq_ignore_ascii_case(own))
                .map_or(own, |(from, _)| from);
            spelled != name && ty.named_prop(spelled).is_some()
        })
}

/// Prop `name` of an item of type `ty`, in the item's spelling: its own
/// name for it, or a prop of the same letters in another case (`X` → `x`).
fn item_spelling(ty: ComponentType, name: &str) -> Option<&'static str> {
    let own = ty.canonical_prop(name);
    let defs = ty.prop_defs();
    defs.iter()
        .find(|p| !p.unnamed && p.name == own)
        .or_else(|| {
            defs.iter()
                .find(|p| !p.unnamed && p.name.eq_ignore_ascii_case(name))
        })
        .map(|p| p.name)
}
