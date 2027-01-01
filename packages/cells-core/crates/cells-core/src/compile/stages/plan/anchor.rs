//! Anchors, as planned: where a value is drawn in a graph
//! ([`PropFrom::Anchor`]), for every type that has one, whatever its planner
//! (ADR 0047).

use super::Planning;
use super::attrs::is_seeded_leaf;
use super::copies::site_attr;
use super::rows::Rows;
use crate::compile::*;
use crate::document::LAST_ANCHOR;

/// The name written on element `node`, if any.
fn name_of(rd: &Rows<'_>, node: NodeId) -> Option<StrId> {
    let d = rd.dast;
    match d.attr_children(d.attr_peek(node, "name")?) {
        &[text] if d.kind(text) == NodeKind::Text => Some(d.str_id(text)),
        _ => None,
    }
}

/// Planning, anchors: the `anchor` attribute's point onto a type's anchor
/// props, after the type's own planner. Reads the element's own attribute,
/// never another element's plan (ADR 0029).
impl Planning<'_> {
    /// Whether a graph draws element `e` of template `t`, outside any
    /// graph, by a reference, which shares its anchor (graph.anchor,
    /// INHERITANCE-2.4, #5828): an extend of it in a graph that is drawn at
    /// an anchor, a clone of it so drawn in a copied container or a row of
    /// a repeat rebuilt for an extend, a bare `$name` of it directly in a
    /// graph, or a collect in a graph from what holds it.
    pub(super) fn drawn_by_reference(&mut self, t: TemplateId, e: ElemId) -> bool {
        if self.drawn_by_reference.is_none() {
            let mut drawn = HashSet::default();
            let mut collected = Vec::new();
            // Whether a graph draws a list, and what lists name.
            let mut lists_drawn = false;
            let mut listed = HashSet::default();
            let d = self.rd.dast;
            for t in TemplateId::below(self.tables.len()) {
                for e in ElemId::below(self.rd.elem_count(t)) {
                    let row = self.rd.own_row(t, e);
                    // What a list's content names: an entry of a list of
                    // values is no child of it.
                    if row.component_type.entry_row().is_some() && row.node != NodeId::NONE {
                        listed.extend(
                            (d.children(row.node).iter())
                                .filter(|&&m| d.kind(m) == NodeKind::Macro)
                                .filter_map(|&m| d.macro_path(m).last().copied()),
                        );
                    }
                    if !self.rd.under_graph(t, e) {
                        continue;
                    }
                    // A collect in a graph draws what it finds under its
                    // `from`.
                    if row.component_type.def().machinery == Some(Machinery::Collect) {
                        let from = (row.node != NodeId::NONE)
                            .then(|| d.attr_peek(row.node, "from"))
                            .flatten();
                        let found = from.and_then(|a| {
                            let &[m] = d.attr_children(a) else {
                                return None;
                            };
                            if d.kind(m) != NodeKind::Macro || d.macro_has_index(m) {
                                return None;
                            }
                            let &[name] = d.macro_path(m) else {
                                return None;
                            };
                            let (hops, target) = self
                                .rd
                                .lookup_in_doc(t, row.name_scope, name, 0, m)
                                .ok()
                                .flatten()?;
                            Some((self.rd.template_up(t, hops), target))
                        });
                        collected.extend(found);
                        continue;
                    }
                    lists_drawn |= row.component_type.entry_row().is_some();
                    // One drawn at an anchor of its own, the source's.
                    if row.component_type.anchor_props().is_none() {
                        continue;
                    }
                    if let Some(p) = row.extend
                        && let Some(target) = self.rd.static_target(&self.ar, t, p)
                    {
                        drawn.insert(target);
                    }
                    if let Some((origin, _)) = self.clones.origin(t, e) {
                        drawn.insert(origin);
                    }
                    if let Some(&linked) = self.clones.linked.get(&(t, e)) {
                        drawn.insert(linked);
                    }
                }
                for child in self.rd.ref_children(t) {
                    let Some(owner) = child.owner else { continue };
                    let m = child.node;
                    if (self.rd.own_row(t, owner).component_type)
                        .entry_row()
                        .is_some()
                        && let Some(&last) = d.macro_path(m).last()
                    {
                        listed.insert(last);
                    }
                    // Directly in a graph: one in a point is its content.
                    let in_graph = (self.rd.own_row(t, owner).component_type)
                        .graph_bounds()
                        .is_some();
                    // It may name a list.
                    lists_drawn |= in_graph;
                    if d.macro_has_index(m) || !in_graph {
                        continue;
                    }
                    let &[name] = d.macro_path(m) else { continue };
                    let scope = self.rd.child_scope(t, owner);
                    if let Ok(Some((hops, target))) = self.rd.lookup_in_doc(t, scope, name, 0, m) {
                        drawn.insert((self.rd.template_up(t, hops), target));
                    }
                }
            }
            self.drawn_by_reference = Some(drawn);
            self.collected_for_graphs = collected;
            if lists_drawn {
                self.listed_in_graphs = listed;
            }
        }
        if self
            .drawn_by_reference
            .as_ref()
            .is_some_and(|drawn| drawn.contains(&(t, e)))
        {
            return true;
        }
        let named = |rd: &Rows<'_>, node: NodeId| {
            (node != NodeId::NONE && !self.listed_in_graphs.is_empty())
                .then(|| name_of(rd, node))
                .flatten()
                .is_some_and(|name| self.listed_in_graphs.contains(&name))
        };
        if named(&self.rd, self.rd.own_row(t, e).node) {
            return true;
        }
        // Under what a collect in a graph collects from, or an entry of a
        // list a graph draws by a reference.
        let mut at = (t, e);
        while let Some((pt, pe, row)) = self.rd.enclosing_row(at.0, at.1) {
            if self.collected_for_graphs.contains(&(pt, pe)) {
                return true;
            }
            if (row.component_type.entry_row().is_some()
                || row.component_type.def().machinery.is_some())
                && (named(&self.rd, row.node)
                    || (self.drawn_by_reference.as_ref())
                        .is_some_and(|drawn| drawn.contains(&(pt, pe))))
            {
                return true;
            }
            at = (pt, pe);
        }
        false
    }

    /// Plan the anchor props of element `e`, which its planner left absent.
    /// In a graph, the coordinates of its own `anchor` (`(1,2)`, a given
    /// point a drag writes, or `$P`, which a drag moves), else under
    /// `extend` the referent's, for a copy one of its own that starts where
    /// its source's does ([`Self::copied_anchor`]), else the origin, given. With no graph
    /// above it nothing draws or drags it, so it stays not given, a
    /// constant that costs no state (ADR 0019), unless a reference names an
    /// `anchor`; its `anchor` is still read, so the attribute is accepted. A copy that aliases
    /// its referent's props (a bare copy, a clone) keeps them.
    pub(super) fn plan_anchor(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let Elem {
            node,
            component_type,
            copy,
            name_scope: scope,
            ..
        } = *self.rd.own_row(t, e);
        // A copy of a list keeps its rows' anchors as its source does: none
        // where nothing draws or reads them, which costs no state.
        if let Some(kept) = component_type.prop_index("rowAnchors")
            && !self.anchor_named
            && !self.rd.under_graph(t, e)
            && !self.drawn_by_reference(t, e)
            && let Some(of) = self.tables[t.index()].plans[e.index()].props.get_mut(kept)
        {
            *of = Source::absent();
        }
        let Some(at) = component_type.anchor_props() else {
            return Ok(());
        };
        let plan = &self.tables[t.index()].plans[e.index()];
        if at
            .iter()
            .any(|&pi| !plan.props.get(pi).is_some_and(is_absent))
        {
            return Ok(());
        }
        let extend = plan.extend;
        let d = self.rd.dast;
        let attr = (node != NodeId::NONE)
            .then(|| d.attr(node, "anchor"))
            .flatten();
        // One the DoenetML shows is no point of the plane (`x`, `(1,2,3)`)
        // is an error at it, and as if not written (DIAGNOSTICS-2.8, #3488).
        let drawn = self.anchor_named || self.rd.under_graph(t, e) || self.drawn_by_reference(t, e);
        let attr = match attr {
            Some(a) if drawn => {
                match (
                    self.rd.plan_point_attr(&mut self.ar, t, scope, a),
                    self.rd.attr_text(a),
                ) {
                    (Err(Error::BadMath { .. }), Some(text)) => {
                        let error = Error::BadNumber {
                            attr: d.attr_name(a).to_string(),
                            text: text.trim().to_string(),
                        };
                        self.ar.error_at(node, &error);
                        None
                    }
                    (given, _) => {
                        let given = given?;
                        self.info_anchor_from_input(t, scope, node, a, &given);
                        Some(given)
                    }
                }
            }
            _ => None,
        };
        let coords: [Source; 2] = match attr {
            _ if !drawn => return Ok(()),
            Some(given) => {
                let count = self.entries_of_math(t, &given);
                let coords = self.anchor_coords(t, given);
                self.hold_last_anchor(t, e, coords, count)
            }
            None => match extend {
                Some(p) if copy.unlinked() => self.copied_anchor(t, e, p, at)?,
                Some(p) => [Source::port_of(p, at[0]), Source::port_of(p, at[1])],
                // An extend of an entry is planned as its value alone.
                None => (self.rd.own_row(t, e).extend)
                    .filter(|_| !copy.unlinked())
                    .and_then(|p| self.entry_anchor(t, p))
                    .unwrap_or_else(|| [Source::given(0.0), Source::given(0.0)]),
            },
        };
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        for (pi, source) in at.into_iter().zip(coords) {
            props[pi] = source;
        }
        Ok(())
    }

    /// The anchor of the entry extend `p` of template `t` names at a
    /// literal place of a list or a sort of values (`extend="$l[1]"`): its
    /// row's, which a drag of either moves (LISTS-2.8, #4378). None for any
    /// other.
    fn entry_anchor(&mut self, t: TemplateId, p: RefId) -> Option<[Source; 2]> {
        let plan = self.ar.refs[p.index()].clone();
        let (rp, [entry]) = (plan.prop?, &plan.entries[..]) else {
            return None;
        };
        if rp.sel != PropSel::At(PropAt::List) || entry.width != 1 || plan.then.is_some() {
            return None;
        }
        let k = entry.index.constant_value().filter(|&k| k > 0)?;
        rp.of.prop_index("rowAnchors")?;
        let mut whole = plan.clone();
        (whole.prop, whole.entries) = (None, Vec::new());
        let whole = self.ar.push_ref(whole);
        let (rt, list) = self.rd.static_target(&self.ar, t, whole)?;
        let row = self.rd.sorted_rows_type(&mut self.ar, rt, list)?;
        let of = |this: &mut Self, name: &str| {
            let mut plan = plan.clone();
            plan.entries.clear();
            plan.steps
                .push(Step::Item(Collection::Items, IndexPlan::constant(k)));
            plan.prop = Some(RefProp::named(row, name)?);
            Some(Source::reference(this.ar.push_ref(plan)))
        };
        Some([of(self, "anchorX")?, of(self, "anchorY")?])
    }

    /// The anchor of copy `e` (extend `p`), whose own attribute gives none:
    /// what its source writes, a point given that is the copy's own to drag
    /// (COPIES-1.1, #4420) or a reference it follows too, else the origin;
    /// with state, a given one starts where its source is.
    fn copied_anchor(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        at: [usize; 2],
    ) -> Result<[Source; 2]> {
        let Some(sites) = self.copy_sites(t, e, p) else {
            return Ok(at.map(|pi| Source::port_of(p, pi)));
        };
        let coords = match site_attr(self.rd.dast, &sites, "anchor") {
            None => [Source::given(0.0), Source::given(0.0)],
            Some((i, a)) => {
                let site = sites[i].clone();
                // One that is no point is an error where it is written.
                match (self.rd).plan_point_attr(&mut self.ar, site.t, site.scope, a) {
                    Err(Error::BadMath { .. }) => [Source::given(0.0), Source::given(0.0)],
                    given => {
                        let given = given?;
                        let count = (self.entries_of_math(site.t, &given))
                            .map(|n| self.read_at_site(&site, n));
                        let coords = self
                            .anchor_coords(site.t, given)
                            .map(|c| self.read_at_site(&site, c));
                        self.hold_last_anchor(t, e, coords, count)
                    }
                }
            }
        };
        let with_state = self.rd.own_row(t, e).copy == crate::dast::CopyKind::CopyWithState;
        Ok(match sites.get(1) {
            Some(source) if with_state && coords.iter().all(is_seeded_leaf) => at.map(|pi| {
                let port = self.referent_port_arg(source, Port::table(pi));
                Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(port)))
            }),
            _ => coords,
        })
    }

    /// An anchor that is a math a reader enters (`anchor="$ai"` of a
    /// `<mathInput>`), which may be no point: an info at the attribute, at
    /// the load whatever the value is then (DIAGNOSTICS-2.9, #3488).
    fn info_anchor_from_input(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        node: NodeId,
        a: crate::dast::AttrId,
        given: &GivenPoint,
    ) {
        // A point named whole when it is a math, or one whose coordinates
        // are written (`(1,$y)`): a coordinate that is no number leaves
        // it undrawn (graph.anchor).
        if matches!(given, GivenPoint::Ref(_)) && !self.is_whole_math(t, given) {
            return;
        }
        let d = self.rd.dast;
        if !self.rd.reads_an_input(t, scope, d.attr_children(a)) {
            return;
        }
        let mut info = Diagnostic::info(
            "cells-anchor-may-be-no-point",
            Some(node),
            "`anchor` is read from what a reader enters. While that is no point, the anchor stays at the last point entered, or at (0,0) before any.".into(),
        );
        info.attribute = Some("anchor".into());
        self.ar.report(info);
    }

    /// Whether an anchor written as `given` in template `t` is a math read
    /// whole, which may hold no point.
    fn is_whole_math(&self, t: TemplateId, given: &GivenPoint) -> bool {
        matches!(*given, GivenPoint::Ref(p)
            if self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Math))
    }

    /// How many entries the math has that an anchor written as `given` in
    /// template `t` reads whole.
    fn entries_of_math(&mut self, t: TemplateId, given: &GivenPoint) -> Option<Source> {
        let GivenPoint::Ref(p) = *given else {
            return None;
        };
        if !self.is_whole_math(t, given) {
            return None;
        }
        let count = self.rd.plan_with_prop(&mut self.ar, t, p, "numDimensions");
        count.ok().map(Source::reference)
    }

    /// The anchor of element `e` at `coords`, those of a math of `count`
    /// entries, while it has two, else the last point it was, the origin
    /// before any (graph.anchor, #3488): state that each tick writes before
    /// it changes the math (`Document::keep_anchors`). At `coords` with no
    /// `count`.
    fn hold_last_anchor(
        &mut self,
        t: TemplateId,
        e: ElemId,
        coords: [Source; 2],
        count: Option<Source>,
    ) -> [Source; 2] {
        let Some(count) = count else {
            return coords;
        };
        // The first of (a coordinate, the last one) while it is a point,
        // else the second.
        let count = self.hide(t, e, count);
        let is_point = self.hide(t, e, Source::computed_k(OpSpec::Eq, count, 2.0));
        let choice = Source::op(OpSpec::Sub, vec![Arg::Const(2.0), Arg::Own(is_point)]);
        let choice = self.hide(t, e, choice);
        let mut k = 0;
        coords.map(|coord| {
            let now = self.hide(t, e, coord);
            let last = self.hide(t, e, Source::given(0.0));
            let id = GivenId::ParamAt(crate::compile::api::Param::declared(LAST_ANCHOR), k);
            k += 1;
            (self.planned.given.entry((t, e)).or_default()).insert(id, last);
            // A drag has no point of the math to write: it stays.
            let last = self.hide(t, e, Source::computed(OpSpec::ReadOnly, vec![last]));
            Source::op(
                OpSpec::Vec(VecOp::Choose { n: 2 }),
                vec![Arg::Own(choice), Arg::Own(now), Arg::Own(last)],
            )
        })
    }

    /// The coordinates of an anchor written as `given` in template `t`.
    fn anchor_coords(&mut self, t: TemplateId, given: GivenPoint) -> [Source; 2] {
        match given {
            // A math (an input's, `anchor="$ai"`): its `x` and `y`,
            // its tuple's first and second entries, the blank where it
            // holds no tuple (#3488).
            GivenPoint::Ref(p) if self.is_whole_math(t, &given) => {
                let x = self.rd.plan_with_prop(&mut self.ar, t, p, "x");
                let y = self.rd.plan_with_prop(&mut self.ar, t, p, "y");
                match (x, y) {
                    (Ok(x), Ok(y)) => [x, y].map(|q| {
                        Source::op(
                            OpSpec::Sym(crate::program::SymKind::Evaluate),
                            vec![Arg::Ref(q, Sel::Whole)],
                        )
                    }),
                    _ => {
                        let given = GivenPoint::Ref(p);
                        [given.coord(0), given.coord(1)]
                    }
                }
            }
            given => [given.coord(0), given.coord(1)],
        }
    }
}

/// Whether `source` is a value not given (`Source::absent`), as a planner
/// leaves a prop for planning after it.
fn is_absent(source: &Source) -> bool {
    matches!(source, Source::Leaf(Leaf::Const(v)) if v.to_bits() == NO_VALUE.to_bits())
}
