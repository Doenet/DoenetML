//! The item a repeat-like type makes per iteration (ADR 0040, decision 3):
//! [`ItemCtx`], what its declared function wires the item with, and the
//! planning of a repeat's hidden iteration elements.

use super::Planning;
use crate::compile::*;
use crate::components::ItemDecl;
use crate::components::{DISABLED, HOLD_PROPS};

/// What an item's function (`item: Number(item)`, ADR 0040) is given: the
/// iteration's position and the repeat's own ports, one scope up, each as
/// a port of the item's wiring. It reaches no other element.
pub(crate) struct ItemCtx<'p> {
    /// The plans' arenas, for the references to the repeat.
    ar: &'p mut Arenas,
    /// The repeat, as seen from its body.
    owner: (TemplateId, ElemId),
    /// Its type.
    owner_ty: ComponentType,
    /// The item's.
    item_ty: ComponentType,
    /// The item's wiring, whose hidden ports hold what the function makes.
    wiring: ElemWiring,
    /// The DoenetML, and the repeat's node in it (NONE for one outlining
    /// made), for what attributes it writes.
    dast: &'p crate::dast::Dast,
    owner_node: NodeId,
    /// Whether `fixed` is written around the repeat (a group's
    /// `fixed="false"`), which its items take as one written on it.
    fixed_around: bool,
    /// What makes the item: the repeat, or, for a row a type makes, the
    /// element that makes it: its node, then those of what it is made from
    /// (`extend`, `copy`) in turn.
    maker_nodes: Vec<NodeId>,
    /// The component the maker is the same as (`extend`), as read from
    /// the maker, and how many bodies down from it the item is.
    maker_source: Option<(RefId, u32)>,
    /// Whether the maker is a `copyWithState`.
    maker_copies_state: bool,
}

impl ItemCtx<'_> {
    /// The iteration's 1-based position.
    pub(crate) fn index(&mut self) -> Port {
        self.wiring
            .hidden(Source::Leaf(Leaf::Scope(ScopeConst::IterIndex)))
    }

    /// The iteration's position from 0: the index less one.
    pub(crate) fn index_from_zero(&mut self) -> Port {
        let k = self.index();
        self.wiring
            .hidden(Source::computed_k(crate::program::OpSpec::Add, k, -1.0))
    }

    /// Whether the repeat writes attribute `name`: with `fixed` its items
    /// may take writes, which its hold decides (a sequence's, #3799).
    /// So does one written around it (`<group fixed="false">`, #4847).
    pub(crate) fn owner_writes(&self, name: &str) -> bool {
        (name == "fixed" && self.fixed_around)
            || (self.owner_node != NodeId::NONE
                && self.dast.attr_peek(self.owner_node, name).is_some())
    }

    /// Whether attribute `name` of the element that makes the item, through
    /// the rows it makes, has a reference in it (a matrix input's
    /// `prefill="$A"`, which its boxes follow).
    pub(crate) fn maker_reads(&self, name: &str) -> bool {
        (self.maker_nodes.iter())
            .find_map(|&n| self.dast.attr_peek(n, name))
            .is_some_and(|a| {
                (self.dast.attr_children(a).iter()).any(|&n| self.dast.kind(n) == NodeKind::Macro)
            })
    }

    /// Whether the element that makes the item, through the rows it makes,
    /// is a `copyWithState`, whose items start as its source's are when it
    /// is made (a matrix input's boxes, #5826).
    pub(crate) fn maker_copies_state(&self) -> bool {
        self.maker_copies_state
    }

    /// Prop `name` of the item in this one's place in the component that
    /// what makes it is the same as (`extend`): an extend's items are its
    /// source's, with no state of their own. None where it extends none.
    pub(crate) fn source_item(&mut self, name: &str) -> Option<Source> {
        let (source, depth) = self.maker_source?;
        let mut plan = self.ar.refs[source.index()].clone();
        for _ in 0..depth {
            plan = self.ar.one_down(&plan);
        }
        for level in (0..depth).rev() {
            plan.steps.push(Step::Iter(IndexPlan {
                terms: vec![IndexTerm::Iter(level)],
            }));
            plan.steps.push(Step::Elem(ElemId::from_index(0)));
        }
        // A private prop, which no reference names, by its place.
        let prop = RefProp::named(self.item_ty, name).or_else(|| {
            let at = self.item_ty.prop_index(name)?;
            Some(RefProp::of(
                self.item_ty,
                crate::components::PropSel::At(crate::components::PropAt::Position(at)),
            ))
        })?;
        plan.prop = Some(prop);
        Some(Source::reference(self.ar.push_ref(plan)))
    }

    /// The value the item follows until one is written to it, port
    /// `followed`, and then what was written, both `held` (a math of its
    /// own) and whether one was, `entered`, saved (ADR 0012, amended).
    pub(crate) fn following(&mut self, entered: Param, followed: Port) -> Source {
        let entered = self.wiring.param(entered, 0.0);
        let held = self
            .wiring
            .hidden_wire(Wire::given_math(GivenId::Children(0), None));
        Source::vector(crate::program::VecOp::Follow, vec![entered, followed, held])
    }

    /// A given value `v` of the iteration, `id`, which a write sets and a
    /// reload keeps (a sequence's written entry, #3799).
    pub(crate) fn given(&mut self, id: GivenId, v: f64) -> Port {
        self.wiring.hidden_wire(Wire::given(id, v))
    }

    /// A constant `v`, for an operator the item's props read (an entry's
    /// position).
    pub(crate) fn constant(&mut self, v: f64) -> Port {
        self.wiring.hidden(Source::constant(v))
    }

    /// The empty text, which a text the reader is still to type starts as.
    pub(crate) fn empty_text(&mut self) -> StrId {
        self.ar.intern_literal(self.dast, "")
    }

    /// Port `port` of the repeat's table, read from the iteration.
    pub(crate) fn owner(&mut self, port: Port) -> Port {
        let p = self.owner_ref(port);
        self.wiring.hidden(Source::reference(p))
    }

    /// A box of a grid (ADR 0045): a given math value whose first
    /// expression is entry (the repeat's position, this iteration's
    /// position) of the matrix the repeat's port `matrix` holds, else what
    /// its port `fallback` holds ([`ScopeConst::SeedEntry`]).
    pub(crate) fn seed_entry(&mut self, matrix: Port, fallback: Port) -> Source {
        let m = self.owner_ref(matrix);
        let f = self.owner_ref(fallback);
        Source::Leaf(Leaf::Scope(ScopeConst::SeedEntry(m, f)))
    }

    /// A reference to port `port` of the repeat's table, from the
    /// iteration.
    fn owner_ref(&mut self, port: Port) -> RefId {
        let (_, e) = self.owner;
        let name = self.owner_ty.prop_defs()[port.index()].name;
        // A private prop, which no reference names, by its place.
        let prop = RefProp::named(self.owner_ty, name).unwrap_or_else(|| {
            RefProp::of(
                self.owner_ty,
                crate::components::PropSel::At(crate::components::PropAt::Position(port.index())),
            )
        });
        let plan = RefPlan::made(
            1,
            vec![Step::Elem(e)],
            Some(prop),
            RefDisplay::Spelled(format!("(repeat).{name}").into()),
        );
        self.ar.push_ref(plan)
    }

    /// A hidden port of the item: `op` over its ports `args`, for a value
    /// the item's props read.
    pub(crate) fn computed(&mut self, op: crate::program::OpSpec, args: Vec<Port>) -> Port {
        self.wiring.hidden(Source::computed(op, args))
    }

    /// The hidden ports of the item a vector instruction `op` over its
    /// ports `args` fills, one per output (a vector's tail and head).
    pub(crate) fn vector(&mut self, op: crate::program::VecOp, args: Vec<Port>) -> Vec<Port> {
        self.wiring.hidden_vector(op, args)
    }
}

/// Planning, the hidden elements of a repeat's body. Reads the repeat's
/// record and its type's declarations, never another element's plan (ADR
/// 0029); writes the plans of the elements in the repeat's body that
/// outlining made for it.
impl Planning<'_> {
    /// The hidden iteration elements outlining made in repeat `e`'s body:
    /// the item its type declares (ADR 0040), wired by the type's
    /// function, element 0 of the body when there is one; and the index
    /// `indexName` names, the iteration's position.
    pub(super) fn plan_iteration_names(&mut self, t: TemplateId, e: ElemId) {
        let Some((sub, body)) = self.rd.body_rows(t, e) else {
            return;
        };
        let owner_row = self.rd.own_row(t, e);
        let owner_ty = owner_row.component_type;
        let owner_node = owner_row.node;
        let (maker_nodes, maker_source, maker_copies_state) = self.maker_of(t, e);
        let owner_writes_fixed =
            owner_node != NodeId::NONE && self.rd.dast.attr_peek(owner_node, "fixed").is_some();
        // Or a container of it: what is inside takes the container's
        // `fixed` (INHERITANCE-2.3, #4847).
        let fixed_around = owner_node != NodeId::NONE
            && !owner_writes_fixed
            && self.rd.nearest_attr(t, e, "fixed", true).is_some();
        let owner_writes_fixed = owner_writes_fixed || fixed_around;
        let has_item = self.has_item(t, e);
        let item = has_item.then(|| owner_ty.def().item).flatten();
        for (i, el) in body.iter().enumerate() {
            // An expression index's hidden `<number>` is planned as one
            // written is.
            if el.node != NodeId::NONE || el.source() != NodeId::NONE {
                continue;
            }
            let ty = el.component_type;
            let props = match item {
                // An item no declaration wires (a `<repeat for>`'s) is its
                // machinery's to plan.
                _ if i == 0 && has_item && item.is_none() => continue,
                Some(ItemDecl { ty: item_ty, wire }) if i == 0 && ty == item_ty => {
                    let mut ctx = ItemCtx {
                        ar: &mut self.ar,
                        owner: (t, e),
                        owner_ty,
                        item_ty,
                        wiring: ElemWiring::of(item_ty),
                        dast: self.rd.dast,
                        owner_node,
                        fixed_around,
                        maker_nodes: maker_nodes.clone(),
                        maker_source,
                        maker_copies_state,
                    };
                    let wires = wire(&mut ctx);
                    let mut wiring = ctx.wiring;
                    wiring.set_planned(wires);
                    // Its given values (a sequence's written entry, #3799)
                    // are saved by what gave them.
                    if !wiring.given().is_empty() {
                        self.planned
                            .given
                            .insert((sub, ElemId::from_index(i)), wiring.given().clone());
                    }
                    let mut props = wiring.finish().0;
                    // An item's label (INHERITANCE-1.9): it has none of
                    // its own (`plan_label` plans an element's).
                    if let Some(li) = item_ty
                        .prop_index("label")
                        .filter(|&i| item_ty.prop_defs()[i].from == PropFrom::Display)
                    {
                        let id = self.ar.intern_literal(self.rd.dast, "");
                        props[li] = Source::constant(id.to_value());
                    }
                    // An item that is a repeat-like type of its own (a
                    // matrix input's row, ADR 0045) has its own item.
                    if matches!(el.body, Body::Repeat { .. }) {
                        self.tables[sub.index()].plans[i].props = props;
                        self.plan_iteration_names(sub, ElemId::from_index(i));
                        continue;
                    }
                    props
                }
                _ if ty.plays(Role::Index) => {
                    let mut wiring = ElemWiring::of(ty);
                    let index = Source::Leaf(Leaf::Scope(ScopeConst::IterIndex));
                    // Where `fixed` is written on the repeat or around it,
                    // the index takes a write, which its hold decides: a
                    // value written, kept by a reload, else the position
                    // (INHERITANCE-2.3, #4847).
                    let value = if owner_writes_fixed {
                        let written =
                            wiring.hidden_wire(Wire::given(GivenId::Children(0), NO_VALUE));
                        let index = wiring.hidden(index);
                        Source::computed(crate::program::OpSpec::NanTo, vec![written, index])
                    } else {
                        index
                    };
                    wiring.set_public_sources(prop::number::Props {
                        value,
                        // An iteration's index shows as numbers do, and is
                        // never drawn in a graph.
                        displayDigits: Source::absent(),
                        displayDecimals: Source::absent(),
                        displaySmallAsZero: Source::absent(),
                        padZeros: Source::absent(),
                        avoidScientificNotation: Source::absent(),
                        displayBlanks: Source::absent(),
                        hide: Source::absent(),
                        anchorX: Source::constant(0.0),
                        anchorY: Source::constant(0.0),
                    });
                    if !wiring.given().is_empty() {
                        self.planned
                            .given
                            .insert((sub, ElemId::from_index(i)), wiring.given().clone());
                    }
                    wiring.finish().0
                }
                _ => continue,
            };
            let mut props = props;
            // One a graph draws (a piece of a `<split>`) is at the origin,
            // as a value of no anchor is (graph.anchor, #5799).
            if let Some(at) = ty.anchor_props()
                && (at.iter()).any(|&pi| props.get(pi).is_some_and(super::fix::is_absent))
                && (self.rd.under_graph(t, e) || self.drawn_by_reference(t, e))
            {
                for pi in at {
                    props[pi] = Source::constant(0.0);
                }
            }
            self.tables[sub.index()].plans[i].props = props;
            // An item of a repeat that writes `fixed` is held by it, as
            // what is written inside a container is (a sequence's entry
            // with `fixed="$fx"`, #3799). An error in the flag is the
            // repeat's, which its own hold reports.
            if (i == 0 || ty.plays(Role::Index)) && owner_writes_fixed {
                let at = ElemId::from_index(i);
                if let Ok(hold) = self.plan_hold(sub, at) {
                    self.tables[sub.index()].plans[i].hold = hold;
                }
            }
            // A box of a grid is the input's part a reader types into:
            // disabled and fixed as the input is (INHERITANCE-1.4).
            if i == 0 && ty.def().flags.internal && ty.draws_disabled() {
                self.hold_as_maker(sub, ElemId::from_index(i));
            }
            // One nothing holds is free: what extends it (`extend=
            // "$rp.vertices[2]"`) reads its flags.
            for k in 0..HOLD_PROPS.len() {
                let props = &mut self.tables[sub.index()].plans[i].props;
                if let Some(flag) = ty.hold_prop(k).and_then(|pi| props.get_mut(pi))
                    && super::fix::is_absent(flag)
                {
                    *flag = Source::constant(0.0);
                }
            }
        }
    }

    /// Hold box `x` of template `sub` by the `fixed` and `disabled` of the
    /// input whose grid it is in, however that got them: written, from a
    /// container, an answer or a source.
    fn hold_as_maker(&mut self, sub: TemplateId, x: ElemId) {
        let (mut t, mut e, mut hops) = (sub, x, 0);
        loop {
            let row = self.rd.own_row(t, e);
            if row.node != NodeId::NONE || row.source() != NodeId::NONE || row.extend.is_some() {
                break;
            }
            let Some((up, maker)) = self.rd.outlined_parent(t) else {
                return;
            };
            (t, e, hops) = (up, maker, hops + 1);
        }
        let ty = self.rd.own_row(sub, x).component_type;
        for k in [0, DISABLED] {
            // An input nothing fixes leaves its boxes no hold to read.
            if k == 0 && self.static_flag(t, e, k, 0) == Some(0.0) {
                continue;
            }
            if let Some(pi) = ty.hold_prop(k)
                && let Some(p) = self.container_flag(t, e, hops, HOLD_PROPS[k])
            {
                self.tables[sub.index()].plans[x.index()].props[pi] = Source::reference(p);
            }
        }
        // An error in a flag is the input's, which its own hold reports.
        if let Ok(hold) = self.plan_holds(sub, x, true) {
            self.tables[sub.index()].plans[x.index()].hold = hold;
        }
    }

    /// What makes repeat `e`: itself, or the element that makes the row it
    /// is ([`ItemCtx::maker_nodes`], [`ItemCtx::maker_source`],
    /// [`ItemCtx::maker_copies_state`]).
    fn maker_of(&mut self, t: TemplateId, e: ElemId) -> (Vec<NodeId>, Option<(RefId, u32)>, bool) {
        let made = |t: TemplateId, e: ElemId| {
            let row = self.rd.own_row(t, e);
            row.node == NodeId::NONE && row.source() == NodeId::NONE && row.extend.is_none()
        };
        let (mut t, mut e, mut depth) = (t, e, 1);
        while made(t, e) {
            let Some((up, maker)) = self.rd.outlined_parent(t) else {
                return (Vec::new(), None, false);
            };
            (t, e, depth) = (up, maker, depth + 1);
        }
        let row = self.rd.own_row(t, e);
        let copies_state = row.extend.is_some() && row.copy == crate::dast::CopyKind::CopyWithState;
        let linked = |ar: &Arenas, row: &Elem| {
            row.extend.filter(|&p| {
                let plan = &ar.refs[p.index()];
                !row.copy.unlinked()
                    && !plan.names_nothing()
                    && plan.prop.is_none()
                    && plan.entries.is_empty()
            })
        };
        let mut source = linked(&self.ar, row);
        // An extend's clone in a copied container (`<section copy="$s"/>`)
        // is an extend in the copy: of the clone of what its original
        // extends, or of that itself where it wasn't copied (COPIES-1.4).
        if source.is_none()
            && row.cloned
            && row.copy.unlinked()
            && let Some(((wt, w), maps)) = self.clones.origin(t, e)
            && let Some(p) = linked(&self.ar, self.rd.own_row(wt, w))
        {
            let maps = maps.into_iter().cloned().collect();
            let mut remap = super::remap::Remap::new(*self.rd, maps, true);
            source = Some(remap.reference(&mut self.ar, p));
        }
        let mut nodes = Vec::new();
        for _ in 0..64 {
            let row = self.rd.referent_row(t, e);
            nodes.extend((row.node != NodeId::NONE).then_some(row.node));
            let next = (row.extend).and_then(|p| self.rd.static_target(&self.ar, t, p));
            let Some(at) = next else { break };
            (t, e) = at;
        }
        (nodes, source.map(|p| (p, depth)), copies_state)
    }

    /// Whether repeat `e` has an item in its body, element 0: it names
    /// one (`valueName`), or its type declares one and it reads no
    /// children (the item is its one child).
    pub(super) fn has_item(&self, t: TemplateId, e: ElemId) -> bool {
        let el = self.rd.own_row(t, e);
        let def = el.component_type.def();
        // A repeat outlining made (a matrix input's row) names nothing.
        ((el.node != NodeId::NONE || el.source() != NodeId::NONE)
            && self
                .rd
                .attr_name_str(el.attr_node(self.rd.dast, "valueName"), "valueName")
                .is_some())
            || (def.item.is_some() && !def.children.built())
            || self.rd.repeats_picks_of(t, e).is_some()
    }
}
