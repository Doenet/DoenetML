//! A shape over a repeat's points (ADR 0075): the machinery that plans a
//! `<polyline>` or `<polygon>` outlining settled over a structural
//! sequence of points. Its count aliases the source's count, and its item,
//! one point per iteration, aliases the point of that iteration of the
//! source (or the point of that place a collect gathers, #3847), so a request on a vertex writes the point it is.

use super::Planning;
use crate::compile::*;

/// Planning, a shape over a repeat's points. Reads its own row and its
/// source's (the referent of its one reference), never another element's
/// plan (ADR 0029). What it sets of its own table it finds by its type's
/// declarations: its count is the structural prop, its item the declared
/// one.
impl Planning<'_> {
    /// Shape `e` of template `t`: its count and drag flags, and its item.
    pub(super) fn plan_over_iterations(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let internal = || Error::Internal("a shape over a repeat's points names one".into());
        let own_ty = self.rd.own_row(t, e).component_type;
        let (Some(StructureKind::Repeat { count: own_count }), Some(item)) =
            (own_ty.structure_kind(), own_ty.def().item)
        else {
            return Err(internal());
        };
        let item_ty = item.ty;
        let source = self.over_iterations_source(t, e)?;
        // Entries of its own beside those it extends have no iteration.
        let row = self.rd.own_row(t, e);
        if row.extend.is_some() && row.node != NodeId::NONE && self.writes_content(row.node) {
            return Err(self.adds_to_live(source));
        }
        let (st, se) = self
            .rd
            .static_target(&self.ar, t, source)
            .ok_or_else(internal)?;
        let source_ty = self.rd.referent_row(st, se).component_type;
        // Its point of iteration `i`: a repeat's iteration's, or the `i`-th
        // a collect gathers (#3847).
        let this = IndexPlan {
            terms: vec![IndexTerm::Iter(0)],
        };
        // Or entry `i` of a list of points whose length a value gives, two
        // coordinates each (a cobweb's `vertices`, #2989).
        let live_list = self.rd.names_live_points(&self.ar, t, source);
        // Or entry `i` of one math that is a list of points (`$f.maxima`).
        let as_math = self.rd.names_points_as_math(&self.ar, t, source);
        let (count, to_point) = if as_math {
            (0, Vec::new())
        } else if live_list {
            (source_ty.live_len().ok_or_else(internal)?, Vec::new())
        } else if matches!(self.rd.referent_row(st, se).body, Body::Collect { .. }) {
            let gathered = crate::components::Collection::Gathered;
            (
                source_ty
                    .aggregate_prop(crate::components::AggOp::Count, gathered)
                    .ok_or_else(internal)?,
                vec![Step::Item(gathered, this)],
            )
        } else {
            let Some(StructureKind::Repeat { count }) = source_ty.structure_kind() else {
                return Err(internal());
            };
            let point = self
                .rd
                .point_per_iteration(st, se, item_ty)
                .ok_or_else(internal)?;
            (count, vec![Step::Iter(this), Step::Elem(point)])
        };
        // Its own table: the count, and the drag flags the source has
        // (another shape's), else draggable.
        let mut props = vec![Source::absent(); own_ty.prop_defs().len()];
        // That math, held after its props.
        let held = props.len();
        props[own_count] = if as_math {
            let id = self.ar.arena.push(Expr::Cell(source));
            self.ar.sym_text.insert(id, SymText::Leaf(source));
            props.push(Source::sym_expr(id, Post::None));
            Source::computed(OpSpec::Sym(SymKind::ListCount), vec![Port::table(held)])
        } else {
            let count_name = source_ty.prop_defs()[count].name;
            Source::reference(
                self.rd
                    .plan_with_prop(&mut self.ar, t, source, count_name)?,
            )
        };
        let node = self.rd.own_row(t, e).node;
        for name in ["draggable", "verticesDraggable"] {
            let Some(port) = own_ty.prop_index(name) else {
                continue;
            };
            // Written on the shape itself, as a literal: its own.
            let written = (node != NodeId::NONE)
                .then(|| self.rd.dast.attr(node, name))
                .flatten()
                .filter(|&a| self.rd.attr_text(a).is_some());
            props[port] = if written.is_some() {
                Source::constant(f64::from(u8::from(self.rd.attr_flag(node, name))))
            } else if source_ty.prop_index(name).is_some() {
                Source::reference(self.rd.plan_with_prop(&mut self.ar, t, source, name)?)
            } else {
                Source::constant(1.0)
            };
        }
        let plan = &mut self.tables[t.index()].plans[e.index()];
        plan.props = props;
        // A list shows its points by their own settings after its own
        // (LISTS-1.5).
        if own_ty.lists_iterations_points() {
            plan.entry_elems = vec![(0, EntryOf::Piece(source))];
        }
        // The item: the point of this iteration of the source, `$r[i]`'s
        // point, read from the shape's body.
        let Body::Repeat { template: sub } = self.rd.own_row(t, e).body else {
            return Err(internal());
        };
        let base = self.ar.refs[source.index()].clone();
        let mut steps = base.steps.clone();
        steps.extend(to_point);
        let shown = display_of(self.rd.dast, &base);
        let mut wiring = ElemWiring::of(item_ty);
        // Its point of the math: entry `i`, as a point of that entry reads.
        let entry = as_math.then(|| {
            let list = self.ar.push_ref(RefPlan::made(
                1,
                vec![Step::Elem(e)],
                Some(RefProp::of(own_ty, PropSel::At(PropAt::Position(held)))),
                RefDisplay::Spelled(shown.to_string().into()),
            ));
            let list = wiring.hidden(Source::reference(list));
            let k = wiring.hidden(Source::Leaf(Leaf::Scope(ScopeConst::IterIndex)));
            wiring.hidden(Source::computed(
                OpSpec::Sym(SymKind::ListItem),
                vec![list, k],
            ))
        });
        let mut coord = |name: &'static str| {
            if let Some(entry) = entry {
                let j = match name {
                    "x" => 1.0,
                    "y" => 2.0,
                    "z" => 3.0,
                    "x4" => 4.0,
                    _ => return Source::computed(OpSpec::Sym(SymKind::Count), vec![entry]),
                };
                let j = wiring.hidden(Source::constant(j));
                let of = wiring.hidden(Source::computed(
                    OpSpec::Sym(SymKind::Entry),
                    vec![entry, j],
                ));
                return Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![of]);
            }
            if live_list {
                let j = match name {
                    "x" => 1,
                    "y" => 2,
                    "z" | "x4" => return Source::constant(NO_VALUE),
                    _ => return Source::constant(2.0),
                };
                let mut plan = RefPlan::made(
                    base.hops + 1,
                    steps.clone(),
                    Some(RefProp::of(source_ty, PropSel::At(PropAt::List))),
                    RefDisplay::Spelled(format!("({shown}[i]).{name}").into()),
                );
                plan.entries = vec![
                    EntryIndex {
                        index: IndexPlan {
                            terms: vec![IndexTerm::Iter(0)],
                        },
                        width: 2,
                    },
                    EntryIndex {
                        index: IndexPlan::constant(j),
                        width: 1,
                    },
                ];
                return Source::reference(self.ar.push_ref(plan));
            }
            Source::reference(self.ar.push_ref(RefPlan::made(
                base.hops + 1,
                steps.clone(),
                RefProp::named(item_ty, name),
                RefDisplay::Spelled(format!("({shown}[i]).{name}").into()),
            )))
        };
        let (x, y) = (coord("x"), coord("y"));
        // As many coordinates as the source's point has (#2989).
        let (z, dims) = (coord("z"), coord("numDimensions"));
        let x4 = Wire::from(coord("x4"));
        wiring.set_planned(prop::point::Planned {
            x: Wire::from(x),
            y: Wire::from(y),
            // Drawn as the shape's vertex, never as a point of its own; a
            // list drawn as its points shows them (ADR 0091).
            hide: Wire::constant(
                if own_ty.def().renders == crate::components::Renders::InGraph {
                    1.0
                } else {
                    0.0
                },
            ),
            // Unconstrained and draggable (ADR 0080, ADR 0070).
            constraintUsed: Wire::constant(0.0),
            draggable: Wire::constant(1.0),
            z: Wire::from(z),
            numDimensions: Wire::from(dims),
            x4,
        });
        self.tables[sub.index()].plans[0].props = wiring.finish().0;
        Ok(())
    }

    /// The one reference shape `e` of template `t` reads its vertices from,
    /// as outlining settled it: its `vertices`, else what it extends, or,
    /// for a clone, its original.
    fn over_iterations_source(&mut self, t: TemplateId, e: ElemId) -> Result<RefId> {
        let Elem {
            node,
            name_scope,
            extend,
            cloned,
            ..
        } = *self.rd.own_row(t, e);
        let vertices = (!cloned)
            .then(|| self.rd.dast.attr(node, "vertices"))
            .flatten();
        match (vertices, extend) {
            (Some(a), _) => {
                let m = self.rd.single_macro(a).ok_or_else(|| {
                    Error::Internal("a shape over a repeat's points has one reference".into())
                })?;
                self.rd.plan_ref(&mut self.ar, t, name_scope, m)
            }
            (None, Some(p)) => Ok(p),
            // A list of points of one reference, its content.
            (None, None)
                if let Some(&m) = self
                    .rd
                    .dast
                    .children(node)
                    .iter()
                    .find(|&&n| self.rd.dast.kind(n) == crate::dast::NodeKind::Macro) =>
            {
                self.rd.plan_ref(&mut self.ar, t, name_scope, m)
            }
            (None, None) => Err(Error::Internal(
                "a shape over a repeat's points reads a reference".into(),
            )),
        }
    }
}
