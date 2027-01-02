//! A shape over a repeat's points (ADR 0075): the machinery that plans a
//! `<polyline>` or `<polygon>` outlining settled over a structural
//! sequence of points. Its count aliases the source's count, and its item,
//! one point per iteration, aliases the point of that iteration of the
//! source (or the point of that place a collect gathers, #3847), so a request on a vertex writes the point it is.

use super::Planning;
use crate::compile::*;
use crate::components::geometry::polygon::{pivot, rotates_about_point};
use crate::components::prop::polygon::attr;
use crate::program::RigidOpts;

/// Whether a shape may be dilated, as `allowDilation` reads back, and, of a
/// rigid or similar one, how it moves, the point it turns about, and how far
/// it may shrink.
type Moves = (bool, Option<(RigidOpts, [Source; 2], f64)>);

/// Planning, a shape over a repeat's points. Reads its own row and its
/// source's (the referent of its one reference), never another element's
/// plan (ADR 0029). What it sets of its own table it finds by its type's
/// declarations: its count is the structural prop, its item the declared
/// one.
impl Planning<'_> {
    /// An info at load at shape `e`'s `vertices` where they read what a
    /// reader enters (a list input, `vertices="$i"`): while that isn't
    /// coordinates, the shape isn't drawn (DIAGNOSTICS-2.9, #5180), as its
    /// type's planner says of vertices written otherwise.
    fn info_vertices_from_input(&mut self, t: TemplateId, e: ElemId) {
        let row = self.rd.own_row(t, e);
        let (node, scope, tag) = (row.node, row.name_scope, row.component_type.tag());
        let d = self.rd.dast;
        if node == NodeId::NONE || d.kind(node) != crate::dast::NodeKind::Element {
            return;
        }
        let Some(a) = d.attr(node, "vertices") else {
            return;
        };
        if !self.rd.values_read_an_input(t, scope, d.attr_children(a)) {
            return;
        }
        let mut info = crate::diagnostics::Diagnostic::info(
            "cells-position-from-input",
            Some(node),
            format!(
                "`vertices` is read from what a reader enters: while that isn't coordinates, this `<{tag}>` isn't drawn"
            ),
        );
        info.args = crate::diagnostics::texts(vec![
            ("attribute", "vertices".to_string()),
            ("componentType", tag.to_string()),
        ]);
        info.attribute = Some("vertices".to_string());
        self.ar.report(info);
    }

    /// Shape `e` of template `t`: its count and drag flags, and its item.
    pub(super) fn plan_over_iterations(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let source = self.over_iterations_source(t, e)?;
        let beside = self.points_beside(t, e, source)?;
        let moves = self.moves_over_iterations(t, e, false)?;
        self.plan_over(t, e, source, beside, moves, false)
    }

    /// Clone `e` of template `t`, in a copy, of shape `original`: its props
    /// are the original's, planned as any copy's; its item, which is no
    /// clone, is the point of the clone's own source, what the copies
    /// `maps` make of the original's (#4852).
    pub(super) fn plan_copied_over_iterations(
        &mut self,
        t: TemplateId,
        e: ElemId,
        original: (TemplateId, ElemId),
        maps: Vec<CopyMap>,
    ) -> Result<()> {
        let (wt, w) = original;
        // The original warns where it is written, once.
        let warnings = self.ar.warnings.len();
        let source = self.over_iterations_source(wt, w)?;
        let (mut before, mut after) = self.points_beside(wt, w, source)?;
        self.ar.warnings.truncate(warnings);
        let mut remap = super::remap::Remap::new(*self.rd, maps, true);
        let source = remap.reference(&mut self.ar, source);
        for p in before.iter_mut().chain(&mut after) {
            if let GivenPoint::Ref(q) = p {
                *q = remap.reference(&mut self.ar, *q);
            }
        }
        let moves = self.moves_over_iterations(wt, w, true)?;
        self.plan_over(t, e, source, (before, after), moves, true)
    }

    /// [`Self::plan_over_iterations`], over what `source` names with the
    /// points before and after it; of the item alone where the shape's
    /// props are `planned`.
    fn plan_over(
        &mut self,
        t: TemplateId,
        e: ElemId,
        source: RefId,
        (before, after): (Vec<GivenPoint>, Vec<GivenPoint>),
        (dilates, rigid): Moves,
        planned: bool,
    ) -> Result<()> {
        let internal = || Error::Internal("a shape over a repeat's points names one".into());
        // Another shape's vertices, named (`$pl.vertices`): that shape's
        // points, each of its iterations'.
        let a_shapes = self.rd.names_a_shapes_vertices(&self.ar, t, source);
        let source = if a_shapes {
            let mut shape = self.ar.refs[source.index()].clone();
            shape.prop = None;
            self.ar.push_ref(shape)
        } else {
            source
        };
        let own_ty = self.rd.own_row(t, e).component_type;
        let (Some(StructureKind::Repeat { count: own_count }), Some(item)) =
            (own_ty.structure_kind(), own_ty.def().item)
        else {
            return Err(internal());
        };
        let item_ty = item.ty;
        // Only a list input's entries can be no coordinates: a repeat's or
        // a collect's points reach an input by their count alone, which
        // the shape follows.
        // So can a list's that holds one (`<list>$i</list>`, #5779), and
        // those of a list written for the attribute, which may.
        let of_input_list = self.ar.refs[source.index()].prop.is_none()
            && (self.rd.static_target(&self.ar, t, source)).is_some_and(|(st, se)| {
                self.rd.list_of_a_list_input(&self.ar, st, se)
                    || (self.rd.dast).is_written_for_attribute(self.rd.referent_row(st, se).node)
            });
        if self.rd.names_list_input(&self.ar, t, source) || of_input_list {
            self.info_vertices_from_input(t, e);
        }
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
        // Points written before and after a repeat's (#4852): each a vertex
        // of its own, which the item picks by its iteration.
        let extra = before.len() + after.len();
        // The points each iteration of a repeat holds (#4852).
        let each = self.rd.points_per_iteration(st, se, item_ty);
        let several = each.as_ref().map_or(1, Vec::len);
        if extra + several > usize::from(u8::MAX) {
            return Err(Error::Unsupported(format!(
                "a polygon with more than {} vertices beside a repeat's, and in each of its iterations",
                u8::MAX
            )));
        }
        // Its point of iteration `i`: a repeat's iteration's, or the `i`-th
        // a collect gathers (#3847); the repeat's `i - before` past the
        // points before it, or the iteration that one is in, of several
        // points each.
        let skip = before.len() as i64;
        let this = IndexPlan {
            terms: match (several, skip) {
                (1, 0) => vec![IndexTerm::Iter(0)],
                (1, _) => vec![IndexTerm::Iter(0), IndexTerm::Const(-skip)],
                _ => vec![IndexTerm::Holding(Holding {
                    hops: 0,
                    skip,
                    each: several as i64,
                })],
            },
        };
        // Or entry `i` of a list of points whose length a value gives, two
        // coordinates each (a cobweb's `vertices`, #2989).
        let live_list = self.rd.names_live_points(&self.ar, t, source);
        // Or entry `i` of one math that is a list of points (`$f.maxima`).
        let as_math = self.rd.names_points_as_math(&self.ar, t, source);
        if extra > 0
            && (as_math
                || live_list
                || matches!(self.rd.referent_row(st, se).body, Body::Collect { .. }))
        {
            return Err(crate::compile::read::repeat_beside_points("vertices"));
        }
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
            // Past the others, or of several, each a path of its own.
            let point = match &each {
                Some(points) => points[0],
                None => self
                    .rd
                    .point_per_iteration(st, se, item_ty)
                    .ok_or_else(internal)?,
            };
            (count, vec![Step::Iter(this), Step::Elem(point)])
        };
        // Its own table: the count, and the drag flags the source has
        // (another shape's), else draggable.
        let mut props = vec![Source::absent(); own_ty.prop_defs().len()];
        // Its points' values, wired by the build from its iterations, as
        // any collection's are (ADR 0032, decision 4; #5629).
        for (pi, def) in own_ty.prop_defs().iter().enumerate() {
            if let crate::components::PropFrom::Aggregate(a) = def.from {
                props[pi] = Source::aggregate(a);
            }
        }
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
        // With points beside the repeat's: as many more, and each of
        // theirs held after its props, as written (a literal a reader may
        // move) or as the point it names. Of several an iteration, that
        // many times the repeat's count.
        let mut n_at = 0;
        let mut beside_at = Vec::with_capacity(extra);
        let mut moved: HashMap<GivenId, Port> = HashMap::default();
        if extra > 0 || several > 1 {
            let mut source_count = std::mem::replace(&mut props[own_count], Source::absent());
            if several > 1 {
                let at = props.len();
                props.push(source_count);
                props.push(Source::constant(several as f64));
                source_count =
                    Source::computed(OpSpec::Mul, vec![Port::table(at), Port::table(at + 1)]);
            }
            n_at = props.len();
            props.push(source_count);
            props.push(Source::constant(extra as f64));
            props[own_count] =
                Source::computed(OpSpec::Add, vec![Port::table(n_at), Port::table(n_at + 1)]);
            for (k, p) in before.iter().chain(&after).enumerate() {
                beside_at.push(props.len());
                for j in 0..2 {
                    // One a request writes is saved, by its place among
                    // them (`_vertices3`).
                    let c = p.coord(j);
                    if matches!(
                        c,
                        Source::Leaf(Leaf::Given(..)) | Source::Flow(Flow::Symbol(_))
                    ) {
                        let id = GivenId::Attr(attr::vertices, (2 * k + j) as u32);
                        moved.insert(id, Port::table(props.len()));
                    }
                    props.push(c);
                }
            }
        }
        for name in ["draggable", "verticesDraggable", "allowReflection"] {
            let Some(port) = own_ty.prop_index(name) else {
                continue;
            };
            props[port] = if source_ty.prop_index(name).is_some() {
                Source::reference(self.rd.plan_with_prop(&mut self.ar, t, source, name)?)
            } else {
                Source::constant(1.0)
            };
        }
        // A rigid one's shape after its props, over the coordinates its
        // iterations are given (#4852).
        let is_rigid = rigid.is_some();
        // How it may move, as `rigid` decides it over what is written.
        for (name, set) in [
            ("preserveSimilarity", rigid.is_some()),
            ("allowDilation", dilates),
        ] {
            if let Some(port) = own_ty.prop_index(name) {
                props[port] = Source::constant(f64::from(u8::from(set)));
            }
        }
        if let Some((mut opts, about, min_shrink)) = rigid {
            // A point beside the repeat's may read what counts them
            // (`($n,5)`): a drag that would change it is refused.
            opts.counted = extra > 0;
            props.push(Source::aggregate(crate::components::Aggregate {
                op: crate::components::AggOp::Rigid(opts),
                over: crate::components::Collection::Iterations,
            }));
            props.extend(about);
            props.push(Source::constant(min_shrink));
            if opts.counted {
                props.push(Source::alias(Arg::Own(Port::table(own_count))));
            }
        }
        let plan = &mut self.tables[t.index()].plans[e.index()];
        if !planned {
            plan.props = props;
            if !moved.is_empty() {
                self.planned.given.insert((t, e), moved);
            }
        }
        // A list shows its points by their own settings after its own
        // (LISTS-1.5). A shape's have none, and are hidden only as points
        // drawn beside it.
        if !planned && !a_shapes && own_ty.lists_iterations_points() {
            plan.entry_elems = vec![(0, EntryOf::Piece(source))];
        }
        if !planned {
            self.plan_shape_flags(t, e)?;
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
        let mut coord = |name: &'static str, nth: usize| {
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
            let mut steps = steps.clone();
            if let Some(points) = &each
                && let Some(last) = steps.last_mut()
            {
                *last = Step::Elem(points[nth]);
            }
            Source::reference(self.ar.push_ref(RefPlan::made(
                base.hops + 1,
                steps,
                RefProp::named(item_ty, name),
                RefDisplay::Spelled(format!("({shown}[i]).{name}").into()),
            )))
        };
        // Of each point an iteration holds: its coordinates, as many as it
        // has (#2989).
        let mut of_repeat = ["x", "y", "z", "numDimensions", "x4"]
            .map(|name| (0..several).map(|nth| coord(name, nth)).collect::<Vec<_>>());
        // Past the points before the repeat's and before those after it,
        // the repeat's; else the one written there, which a request on the
        // vertex writes (`Choose`, #4852).
        let [x, y, z, dims, x4] = if extra == 0 && several == 1 {
            of_repeat.map(|mut one| one.remove(0))
        } else {
            let own_port = |ar: &mut Arenas, at: usize| {
                Source::reference(ar.push_ref(RefPlan::made(
                    1,
                    vec![Step::Elem(e)],
                    Some(RefProp::of(own_ty, PropSel::At(PropAt::Position(at)))),
                    RefDisplay::Spelled(shown.to_string().into()),
                )))
            };
            // Which of them are a point named whole (`$A`).
            let named: Vec<Option<RefId>> = before
                .iter()
                .chain(&after)
                .map(|p| match p {
                    GivenPoint::Ref(q)
                        if self.ar.refs[q.index()].prop.is_none()
                            && self.rd.static_target(&self.ar, t, *q).is_some_and(
                                |(qt, qe)| self.rd.referent_row(qt, qe).component_type == item_ty,
                            ) =>
                    {
                        Some(*q)
                    }
                    _ => None,
                })
                .collect();
            let i = wiring.hidden(Source::Leaf(Leaf::Scope(ScopeConst::IterIndex)));
            let n = wiring.hidden(own_port(&mut self.ar, n_at));
            let b = before.len() as f64;
            let b0 = wiring.hidden(Source::constant(b));
            let b1 = wiring.hidden(Source::constant(b + 1.0));
            let bn = wiring.hidden(Source::computed(OpSpec::Add, vec![b0, n]));
            // With `n` points of the repeat's, `m` an iteration, and
            // r = (i - b - 1) mod m:
            // choice = i - [b < i](i - b - 1 - r) + [b + n < i](i - b - n + m - 1 - r)
            let past_before = wiring.hidden(Source::computed(OpSpec::Lt, vec![b0, i]));
            let mut d1 = wiring.hidden(Source::computed(OpSpec::Sub, vec![i, b1]));
            let mut d2 = wiring.hidden(Source::computed(OpSpec::Sub, vec![i, bn]));
            if several > 1 {
                let m = wiring.hidden(Source::constant(several as f64));
                let r = wiring.hidden(Source::computed(OpSpec::Mod, vec![d1, m]));
                d1 = wiring.hidden(Source::computed(OpSpec::Sub, vec![d1, r]));
                let last = wiring.hidden(Source::constant(several as f64 - 1.0));
                let rest = wiring.hidden(Source::computed(OpSpec::Sub, vec![last, r]));
                d2 = wiring.hidden(Source::computed(OpSpec::Add, vec![d2, rest]));
            }
            let t1 = wiring.hidden(Source::computed(OpSpec::Mul, vec![past_before, d1]));
            // `n` reaches it once, so a request on a vertex that reads the
            // count (`($n,5)`) isn't refused for it: of one point an
            // iteration, `max(i - b - n, 0)`; of several, picked.
            let zero = wiring.hidden(Source::constant(0.0));
            let t2 = if several == 1 {
                Source::computed(OpSpec::Max, vec![d2, zero])
            } else {
                let past_repeat = wiring.hidden(Source::computed(OpSpec::Lt, vec![bn, i]));
                let past = wiring.hidden(Source::computed_k(OpSpec::Add, past_repeat, 1.0));
                Source::computed(
                    OpSpec::Vec(crate::program::VecOp::Choose { n: 2 }),
                    vec![past, zero, d2],
                )
            };
            let t2 = wiring.hidden(t2);
            let c0 = wiring.hidden(Source::computed(OpSpec::Sub, vec![i, t1]));
            let choice = wiring.hidden(Source::computed(OpSpec::Add, vec![c0, t2]));
            let mut pick = |of: usize, j: Option<usize>, other: f64| {
                let mids: Vec<Port> = std::mem::take(&mut of_repeat[of])
                    .into_iter()
                    .map(|src| wiring.hidden(src))
                    .collect();
                let mut args = vec![choice];
                for (k, &at) in beside_at.iter().enumerate() {
                    if k == before.len() {
                        args.extend(&mids);
                    }
                    let branch = match (j, named[k]) {
                        // A point named whole: that point's coordinate,
                        // which a request writes.
                        (Some(j), Some(q)) => {
                            let mut plan = self.ar.refs[q.index()].clone();
                            plan.hops += 1;
                            Source::coord(self.ar.push_ref(plan), j)
                        }
                        (Some(j), None) => own_port(&mut self.ar, at + j),
                        (None, _) => Source::constant(other),
                    };
                    args.push(wiring.hidden(branch));
                }
                if before.len() == extra {
                    args.extend(&mids);
                }
                Source::computed(
                    OpSpec::Vec(crate::program::VecOp::Choose {
                        n: (extra + several) as u8,
                    }),
                    args,
                )
            };
            [
                pick(0, Some(0), 0.0),
                pick(1, Some(1), 0.0),
                pick(2, None, NO_VALUE),
                pick(3, None, 2.0),
                pick(4, None, NO_VALUE),
            ]
        };
        // A rigid shape's vertices are its instruction's outputs over them.
        let [x, y] = [x, y].map(|given| {
            if !is_rigid {
                return given;
            }
            let port = wiring.hidden(given);
            Source::aggregate(crate::components::Aggregate {
                op: crate::components::AggOp::RigidVertex {
                    given: crate::limits::two_bytes(port.index()),
                },
                over: crate::components::Collection::Iterations,
            })
        });
        let x4 = Wire::from(x4);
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
            open: Wire::constant(0.0),
        });
        self.tables[sub.index()].plans[0].props = wiring.finish().0;
        // Held as what is written inside a container is, by its `fixed`,
        // and its flags read by what extends it.
        self.tables[sub.index()].plans[0].hold = self.plan_hold(sub, ElemId::from_index(0))?;
        Ok(())
    }

    /// The flags written on shape `e` itself, over its source's: whether it
    /// may be dragged, and reflected, a literal or a reference (#4852).
    fn plan_shape_flags(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let row = self.rd.own_row(t, e);
        let (node, ty) = (row.node, row.component_type);
        for name in ["draggable", "verticesDraggable", "allowReflection"] {
            let Some(port) = ty.prop_index(name) else {
                continue;
            };
            let written = (node != NodeId::NONE)
                .then(|| self.rd.dast.attr(node, name))
                .flatten();
            let flag = match written {
                Some(a) if self.rd.attr_text(a).is_none() => {
                    self.echo_reference(t, e, a, name, Some(ValueKind::Boolean))?
                }
                Some(_) => Source::constant(f64::from(u8::from(self.rd.attr_flag(node, name)))),
                None => continue,
            };
            self.tables[t.index()].plans[e.index()].props[port] = flag;
        }
        Ok(())
    }

    /// How shape `e` of template `t` moves where it is written `rigid` or
    /// `preserveSimilarity`, the point it turns about (absent, unless it
    /// names one) and how far it may shrink, as a polygon of points written
    /// out reads them (`plan_vertices`). Of a
    /// shape whose props are `planned`, no point. A setting that isn't
    /// written as a value is left unread, so it is refused where it is.
    fn moves_over_iterations(&mut self, t: TemplateId, e: ElemId, planned: bool) -> Result<Moves> {
        let row = self.rd.own_row(t, e);
        let (node, scope, draws) = (
            row.node,
            row.name_scope,
            row.component_type.def().renders == crate::components::Renders::InGraph,
        );
        let d = self.rd.dast;
        if !draws || node == NodeId::NONE || d.kind(node) != crate::dast::NodeKind::Element {
            return Ok((true, None));
        }
        let rd = *self.rd;
        let text = |name: &str| {
            let text = d.attr_peek(node, name).and_then(|a| rd.attr_text(a))?;
            d.attr(node, name);
            Some(text)
        };
        let flag = |name: &str, unwritten: bool| {
            text(name).map_or(unwritten, |s| {
                s.trim().is_empty() || s.trim().eq_ignore_ascii_case("true")
            })
        };
        let number = |name: &str, unwritten: f64| {
            text(name)
                .and_then(|s| s.trim().parse().ok())
                .unwrap_or(unwritten)
        };
        let (rigid, similar) = (flag("rigid", false), flag("preserveSimilarity", false));
        let (dilate, rotate) = (flag("allowDilation", true), flag("allowRotation", true));
        let translate = flag("allowTranslation", true);
        let (vertex, min_shrink) = (number("rotationVertex", 1.0), number("minShrink", 0.1));
        let around = text("rotateAround").unwrap_or_default();
        let about = match d.attr(node, "rotationCenter") {
            Some(a) if (rigid || similar) && rotates_about_point(&around) => Some(a),
            _ => None,
        };
        if !rigid && !similar {
            return Ok((dilate, None));
        }
        let opts = RigidOpts {
            dilate: !rigid && dilate,
            rotate,
            translate,
            pivot: pivot(&around, vertex, about.is_some()),
            counted: false,
        };
        let mut center = [Source::absent(), Source::absent()];
        if let Some(a) = about.filter(|_| !planned) {
            let points = rd.plan_point_list(
                &mut self.ar,
                t,
                scope,
                node,
                a,
                PointDims::Planar,
                false,
                None,
            )?;
            if let [p] = &points[..] {
                center = [p.coord(0), p.coord(1)];
            }
        }
        Ok((opts.dilate, Some((opts, center, min_shrink))))
    }

    /// The points shape `e` of template `t` writes before and after
    /// `source`, a repeat of points a value counts, in its `vertices`
    /// (#4852); none where `source` is all they are.
    fn points_beside(
        &mut self,
        t: TemplateId,
        e: ElemId,
        source: RefId,
    ) -> Result<(Vec<GivenPoint>, Vec<GivenPoint>)> {
        let Elem {
            node,
            name_scope,
            cloned,
            ..
        } = *self.rd.own_row(t, e);
        let Some(a) = (!cloned && node != NodeId::NONE)
            .then(|| self.rd.dast.attr(node, "vertices"))
            .flatten()
            .filter(|&a| self.rd.single_macro(a).is_none())
        else {
            return Ok(Default::default());
        };
        let m = self.ar.refs[source.index()].node;
        let mut points = self.rd.plan_point_list(
            &mut self.ar,
            t,
            name_scope,
            node,
            a,
            PointDims::Planar,
            true,
            None,
        )?;
        let k = points
            .iter()
            .position(|p| matches!(p, GivenPoint::Ref(q) if self.ar.refs[q.index()].node == m))
            .ok_or_else(|| Error::Internal("the repeat among a shape's vertices".into()))?;
        let after = points.split_off(k + 1);
        points.pop();
        if points.len() + after.len() >= usize::from(u8::MAX) {
            return Err(Error::Unsupported(format!(
                "a polygon with more than {} vertices beside a repeat's",
                u8::MAX - 1
            )));
        }
        Ok((points, after))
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
                let m = match self.rd.single_macro(a) {
                    Some(m) => m,
                    None => self
                        .rd
                        .repeat_among_points(&mut self.ar, t, name_scope, a)
                        .ok_or_else(|| {
                            Error::Internal(
                                "a shape over a repeat's points has one reference".into(),
                            )
                        })?,
                };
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
