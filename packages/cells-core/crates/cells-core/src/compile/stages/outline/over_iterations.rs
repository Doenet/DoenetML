//! Outlining, a shape over a repeat's points (ADR 0075): a `<polyline>`
//! or `<polygon>` whose `vertices` are one reference, or that extends
//! another shape (as written, or as a clone in a copied container), is
//! settled once every name is in the table, by what the reference names:
//! a repeat-like element whose iterations each hold one point, or as many
//! points each where a value gives their count (#4852) (a repeat,
//! a list over a math value's points, another shape settled so) or a
//! collect of points whose count its source does not say makes it
//! a repeat-like type of its own, its count the source's and its item a
//! point per iteration; anything else leaves it the static shape it is.

use super::Outlining;
use crate::compile::*;

/// Outlining, a shape over a repeat's points: reads the name table and
/// what a reference names, and writes the element's type and its body.
impl Outlining<'_> {
    /// Each shape outlining found ([`ComponentType::over_iterations`]),
    /// made a shape over a repeat's points when what its reference names
    /// holds one point per iteration, and each clone of one made so too.
    /// The read of the source is recorded, so a box it names boxes the
    /// shape (ADR 0032).
    pub(super) fn settle_over_iterations(&mut self) {
        let pending: Vec<_> = std::mem::take(&mut self.over_iterations);
        let mut done: HashMap<(TemplateId, ElemId), bool> = HashMap::default();
        for &(t, e) in &pending {
            self.settle_over_iteration(t, e, &mut done);
        }
        // A clone of one is one too, keyed by its own element key (the
        // build's `repeat_node`), so a copy may hold several.
        loop {
            let mut changed = false;
            for t in 0..self.settled.templates.len() {
                let t = TemplateId::from_index(t);
                for c in ElemId::below(self.outlined(t).elems.len()) {
                    let el = &self.outlined(t).elems[c.index()];
                    if !el.cloned
                        || el.component_type.over_iterations().is_none()
                        || self.tables[t.index()].is_box(c)
                    {
                        continue;
                    }
                    let Some(ep) = el.extend else { continue };
                    let plan = &self.ar.refs[ep.index()];
                    let [Step::Elem(o)] = plan.steps[..] else {
                        continue;
                    };
                    if plan.hops != 0 || !done.get(&(t, o)).copied().unwrap_or(false) {
                        continue;
                    }
                    let over = self.outlined(t).elems[c.index()]
                        .component_type
                        .over_iterations()
                        .expect("a shape");
                    crate::compile::read::record_read(&mut self.work.reads, t, c, ep);
                    self.make_over_iterations(t, c, over);
                    done.insert((t, c), true);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        done.retain(|&(t, e), over| {
            *over && matches!(self.outlined(t).elems[e.index()].body, Body::Repeat { .. })
        });
        if !done.is_empty() {
            self.aim_extends_at_iterations(&done);
        }
    }

    /// What extends a vertex of a shape now over a repeat's points
    /// (`extend="$pl.vertices[2]"`), planned when it was a static shape
    /// with a list, extends the point of that iteration, or a coordinate
    /// of it, as `$r[2]` is (#4852).
    fn aim_extends_at_iterations(&mut self, done: &HashMap<(TemplateId, ElemId), bool>) {
        use crate::components::PropAt;
        for t in 0..self.settled.templates.len() {
            let t = TemplateId::from_index(t);
            for x in ElemId::below(self.outlined(t).elems.len()) {
                let Some(p) = self.outlined(t).elems[x.index()].extend else {
                    continue;
                };
                let (k, coord) = match self.ar.refs[p.index()].prop.map(|rp| rp.sel) {
                    Some(PropSel::At(PropAt::Item(k))) => (k, None),
                    Some(PropSel::At(PropAt::Coord(k, j))) => (k, Some(["x", "y"][j])),
                    _ => continue,
                };
                let Some((st, se)) = self.rd().static_target(&self.ar, t, p) else {
                    continue;
                };
                if !done.get(&(st, se)).copied().unwrap_or(false) {
                    continue;
                }
                let item = self.outlined(st).elems[se.index()]
                    .component_type
                    .def()
                    .item;
                let prop = coord.and_then(|name| RefProp::named(item?.ty, name));
                let plan = self.ar.ref_mut(p);
                plan.steps.extend([
                    Step::Iter(IndexPlan::constant(k as i64)),
                    Step::Elem(ElemId::from_index(0)),
                ]);
                plan.prop = prop;
            }
        }
    }

    /// Settle shape `e` of template `t`, the shape its reference names
    /// first when that is one too; whether it is over a repeat's points.
    fn settle_over_iteration(
        &mut self,
        t: TemplateId,
        e: ElemId,
        done: &mut HashMap<(TemplateId, ElemId), bool>,
    ) -> bool {
        if let Some(&settled) = done.get(&(t, e)) {
            return settled;
        }
        // Not over iterations while it is being settled: a shape reached
        // again through its own reference is a cycle, which the check
        // reports of the static shape.
        done.insert((t, e), false);
        let ty = self.outlined(t).elems[e.index()].component_type;
        if let Some(over) = ty.over_iterations().filter(|o| o.def().item.is_none()) {
            let live = self.gives_live_points(t, e, over, done);
            if live {
                self.make_over_iterations(t, e, over);
                done.insert((t, e), true);
            }
            return live;
        }
        let over = self.over_iteration_source(t, e).and_then(|p| {
            let (st, se) = self.rd().static_target(&self.ar, t, p)?;
            // Another shape's vertices (`vertices="$pl.vertices"`): that
            // shape, where it is over a repeat's points too.
            if self.rd().names_a_shapes_vertices(&self.ar, t, p) {
                return self.settle_over_iteration(st, se, done).then_some(p);
            }
            // The points of a list whose length a value gives (a cobweb's
            // `vertices`, #2989): a vertex for each it has.
            let own = self.outlined(t).elems[e.index()].component_type;
            if own.is_graphical()
                && (self.rd().names_live_points(&self.ar, t, p)
                    || self.rd().names_points_as_math(&self.ar, t, p))
            {
                return (!self.tables[st.index()].is_box(se)).then_some(p);
            }
            if self.ar.refs[p.index()].prop.is_some() || self.tables[st.index()].is_box(se) {
                return None;
            }
            let source_ty = self.outlined(st).elems[se.index()].component_type;
            if source_ty.over_iterations().is_some() {
                self.settle_over_iteration(st, se, done);
            }
            let ty = self.outlined(t).elems[e.index()].component_type;
            let item = ty.over_iterations()?.def().item?.ty;
            // A collect of points whose count a repeat, a choice or an
            // action decides (#3847): a point per component gathered. One
            // counted by its source leaves the static shape, which reads
            // each (`SourceReader::collect_points`).
            if let Body::Collect { component_type, .. } = self.outlined(st).elems[se.index()].body {
                let rd = Reader::new(self.dast, &self.settled);
                return (component_type == item
                    && rd.gathered_count(&mut self.ar, st, se).is_none())
                .then_some(p);
            }
            let one = self.rd().point_per_iteration(st, se, item).is_some();
            // Several an iteration, of a shape (#4852).
            let rd = Reader::new(self.dast, &self.settled);
            (one || own.is_graphical() && rd.names_repeat_of_several_points(&mut self.ar, t, p))
                .then_some(p)
        });
        let Some(p) = over else {
            return false;
        };
        let ty = self.outlined(t).elems[e.index()].component_type;
        let over = ty.over_iterations().expect("a shape");
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        self.make_over_iterations(t, e, over);
        done.insert((t, e), true);
        true
    }

    /// Whether curve `e` of template `t` goes through points whose count a
    /// value gives (#5262): a repeat's, a list's or a collect's, named last
    /// in its `through`, alone or after points the DoenetML counts; or
    /// extends one that does, writing no `through` of its own.
    fn gives_live_points(
        &mut self,
        t: TemplateId,
        e: ElemId,
        over: ComponentType,
        done: &mut HashMap<(TemplateId, ElemId), bool>,
    ) -> bool {
        if self.tables[t.index()].is_box(e) {
            return false;
        }
        let el = &self.outlined(t).elems[e.index()];
        let (node, name_scope, extend) = (el.node, el.name_scope, el.extend);
        if node == NodeId::NONE {
            return false;
        }
        let d = self.dast;
        let Some(a) = d.attr_peek(node, "through") else {
            return extend.is_some_and(|p| {
                let Some((st, se)) = self.rd().static_target(&self.ar, t, p) else {
                    return false;
                };
                let source = self.outlined(st).elems[se.index()].component_type;
                self.ar.refs[p.index()].prop.is_none()
                    && (source == over
                        || source.over_iterations() == Some(over)
                            && self.settle_over_iteration(st, se, done))
            });
        };
        let kids = d.attr_children(a).iter().rev();
        let last = kids
            .copied()
            .find(|&n| d.kind(n) != NodeKind::Text || !d.str(n).trim().is_empty());
        let Some(m) = last.filter(|&m| d.kind(m) == NodeKind::Macro) else {
            return false;
        };
        let rd = Reader::new(self.dast, &self.settled);
        let Ok(p) = rd.plan_ref_naming(&mut self.ar, t, name_scope, m) else {
            return false;
        };
        // A list of a repeat's points, settled first.
        if let Some((st, se)) = rd.static_target(&self.ar, t, p)
            && (self.outlined(st).elems[se.index()].component_type)
                .over_iterations()
                .is_some()
        {
            self.settle_over_iteration(st, se, done);
        }
        let rd = Reader::new(self.dast, &self.settled);
        let live = rd.names_live_points(&self.ar, t, p)
            || rd.names_points_as_math(&self.ar, t, p)
            || rd.names_repeat_of_points(&self.ar, t, p)
                && rd.repeat_iteration_points(&mut self.ar, t, p).is_none()
            // Of several points an iteration, each in turn (#4852).
            || rd.names_repeat_of_several_points(&mut self.ar, t, p)
            // One counted by its source is read as the points it gathers.
            || matches!(
                rd.collect_points(&mut self.ar, t, p, node),
                crate::compile::read::CollectPoints::Live
            ) && (rd.static_target(&self.ar, t, p))
                .is_some_and(|(st, se)| rd.gathered_count(&mut self.ar, st, se).is_none())
            // A shape's over a repeat's points.
            || rd.names_a_shapes_vertices(&self.ar, t, p)
                && (rd.static_target(&self.ar, t, p)).is_some_and(|(st, se)| {
                    let body = &self.outlined(st).elems[se.index()].body;
                    matches!(body, Body::Repeat { .. })
                });

        let boxed = (self.rd().static_target(&self.ar, t, p))
            .is_some_and(|(st, se)| self.tables[st.index()].is_box(se));
        if live && !boxed {
            crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        }
        live && !boxed
    }

    /// The one reference shape `e` of template `t` reads its vertices
    /// from: its `vertices` when they are one reference and nothing else,
    /// else what it extends when it gives no `vertices`; for a list of
    /// points, the reference it extends or its content is
    /// (`<list type="point">$rp.vertices</list>`).
    fn over_iteration_source(&mut self, t: TemplateId, e: ElemId) -> Option<RefId> {
        if self.tables[t.index()].is_box(e) {
            return None;
        }
        let el = &self.outlined(t).elems[e.index()];
        let (node, name_scope, extend) = (el.node, el.name_scope, el.extend);
        if node == NodeId::NONE {
            return None;
        }
        let d = self.dast;
        // A list, which its content gives: a shape lists its points too,
        // but by an attribute.
        if el.component_type.def().children.kind == crate::components::ChildrenKind::List
            && extend.is_none()
        {
            // `maxNumber` cuts a list of its own pieces alone.
            if d.attr_peek(node, "maxNumber").is_some() {
                return None;
            }
            let m = self.one_reference_content(node)?;
            let rd = Reader::new(self.dast, &self.settled);
            let p = rd.plan_ref_naming(&mut self.ar, t, name_scope, m).ok()?;
            // A shape is no point itself (`$rp`); its vertices are named.
            let shape = self
                .rd()
                .static_target(&self.ar, t, p)
                .is_some_and(|(st, se)| {
                    let ty = self.outlined(st).elems[se.index()].component_type;
                    ty.def().items_named.is_some() && !ty.lists_points()
                });
            let vertices = self.rd().names_all_items(&self.ar, t, p).is_some()
                || self.rd().names_a_shapes_vertices(&self.ar, t, p);
            return (!shape || vertices).then_some(p);
        }
        match d.attr_peek(node, "vertices") {
            Some(a) => {
                let rd = Reader::new(self.dast, &self.settled);
                // Its one reference, or a repeat of points a value counts
                // beside other points (#4852).
                let m = match rd.single_macro(a) {
                    Some(m) => m,
                    None => rd.repeat_among_points(&mut self.ar, t, name_scope, a)?,
                };
                rd.plan_ref_naming(&mut self.ar, t, name_scope, m).ok()
            }
            None => extend,
        }
    }

    /// Make element `e` of template `t` a shape over a repeat's points of
    /// type `over`, with a body holding its item, a point; a curve, which
    /// has none, with a list of a live length.
    fn make_over_iterations(&mut self, t: TemplateId, e: ElemId, over: ComponentType) {
        let el = &mut self.outlined_mut(t).elems[e.index()];
        el.component_type = over;
        el.planned_as = over;
        let Some(item) = over.def().item.map(|i| i.ty) else {
            return;
        };
        let sub = self.push_template(Some((t, e)));
        let it = self.add_synthetic(sub, item, StrId::NONE);
        self.outlined_mut(sub).children = vec![Child::Elem(it)];
        self.outlined_mut(t).elems[e.index()].body = Body::Repeat { template: sub };
    }
}
