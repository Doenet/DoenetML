//! Outlining's rows, as planning reaches them: each by the relation the
//! read is (ADR 0050, decision 3). The raw index into a template's rows
//! is written in this file and in no other of this directory: [`Rows`],
//! which planning holds in place of a [`Reader`], gives the readers
//! ([`SourceReader`]) and the accessors below, and nothing else.
//!
//! | The accessor | The row | Where the dependency is |
//! |---|---|---|
//! | [`own_row`](Rows::own_row) | the element being planned | nowhere: it is no dependency |
//! | [`enclosing_row`](Rows::enclosing_row), [`in_graph`](Rows::in_graph), [`under_graph`](Rows::under_graph), [`nearest_attr`](Rows::nearest_attr) | an ancestor | the tree: boxing an element boxes what is under it |
//! | [`owned_row`](Rows::owned_row), [`body_rows`](Rows::body_rows) | an element under the one planned, which its plan is made of | the plan: it reads a port of that element |
//! | [`referent_row`](Rows::referent_row) | an element a reference names | the plan, where the reference is in a source; else the read list, by [`referent_type`](SourceReader::referent_type) |
//!
//! None of them records a read. The one read that is recorded is
//! `referent_type`, a reader's; `referent_row` is for what a planner
//! reads of a referent beside its type (its node, its scope, its own
//! `extend`), after that read or with the reference in the plan.

use super::Planning;
use crate::compile::*;

/// What planning reads in place of a [`Reader`]: the readers, by deref,
/// and outlining's rows by the relation of the read. Its `Reader` is its
/// own, so no other file of this directory indexes a template's rows.
#[derive(Clone, Copy)]
pub(super) struct Rows<'a> {
    whole: Reader<'a>,
}

impl<'a> std::ops::Deref for Rows<'a> {
    type Target = SourceReader<'a>;

    fn deref(&self) -> &SourceReader<'a> {
        &self.whole
    }
}

/// An ancestor that gives an attribute ([`Rows::nearest_attr`]).
pub(super) struct Giver<'a> {
    /// Its template.
    pub(super) t: TemplateId,
    /// Its element.
    pub(super) e: ElemId,
    /// Its row.
    pub(super) row: &'a Elem,
    /// The attribute.
    pub(super) attr: AttrId,
    /// How many templates up it is from the element that asked.
    pub(super) hops: u32,
    /// The `<case>` the attribute is written on, when it is not the
    /// row's: a branch's, read where its choice is.
    pub(super) case: Option<NodeId>,
}

impl<'a> Rows<'a> {
    /// Planning's rows, over what every stage reads.
    pub(super) fn new(whole: Reader<'a>) -> Self {
        Rows { whole }
    }

    /// [`Reader::shown_attr`].
    pub(super) fn shown_attr(&self, t: TemplateId, e: ElemId, p: RefId) -> Source {
        self.whole.shown_attr(t, e, p)
    }

    /// [`Reader::attrs_of_cases`].
    pub(super) fn attrs_of_cases(&self, t: TemplateId, e: ElemId) -> &'a [(String, RefId)] {
        self.whole.attrs_of_cases(t, e)
    }

    /// Whether `e` is a list whose `extend` is read as its content, as
    /// outlining settled it.
    pub(super) fn extends_as_content(&self, t: TemplateId, e: ElemId) -> bool {
        self.whole.settled().extend_as_content.contains(&(t, e))
    }

    /// The collect `e`, written as a copy or an extend of another with no
    /// The group of one element `e` of template `t` extends or copies,
    /// read as its one component, as outlining settled it.
    pub(super) fn group_of_one_extend(&self, t: TemplateId, e: ElemId) -> Option<RefId> {
        self.whole
            .settled()
            .group_of_one_extends
            .get(&(t, e))
            .copied()
    }

    /// The reference a copy of a pick of one, `e` of template `t`, reads
    /// as its content, as outlining settled it: seeded (#4876).
    pub(super) fn held_pick(&self, t: TemplateId, e: ElemId) -> Option<RefId> {
        self.whole.settled().held_picks.get(&(t, e)).copied()
    }

    /// What list `e` of template `t`, reading what its `extend` or `copy`
    /// names as its content, reads, as outlining settled it.
    pub(super) fn content_extend(&self, t: TemplateId, e: ElemId) -> Option<RefId> {
        self.whole.settled().content_extends.get(&(t, e)).copied()
    }

    /// The original of an answer a container's copy made of an extend
    /// (`Settled::copied_extends`).
    pub(super) fn copied_extend(&self, at: (TemplateId, ElemId)) -> Option<(TemplateId, ElemId)> {
        self.whole.settled().copied_extends.get(&at).copied()
    }

    /// `componentType`, collects as (#4755), as outlining settled it.
    pub(super) fn collect_copy_of(&self, t: TemplateId, e: ElemId) -> Option<RefId> {
        self.whole.settled().collect_copies.get(&(t, e)).copied()
    }

    /// Whether the item of the repeat whose body is `sub` is a record
    /// (CHOICES-1.5), as outlining settled it.
    pub(super) fn item_is_record(&self, sub: TemplateId) -> bool {
        self.whole.settled().records.contains_key(&sub)
    }

    /// The select whose picks `e`, a repeat outlining made, is over (#4531).
    pub(super) fn repeats_picks_of(&self, t: TemplateId, e: ElemId) -> Option<ElemId> {
        if !self.own_row(t, e).node.is_none() {
            return None;
        }
        let made = &self.whole.settled().pick_repeats;
        let mut of = made.iter().filter(|&(&(rt, _), &r)| rt == t && r == e);
        of.next().map(|(&(_, select), _)| select)
    }

    /// Whether `e` is a sort or a shuffle a list names whole whose
    /// operands are all points, as outlining settled it.
    pub(super) fn orders_only_points(&self, t: TemplateId, e: ElemId) -> bool {
        self.whole.settled().point_orders.contains(&(t, e))
    }

    /// Whether math `e`, written as a pair, may come to have another number
    /// of entries, as outlining settled it (#3444).
    pub(super) fn may_change_its_entries(&self, t: TemplateId, e: ElemId) -> bool {
        self.whole.settled().rewritten_maths.contains(&(t, e))
    }

    /// The items of the repeat whose body is `sub` when they are several
    /// references' records (CHOICES-1.5), as outlining settled them.
    pub(super) fn record_set(&self, sub: TemplateId) -> Option<&'a RecordSet> {
        self.whole.settled().record_sets.get(&sub)
    }

    /// Whether `e` is a repeat a copy of its container rebuilt whose
    /// count is its own ([`Reader::rebuilt_counts_its_own`], #4645).
    pub(super) fn rebuilt_counts_its_own(&self, t: TemplateId, e: ElemId) -> bool {
        self.whole.rebuilt_counts_its_own(t, e)
    }

    // structure-pages group
    /// The `<module>` attribute that is element `e`'s content (ADR 0117):
    /// the module is an ancestor of `e`, or the copy that cloned it, so a
    /// box of it is a box of `e`.
    pub(super) fn module_attr(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(ElemId, AttrId)> {
        self.whole.module_attr(ar, t, e)
    }

    /// Where the module attribute that is element `e`'s content is read
    /// ([`Reader::module_attr_scope`]): from the module's parent.
    pub(super) fn module_attr_scope(&self, ar: &Arenas, t: TemplateId, e: ElemId) -> ElemId {
        self.whole.module_attr_scope(ar, t, e)
    }

    /// The nodes of an attribute's condition as the author wrote it
    /// ([`Reader::condition_written`]).
    pub(super) fn condition_written<'n>(&'n self, nodes: &'n [NodeId]) -> &'n [NodeId] {
        self.whole.condition_written(nodes)
    }

    /// What a boolean parameter of a selection says
    /// ([`Reader::flag_param`]).
    pub(super) fn flag_param(
        &self,
        ar: &Arenas,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> FlagParam {
        self.whole.flag_param(ar, t, scope, nodes)
    }

    /// The component of module `module`'s `<moduleAttributes>` that
    /// declares attribute `name` ([`Reader::module_declared`]).
    pub(super) fn module_declared(
        &self,
        ar: &Arenas,
        t: TemplateId,
        module: ElemId,
        name: &str,
    ) -> Option<ElemId> {
        self.whole.module_declared(ar, t, module, name)
    }

    /// Whether `e` is an `extend` ([`Reader::is_extend_elem`]): an extend
    /// of a module is given no attribute.
    pub(super) fn is_extend_elem(&self, t: TemplateId, e: ElemId) -> bool {
        self.whole.is_extend_elem(t, e)
    }

    /// Whether element `e` is a module's attribute, or a clone of one
    /// (ADR 0117): content a copy of the module may give anew.
    pub(super) fn declares_module_attr(&self, ar: &Arenas, t: TemplateId, e: ElemId) -> bool {
        self.whole.declares_module_attr(ar, t, e)
    }

    /// What a `copyWithState` of a module passes that clone `e` reads
    /// ([`Reader::held_module_attrs`]).
    pub(super) fn held_module_attrs(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        written: Option<NodeId>,
    ) -> Vec<(TemplateId, ElemId, AttrId)> {
        self.whole.held_module_attrs(ar, t, e, written)
    }

    /// The row of element `e` of template `t`, the element being planned.
    pub(super) fn own_row(&self, t: TemplateId, e: ElemId) -> &'a Elem {
        self.whole.elem(t, e)
    }

    /// The element around element `e` of template `t`, with its row: its
    /// parent in the template, else the repeat or choice the template
    /// belongs to, a template up. What it returns is an ancestor of `e`,
    /// so a box of it is a box of `e` (ADR 0050, decision 2).
    pub(super) fn enclosing_row(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(TemplateId, ElemId, &'a Elem)> {
        let scope = self.whole.elem(t, e).name_scope;
        let (at, ae) = if scope != ROOT_SCOPE && scope != e {
            (t, scope)
        } else {
            self.whole.outlined(t).parent?
        };
        Some((at, ae, self.whole.elem(at, ae)))
    }

    /// The graph element `e` of template `t` sits in directly, when its
    /// parent in the template is one.
    pub(super) fn in_graph(&self, t: TemplateId, e: ElemId) -> Option<ElemId> {
        let (at, ae, row) = self.enclosing_row(t, e)?;
        (at == t && row.component_type.graph_bounds().is_some()).then_some(ae)
    }

    /// Whether a graph is above element `e` of template `t`: among its
    /// ancestors in the template, or above the repeat or choice the template
    /// belongs to.
    pub(super) fn under_graph(&self, mut t: TemplateId, mut e: ElemId) -> bool {
        while let Some((at, ae, row)) = self.enclosing_row(t, e) {
            if row.component_type.graph_bounds().is_some() {
                return true;
            }
            (t, e) = (at, ae);
        }
        false
    }

    /// Whether a value a reference makes is drawn in graph `e` of template
    /// `t`, which keeps its place ([`graph_of_value`]).
    pub(super) fn keeps_a_value_s_place(&self, t: TemplateId, e: ElemId) -> bool {
        (TemplateId::below(self.whole.settled().templates.len())).any(|at| {
            (self.ref_children(at).iter()).any(|child| {
                makes_a_value(|t| self.whole.outlined(t), at, child, self.dast)
                    && graph_of_value(|t| self.whole.outlined(t), at, child) == Some((t, e))
            })
        })
    }

    /// The nearest element, from `e` up through its ancestors and, when
    /// `inherited`, through the repeats and choices around its template,
    /// whose node gives attribute `name`. Without `inherited`, only `e`
    /// itself.
    pub(super) fn nearest_attr(
        &self,
        mut t: TemplateId,
        mut e: ElemId,
        name: &str,
        inherited: bool,
    ) -> Option<Giver<'a>> {
        let d = self.dast;
        let mut hops = 0;
        let mut row = self.own_row(t, e);
        loop {
            // A container made again from its source's DoenetML (a copy)
            // gives what its source writes too (INHERITANCE-1.7, #3843).
            let node = row.attr_node(d, name);
            if node != NodeId::NONE
                && let Some(attr) = d.attr(node, name)
            {
                return Some(Giver {
                    t,
                    e,
                    row,
                    attr,
                    hops,
                    case: None,
                });
            }
            if !inherited {
                return None;
            }
            let (at, ae, around) = self.enclosing_row(t, e)?;
            // Leaving a branch for its choice: the `<case>` it is written
            // in gives it first, read where the choice is.
            if at != t
                && let Some(case) = self.whole.outlined(t).written_in
                && let Some(attr) = d.attr(case, name)
            {
                return Some(Giver {
                    t: at,
                    e: ae,
                    row: around,
                    attr,
                    hops: hops + 1,
                    case: Some(case),
                });
            }
            hops += u32::from(at != t);
            (t, e, row) = (at, ae, around);
        }
    }

    /// The `<case>` branch template `t` is written in, where it writes
    /// attribute `name`.
    pub(super) fn case_writing(&self, t: TemplateId, name: &str) -> Option<NodeId> {
        let case = self.whole.outlined(t).written_in?;
        self.dast.attr(case, name).map(|_| case)
    }

    /// The row of element `k`, which is under element `e` of template `t`
    /// and which `e`'s plan is made of: an answer's input or award, a
    /// choice input's choice, an input a type owns (ADR 0045), a list's
    /// entry. The plan reads a port of `k`, so a box of `k` boxes `e` when
    /// linking; a read of `k` that puts no port of it in the plan is not
    /// this accessor's (ADR 0050, open questions).
    pub(super) fn owned_row(&self, t: TemplateId, e: ElemId, k: ElemId) -> &'a Elem {
        debug_assert!(
            self.is_under(t, e, k),
            "an owned element is under its owner"
        );
        self.whole.elem(t, k)
    }

    /// Whether element `k` of template `t` is under element `e` of it.
    fn is_under(&self, t: TemplateId, e: ElemId, mut k: ElemId) -> bool {
        loop {
            let scope = self.whole.elem(t, k).name_scope;
            if scope == e {
                return true;
            }
            if scope == ROOT_SCOPE || scope == k {
                // The document made around what is written holds it all.
                return t == TemplateId::new(0) && e == ElemId::new(0);
            }
            k = scope;
        }
    }

    /// The body template of repeat `e` of template `t`, and its rows:
    /// among them the hidden elements outlining made for the repeat
    /// (its item, its value, its index), which the repeat plans and
    /// nothing else does. Nothing when `e` has no body template.
    pub(super) fn body_rows(&self, t: TemplateId, e: ElemId) -> Option<(TemplateId, &'a [Elem])> {
        let Body::Repeat { template } = self.whole.elem(t, e).body else {
            return None;
        };
        Some((template, &self.whole.outlined(template).elems))
    }

    /// The row of element `x` of template `rt`, which a reference the
    /// element being planned holds names: what a planner reads of a
    /// referent beside its type. Unrecorded: the caller has read the
    /// referent's type through `referent_type`, which recorded the read,
    /// or puts the reference in a source of the plan.
    pub(super) fn referent_row(&self, rt: TemplateId, x: ElemId) -> &'a Elem {
        self.whole.elem(rt, x)
    }

    // The tables' shape, which is no element's row.

    /// How many elements template `t` has.
    pub(super) fn elem_count(&self, t: TemplateId) -> usize {
        self.whole.outlined(t).elems.len()
    }

    /// The `$ref` children of template `t`, by [`RefChildId`].
    pub(super) fn ref_children(&self, t: TemplateId) -> &'a [RefChild] {
        &self.whole.outlined(t).ref_children
    }

    /// `$ref` child `id` of template `t`, as outlining recorded it.
    pub(super) fn ref_child(&self, t: TemplateId, id: RefChildId) -> &'a RefChild {
        &self.whole.outlined(t).ref_children[id.index()]
    }

    /// The children of template `t` itself: a choice's branch's, an
    /// iteration's.
    pub(super) fn template_children(&self, t: TemplateId) -> &'a [Child] {
        &self.whole.outlined(t).children
    }

    /// `nodes`, content written in template `t` (a case's), read as a
    /// value's children from `scope`, as a record reads them.
    pub(super) fn value_children(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        nodes: Vec<NodeId>,
    ) -> Result<ValueChildren> {
        self.whole.parse_value_children(ar, t, scope, nodes)
    }

    /// The repeat or choice template `t` belongs to, with its template.
    pub(super) fn template_parent(&self, t: TemplateId) -> Option<(TemplateId, ElemId)> {
        self.whole.outlined(t).parent
    }
}

/// Planning, boxing: the one thing planning does with every row at once.
impl Planning<'_> {
    /// Box element `e` of template `t` where it failed, and what is under
    /// it (`Boxes::box_in_place`).
    pub(super) fn box_in_place(&mut self, t: TemplateId, e: ElemId, error: Error) {
        // A bare `$g` copying a container is a clone written nowhere: its
        // error is reported at the reference.
        let row = self.rd.own_row(t, e);
        if row.node == NodeId::NONE
            && row.cloned
            && let Some(p) = row.extend
            && self.ar.refs[p.index()].node != NodeId::NONE
        {
            self.boxes.record(self.ar.refs[p.index()].node, &error);
        } else if row.node == NodeId::NONE && row.cloned {
            // One a copy made inside what it copies (a select in a module
            // copy, planned from its own record): at the nearest element
            // around it written in the source, not dropped (#4944).
            let mut at = row.name_scope;
            while at != ROOT_SCOPE {
                let node = self.rd.own_row(t, at).node;
                if node != NodeId::NONE {
                    self.boxes.record(node, &error);
                    break;
                }
                at = self.rd.own_row(t, at).name_scope;
            }
        }
        self.boxes.box_in_place(
            &self.rd.whole.settled().templates,
            &mut self.tables,
            t,
            e,
            error,
        );
    }
}
