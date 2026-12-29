//! Math at expansion: a math's source per instance, numeric (lowered to
//! operators over slots) or symbolic (an `Instantiate` over its leaves),
//! and whether a component's `expr` is a math cell at all.

use super::*;
use crate::compile::ir::expr::{Bracketed, LeafShape, splice_lists};
use crate::compile::ir::symbols::{SymbolOf, reaches_symbol};
use crate::components::values::math::{MAX_FORMS, WrittenForm, written_form};

/// Expand, math: a math's source per instance, numeric (lowered to operators
/// over slots) or symbolic (an `Instantiate` over its leaves).
impl<'c> Builder<'c> {
    /// A math cell from a template's math text: a constant handle when it has
    /// no cell leaves, an alias when it is one math leaf and nothing else,
    /// else an `Instantiate` over its leaves (each a number or a math cell).
    pub(in crate::build) fn sym_source(
        &mut self,
        expr: ExprId,
        post: Post,
        scope: ScopeId,
    ) -> Result<BuiltSource> {
        let compiled = self.compiled;
        let sym = compiled
            .plans
            .sym_text
            .get(&expr)
            .ok_or_else(|| Error::BadMath {
                text: format!("{:?}", self.compiled.plans.arena.get(expr)),
                reason: "no math text recorded".into(),
            })?;
        // Spelled only to parse once, or for an error.
        let text = || sym.spell(compiled.dast);
        if compiled.plans.arena.has_call(expr) {
            return Err(Error::BadMath {
                text: text(),
                reason: "clamp is for numeric math only".into(),
            });
        }
        // A constant expression is the same in every instance and every
        // build: made once per load (ADR 0028).
        let constant = (expr, post);
        if let Some(&h) = self.math_constants.get(&constant) {
            return Ok(BuiltSource::Const(h.to_value()));
        }
        let parsed;
        let tree = if let Some(cached) = compiled.plans.sym_trees.get(&expr) {
            cached.get_or_init(|| sym.parse_tree(compiled.dast, self.engine))
        } else {
            parsed = sym.parse_tree(compiled.dast, self.engine);
            &parsed
        };
        let tree = match tree {
            Ok(tree) => tree,
            // A relation, tuple or multi-argument function with no cell
            // leaves is a constant expression all the same (a `<boolean>`
            // comparing `(a, b)` with `(a, b)`).
            Err(reason) => match sym.parse_constant(compiled.dast, self.engine) {
                Ok(h) => return Ok(self.math_constant(constant, h)),
                Err(_) => {
                    return Err(Error::BadMath {
                        text: text(),
                        reason: reason.clone(),
                    });
                }
            },
        };
        let mut leaves = Vec::new();
        let tree = self.bind_leaves(tree, scope, &mut leaves)?;
        if leaves.is_empty() {
            let h = self.engine.import(&tree);
            return Ok(self.math_constant(constant, h));
        }
        if let (Tree::Cell { cell, math: true }, Post::None) = (&tree, post) {
            return Ok(BuiltSource::Alias(*cell));
        }
        // One reference to a value of several cells alone, read as the
        // tuple of them (a math input bound to a point, ADR 0089): the
        // tuple of its cells, whose inverse writes each (ADR 0064 §1), as
        // the template graph makes it.
        if let (Expr::Cell(_), Post::None, Tree::Shape(crate::sym::Shape::Tuple, xs)) =
            (compiled.plans.arena.get(expr), post, &tree)
            && xs.len() == leaves.len()
            && xs.iter().all(|x| matches!(x, Tree::Cell { .. }))
            && let Ok(n) = u8::try_from(leaves.len())
        {
            return Ok(self.op_source(OpSpec::Sym(SymKind::Tuple { n, kinds: 0 }), &leaves));
        }
        let template = SymTemplateId::from_index(self.sym_templates.len());
        let lone = matches!(tree, Tree::Cell { .. }) && !matches!(sym, SymText::Piece(_));
        self.sym_templates.push(tree);
        if leaves.len() > crate::limits::MAX_REFERENCES {
            return Err(Error::BadMath {
                text: text(),
                reason: format!("more than {} references", crate::limits::MAX_REFERENCES),
            });
        }
        Ok(self.planned_source(
            PlannedOp::Template {
                template,
                post,
                blank: false,
                lone,
            },
            &leaves,
        ))
    }

    /// The value prop of instance `inst` (of `component_type`) that stands
    /// for its expression prop `pi`, when it is a lowered `<math>`'s value
    /// of math text `expr`, as the template graph finds it.
    pub(in crate::build) fn lowered_value(
        &self,
        inst: Instance,
        component_type: crate::components::ComponentType,
        pi: usize,
        expr: ExprId,
    ) -> Option<usize> {
        let vp = component_type.value_of_expr(pi)?;
        let plan = self.compiled.plans.templates[inst.template.index()].plan(inst.elem);
        matches!(plan.props.get(vp), Some(Source::Flow(Flow::MathValue(x))) if *x == expr)
            .then_some(vp)
    }

    /// A lowered math's expression (ADR 0046): math text `expr` with
    /// `post`, made from its leaves only while slot `value` is missing, so
    /// a missing operand shows as the blank in it (`round(＿) + 1`). NaN,
    /// the numeric math's expression, for text with no leaf, a `clamp`
    /// (which the engine does not read), or text the engine does not
    /// parse: the value was lowered all the same.
    pub(in crate::build) fn blank_source(
        &mut self,
        expr: ExprId,
        post: Post,
        scope: ScopeId,
        value: SlotId,
    ) -> Result<BuiltSource> {
        self.lowered_text_source(expr, post, scope, Some(value))
    }

    /// A lowered math's text as written (#3471): math text `expr` with
    /// `post`, made from its leaves whatever its value, a math cell for
    /// its display alone. NaN where [`Self::blank_source`] is.
    pub(in crate::build) fn written_source(
        &mut self,
        expr: ExprId,
        post: Post,
        scope: ScopeId,
    ) -> Result<BuiltSource> {
        self.lowered_text_source(expr, post, scope, None)
    }

    /// [`Self::blank_source`] with `value`, else [`Self::written_source`].
    fn lowered_text_source(
        &mut self,
        expr: ExprId,
        post: Post,
        scope: ScopeId,
        value: Option<SlotId>,
    ) -> Result<BuiltSource> {
        let compiled = self.compiled;
        let Some(sym) = compiled.plans.sym_text.get(&expr) else {
            return Ok(BuiltSource::Const(f64::NAN));
        };
        // `round`, `floor`, `min` and `max` the engine reads; not `clamp`.
        if compiled.plans.arena.calls_outside_engine(expr) {
            return Ok(BuiltSource::Const(f64::NAN));
        }
        let parsed;
        let tree = if let Some(cached) = compiled.plans.sym_trees.get(&expr) {
            cached.get_or_init(|| sym.parse_tree(compiled.dast, self.engine))
        } else {
            parsed = sym.parse_tree(compiled.dast, self.engine);
            &parsed
        };
        let Ok(tree) = tree else {
            return Ok(BuiltSource::Const(f64::NAN));
        };
        let mut leaves: Vec<SlotId> = value.into_iter().collect();
        let tree = self.bind_leaves(tree, scope, &mut leaves)?;
        if leaves.len() == usize::from(value.is_some()) {
            return Ok(BuiltSource::Const(f64::NAN));
        }
        let template = SymTemplateId::from_index(self.sym_templates.len());
        self.sym_templates.push(tree);
        Ok(self.planned_source(
            PlannedOp::Template {
                template,
                post,
                blank: value.is_some(),
                lone: false,
            },
            &leaves,
        ))
    }

    /// Constant expression `constant` as imported (`h`), its post applied
    /// and kept for every later instance and build.
    fn math_constant(&mut self, constant: (ExprId, Post), h: crate::sym::Handle) -> BuiltSource {
        let h = constant.1.apply(self.engine, h);
        self.math_constants.insert(constant, h);
        BuiltSource::Const(h.to_value())
    }

    /// Rebind a parsed template's `cellN<plan>` leaves to slots: a math leaf
    /// where the reference names an expression, else a numeric leaf; a
    /// tuple or a list of them where it names a value of several cells, as
    /// the type pass settled it (ADR 0089). Distinct leaf slots are
    /// appended to `leaves`.
    fn bind_leaves(
        &mut self,
        t: &Tree<RefId>,
        scope: ScopeId,
        leaves: &mut Vec<SlotId>,
    ) -> Result<Tree<SlotId>> {
        let mut bound = |slot: SlotId, math: bool| {
            if !leaves.contains(&slot) {
                leaves.push(slot);
            }
            Tree::Cell { cell: slot, math }
        };
        // Whether a list in brackets is among the leaves (LISTS-2.9).
        let mut bracketed = false;
        // The slots that are a list's entries, counted in the tick, for the
        // shape around them.
        let among: std::cell::RefCell<Vec<SlotId>> = Default::default();
        let tree: Tree<SlotId> = t.try_expand_leaves(
            &mut |plan, _| -> Result<Tree<SlotId>> {
                let Some(&shape) = self.compiled.plans.leaf_shapes.get(&plan) else {
                    let (slot, math) = self.leaf_slot(plan, scope)?;
                    return Ok(bound(slot, math));
                };
                if let LeafShape::List { bracket, .. } = shape {
                    bracketed |= bracket != Bracketed::None;
                }
                // A list in one math cell in brackets: what they make of its
                // entries (LISTS-2.9).
                if let LeafShape::ListCell { bracket } = shape {
                    let (slot, _) = self.leaf_slot(plan, scope)?;
                    let tuple =
                        self.op_slot(OpSpec::Sym(SymKind::ListAmong { bracket }), &[slot], scope);
                    self.derived.insert(tuple, ValueType::Math);
                    self.typed_slots.push((tuple, ValueType::Math));
                    if bracket == Bracketed::Entry {
                        among.borrow_mut().push(tuple);
                    }
                    return Ok(bound(tuple, true));
                }
                // A capped list read whole: one value of its live entries.
                if let LeafShape::Live { width, bracket } = shape {
                    let slot = self.live_list(plan, scope, width, bracket)?;
                    if bracket == Bracketed::Entry {
                        among.borrow_mut().push(slot);
                    }
                    return Ok(bound(slot, true));
                }
                let mut slots = self.math_refs(plan, scope)?;
                slots.truncate(shape.cells_read(slots.len()));
                // A reference that names nothing, or a list of none, is the
                // missing value: the blank; but in brackets, what they make
                // of no items.
                if slots.iter().all(|&s| Some(s) == self.missing) {
                    if let Some(tree) = shape.empty() {
                        return Ok(tree);
                    }
                    let missing = self.missing_slot();
                    return Ok(bound(missing, false));
                }
                let cells = slots
                    .into_iter()
                    .map(|s| {
                        let math = self.math_target(s);
                        match math.or_else(|| self.lowered_form(s, scope)) {
                            Some(m) => bound(m, true),
                            None => bound(s, false),
                        }
                    })
                    .collect();
                Ok(match shape.tree(cells) {
                    Some(tree) => tree,
                    None => {
                        let missing = self.missing_slot();
                        bound(missing, false)
                    }
                })
            },
            &|slot| among.borrow().contains(slot),
        )?;
        if !bracketed {
            return Ok(tree);
        }
        let missing = self.missing_slot();
        let used = std::cell::Cell::new(false);
        let blank = || {
            used.set(true);
            Tree::Cell {
                cell: missing,
                math: false,
            }
        };
        let tree = splice_lists(tree, &blank, &|slot| among.borrow().contains(slot));
        if used.get() && !leaves.contains(&missing) {
            leaves.push(missing);
        }
        Ok(tree)
    }

    /// The slots a `$ref` inside symbolic math names when it names a value
    /// of several (ADR 0089), none a string id.
    /// A capped list reference `plan` reads whole, as one math value: a
    /// `SymKind::LiveList` over its live length and its entries, `width`
    /// cells each (ADR 0041 decision 2); the missing value when it names
    /// no capped list.
    fn live_list(
        &mut self,
        plan: RefId,
        scope: ScopeId,
        width: u8,
        bracket: Bracketed,
    ) -> Result<SlotId> {
        let (target, prop) = self.resolve(plan, scope)?;
        // The type whose list it reads: the prop's, or the element's own
        // for a bare reference.
        let ty = self.type_named(&target);
        let of = match (&prop, ty) {
            (Some(p), Some(ty)) => Some((p.of, p.sel_on(ty))),
            (Some(p), None) => Some((p.of, Some(p.sel))),
            (None, Some(ty)) => Some((ty, ty.value_sel())),
            (None, None) => None,
        };
        let Some((of, sel, at)) = of.and_then(|(of, sel)| Some((of, sel, of.live_value(sel)?)))
        else {
            return Ok(self.missing_slot());
        };
        // Whether it is in angle brackets, where a flag says (#3428).
        let flag = match (bracket, of.angle_position()) {
            (Bracketed::Angled, Some(k)) => Some(self.part_of(&target, of, k, plan, scope)?),
            _ => None,
        };
        // A point's coordinates (#2989), every one it can have; else a
        // list's entries.
        let (entries, live) = match sel {
            Some(sel @ PropSel::Parts { .. }) => {
                self.coords_of(&target, of, sel, at, plan, scope)?
            }
            _ => {
                let entries = self.port_targets(target.clone(), prop, plan, None, scope)?;
                let live_prop = RefProp::of(of, PropSel::At(PropAt::Position(at)));
                let live = self.port_targets(target, Some(live_prop), plan, Some(1), scope)?;
                let Some(&live) = live.first() else {
                    return Ok(self.missing_slot());
                };
                (entries, live)
            }
        };
        let n = entries.len() / usize::from(width.max(1));
        let mut inputs = Vec::with_capacity(2 + entries.len());
        inputs.push(live);
        inputs.extend(entries);
        inputs.extend(flag);
        let spec = OpSpec::Sym(SymKind::LiveList {
            n: crate::limits::two_bytes(n),
            width,
            bracket,
            kinds: 0,
        });
        let slot = self.op_slot(spec, &inputs, scope);
        self.derived.insert(slot, ValueType::Math);
        self.typed_slots.push((slot, ValueType::Math));
        Ok(slot)
    }

    /// Every coordinate a point or a vector of type `of` can have, those of
    /// combined prop `sel` of what `target` names, and the count of those it
    /// has, at table position `at` (`ComponentType::live_value`, #2989).
    pub(super) fn coords_of(
        &mut self,
        target: &Resolved,
        of: crate::components::ComponentType,
        sel: PropSel,
        at: usize,
        plan: RefId,
        scope: ScopeId,
    ) -> Result<(Vec<SlotId>, SlotId)> {
        let mut parts = Vec::with_capacity(sel.parts().len());
        for &pi in sel.parts() {
            parts.push(self.part_of(target, of, usize::from(pi), plan, scope)?);
        }
        let live = self.part_of(target, of, at, plan, scope)?;
        Ok((parts, live))
    }

    /// The prop at table position `pi` of what `target`, of type `of`,
    /// names.
    fn part_of(
        &mut self,
        target: &Resolved,
        of: crate::components::ComponentType,
        pi: usize,
        plan: RefId,
        scope: ScopeId,
    ) -> Result<SlotId> {
        let part = RefProp::of(of, PropSel::At(PropAt::Position(pi)));
        let slots = self.value_targets(target.clone(), Some(part), plan, Some(1), scope)?;
        Ok(slots
            .first()
            .copied()
            .unwrap_or_else(|| self.missing_slot()))
    }

    /// What `prop` of `target` reads where it is the coordinates of a point
    /// or a vector whose count follows a value: every one it can have, and
    /// the count ([`coords_of`](Self::coords_of)). None for anything else.
    pub(super) fn live_coords(
        &mut self,
        target: &Resolved,
        prop: RefProp,
        plan: RefId,
        scope: ScopeId,
    ) -> Result<Option<(Vec<SlotId>, SlotId)>> {
        let Some(c) = self.component_named(target) else {
            return Ok(None);
        };
        let ty = self.components.component_type[c.index()];
        let Some(sel @ PropSel::Parts { .. }) = prop.sel_on(ty) else {
            return Ok(None);
        };
        let Some(at) = ty.live_parts(sel, crate::aggregate::AggregateTree::plan_props(self, c))
        else {
            return Ok(None);
        };
        self.coords_of(target, ty, sel, at, plan, scope).map(Some)
    }

    /// What `prop` of `target` reads where it is the coordinates of a point
    /// or a vector whose count follows a value, or whose brackets do: what
    /// makes the tuple of them, over the count, every one it can have
    /// ([`coords_of`](Self::coords_of)) and the flag that says which
    /// brackets (#3428). None for anything else.
    pub(super) fn made_coords(
        &mut self,
        target: &Resolved,
        prop: RefProp,
        plan: RefId,
        scope: ScopeId,
    ) -> Result<Option<(SymKind, Vec<SlotId>)>> {
        let Some(c) = self.component_named(target) else {
            return Ok(None);
        };
        let ty = self.components.component_type[c.index()];
        let Some(sel @ PropSel::Parts { .. }) = prop.sel_on(ty) else {
            return Ok(None);
        };
        let props = crate::aggregate::AggregateTree::plan_props(self, c);
        let Some((at, flag)) = ty.made_parts(sel, props) else {
            return Ok(None);
        };
        let (parts, live) = self.coords_of(target, ty, sel, at, plan, scope)?;
        let kind = SymKind::live_coords(parts.len(), flag.is_some());
        let mut inputs = vec![live];
        inputs.extend(parts);
        if let Some(k) = flag {
            inputs.push(self.part_of(target, ty, k, plan, scope)?);
        }
        Ok(Some((kind, inputs)))
    }

    /// The type of the component `target` names: an iteration's, its one
    /// component's; one an index chooses, any of them (they are of one
    /// type). None for one that names no one component.
    fn type_named(&self, target: &Resolved) -> Option<crate::components::ComponentType> {
        self.component_named(target)
            .map(|c| self.components.component_type[c.index()])
    }

    /// The component [`type_named`](Self::type_named) reads the type of.
    pub(super) fn component_named(&self, target: &Resolved) -> Option<CompIdx> {
        match target {
            Resolved::Comp(c) => Some(*c),
            Resolved::Iter(repeat, s) => match self.iteration_components(*repeat, *s)[..] {
                [one] => Some(one),
                _ => None,
            },
            Resolved::Chosen { items, .. } => items.iter().find_map(|x| self.component_named(x)),
            Resolved::Missing => None,
        }
    }

    fn math_refs(&mut self, plan: RefId, scope: ScopeId) -> Result<Vec<SlotId>> {
        let slots = self.resolve_ref(plan, scope, None)?;
        if slots.iter().any(|&s| self.value_type(s) == ValueType::Text) {
            let display = self.compiled.ref_display(plan);
            return Err(Error::UnsupportedFor {
                reason: "textInMath",
                message: format!("a text value (${display}) inside math"),
            });
        }
        Ok(slots)
    }

    /// The slot a `$ref` inside symbolic math names, and whether it holds
    /// an expression (then the slot is the referent's math cell). A text
    /// is the expression it writes, parsed in the tick (REFERENCES-2.2, ADR 0064
    /// §3), as the template graph binds it.
    fn leaf_slot(&mut self, plan: RefId, scope: ScopeId) -> Result<(SlotId, bool)> {
        let slot = self.one_ref(plan, scope)?;
        if self.value_type(slot) == ValueType::Text {
            let parse = self.compiled.plans.parse_of_text(plan);
            let parsed = self.op_slot(parse, &[slot], scope);
            return Ok((parsed, true));
        }
        if let Some(m) = self.math_target(slot) {
            return Ok((m, true));
        }
        Ok(match self.lowered_form(slot, scope) {
            Some(m) => (m, true),
            None => (slot, false),
        })
    }

    /// A lowered math whose `expr` or `value` is `slot`, as math that
    /// reads it holds it (math.content): its text as written beside its
    /// value, `$n^2` as `2^2`. None where it has no text but its number.
    /// As the template graph finds it.
    pub(in crate::build) fn lowered_form(
        &mut self,
        slot: SlotId,
        scope: ScopeId,
    ) -> Option<SlotId> {
        // One a cell chooses is the expression chosen (`chosen_targets`).
        if let Some(&chosen) = self.chosen_exprs.get(&slot) {
            return Some(chosen);
        }
        let (comp, value, written, expr) = self.lowered_ports(slot, MAX_FORMS)?;
        let [value, written, expr] = [value, written, expr].map(|pi| self.slot(comp, pi));
        Some(self.op_slot(
            OpSpec::Sym(SymKind::NumberAsWritten { symbolic: false }),
            &[value, written, expr],
            scope,
        ))
    }

    /// The `written` of `<math>$q</math>`, one reference: that of the
    /// lowered math it names, if it has one; with a `post` to apply, that
    /// of an entry of a math too (`<math simplify>$m.x</math>`), which is
    /// as written.
    pub(in crate::build) fn referent_form(
        &mut self,
        expr: ExprId,
        post: Post,
        scope: ScopeId,
    ) -> Option<SlotId> {
        let &crate::compile::ir::expr::Expr::Cell(p) = self.compiled.plans.arena.get(expr) else {
            return None;
        };
        if self.compiled.plans.leaf_shapes.contains_key(&p) {
            return None;
        }
        let slot = self.one_ref(p, scope).ok()?;
        let form = self.lowered_form(slot, scope);
        let comp = self.slot_comp[slot.index()];
        if form.is_some() || post == Post::None || comp == CompIdx::NONE {
            return form;
        }
        let ty = self.components.component_type[comp.index()];
        let entry = crate::components::values::math::form_ports(ty).is_some()
            && self.slots().port_of(comp, slot) >= ty.prop_defs().len()
            && self.value_type(slot) == ValueType::Number;
        entry.then(|| {
            self.op_slot(
                crate::components::values::math::NUMBER_AS_MATH,
                &[slot],
                scope,
            )
        })
    }

    /// The component `slot` is the expression or value of, with its
    /// `value`, `written` and `expr` ports, when it has a text as written.
    fn lowered_ports(
        &mut self,
        slot: SlotId,
        depth: u32,
    ) -> Option<(CompIdx, usize, usize, usize)> {
        let comp = self.slot_comp[slot.index()];
        if comp == CompIdx::NONE || depth == 0 {
            return None;
        }
        let ty = self.components.component_type[comp.index()];
        let pi = self.slots().port_of(comp, slot);
        let [value, written, expr] = crate::components::values::math::form_ports(ty)?;
        let i = self.comp_instance[comp.index()];
        if ![value, written, expr].contains(&pi) || self.is_symbolic(comp) {
            return None;
        }
        if i.is_none() {
            // What a conditional shows has one where a case's math does.
            let members = self.stand_ins.get(&comp)?.clone();
            let has = members.into_iter().any(|m| {
                let ty = self.components.component_type[m.index()];
                crate::components::values::math::form_ports(ty).is_some_and(|[value, ..]| {
                    let value = self.slot(m, value);
                    self.lowered_ports(value, depth - 1).is_some()
                })
            });
            return has.then_some((comp, value, written, expr));
        }
        let inst = self.instances[i.index()];
        let plan = self.compiled.plans.templates[inst.template.index()].plan(inst.elem);
        let form = written_form(ty, self.compiled.plans, &plan.props);
        let has = match form {
            WrittenForm::Own => true,
            WrittenForm::None => false,
            WrittenForm::Of(p) => {
                let of = self.one_ref(p, inst.scope).ok()?;
                self.chosen_exprs.contains_key(&of) || self.lowered_ports(of, depth - 1).is_some()
            }
        };
        has.then_some((comp, value, written, expr))
    }

    /// The value of coordinate `expr`, math with references, read as math:
    /// the number it is, or the symbolic number that shows it.
    pub(in crate::build) fn coord_math(&mut self, expr: ExprId, scope: ScopeId) -> Result<SlotId> {
        let math = self.sym_source(expr, Post::None, scope)?;
        let math = self.anon_slot(math, scope);
        Ok(self.op_slot(OpSpec::Sym(SymKind::Coordinate), &[math], scope))
    }

    /// Whether coordinate `expr`, math with references, instantiated as
    /// `made`, reads a value that is math, or a text, the math it writes.
    pub(in crate::build) fn is_math_coord(&self, expr: ExprId, made: ExprId) -> bool {
        self.compiled.plans.coord_maths.contains(&expr)
            && self
                .arena
                .any_cell(made, &|leaf| self.math_leaves.contains(&leaf))
    }

    /// The slot a `$ref` inside math lowered to numbers names: one cell. A
    /// text is the number it writes, read in the tick
    /// (`SymKind::TextAsNumber`; REFERENCES-2.2, ADR 0064 §3), as the template graph
    /// reads it.
    /// `math` is set where what it names is math, or a text, and a
    /// coordinate may read it.
    fn math_ref(&mut self, plan: RefId, scope: ScopeId, math: &mut bool) -> Result<SlotId> {
        let slot = self.one_ref(plan, scope)?;
        *math = !self.compiled.plans.coord_maths.is_empty()
            && (self.value_type(slot) == ValueType::Text
                || self.math_target(slot).is_some()
                || self.holds_symbol(slot));
        if self.value_type(slot) == ValueType::Text {
            // A text read as LaTeX, or by the math's settings (VALUES-2.7,
            // #4336, #4049): the number the math
            // it writes evaluates to.
            if self.compiled.plans.text_reads.contains_key(&plan) {
                let parse = self.compiled.plans.parse_of_text(plan);
                let math = self.op_slot(parse, &[slot], scope);
                return Ok(self.op_slot(OpSpec::Sym(SymKind::Evaluate), &[math], scope));
            }
            return Ok(self.op_slot(
                OpSpec::Sym(SymKind::TextAsNumber {
                    nan: true,
                    latex: false,
                }),
                &[slot],
                scope,
            ));
        }
        // A math cell (an entry of an untyped list, #3818) is the number
        // its expression evaluates to, not its handle.
        if self.value_type(slot) == ValueType::Math {
            return Ok(self.op_slot(OpSpec::Sym(SymKind::Evaluate), &[slot], scope));
        }
        Ok(slot)
    }

    /// Whether the number cell `slot` may hold a symbolic number, a
    /// coordinate that is math and no number (`Plans::symbol_from`): told
    /// from how it was planned, since what it reads may not be built yet.
    fn holds_symbol(&mut self, slot: SlotId) -> bool {
        if !self.compiled.plans.symbols {
            return false;
        }
        let mut known = std::mem::take(&mut self.known_symbols);
        let found = reaches_symbol(slot, &mut known, &mut |slot, reads| {
            self.symbol_reads(slot, reads)
        });
        self.known_symbols = known;
        found
    }

    /// What `slot` itself says of it, `reads` given the slots it reads.
    fn symbol_reads(&mut self, slot: SlotId, reads: &mut Vec<SlotId>) -> SymbolOf {
        // Asked of a slot reached only: the first is asked by the caller.
        if matches!(self.value_type(slot), ValueType::Math | ValueType::Text)
            || self.math_target(slot).is_some()
        {
            return SymbolOf::Symbol;
        }
        let comp = self.slot_comp[slot.index()];
        if comp == CompIdx::NONE {
            return SymbolOf::AsThose;
        }
        let pi = self.slots().port_of(comp, slot);
        let i = self.comp_instance[comp.index()];
        if i.is_none() {
            // What a conditional shows holds one where a case's does.
            let Some(members) = self.stand_ins.get(&comp) else {
                return SymbolOf::Unknown;
            };
            reads.extend(
                (members.iter())
                    .filter(|&&m| pi < self.slots().n_public(m))
                    .map(|&m| self.slot(m, pi)),
            );
            return SymbolOf::AsThose;
        }
        let inst = self.instances[i.index()];
        let plans = self.compiled.plans;
        let plan = plans.templates[inst.template.index()].plan(inst.elem);
        let Some(source) = plan.props.get(pi) else {
            return SymbolOf::AsThose;
        };
        let mut says = SymbolOf::AsThose;
        let own = plans.symbol_from(source, &mut |arg| {
            let of = match arg {
                Arg::Own(port) => Ok(self.slot(comp, port.index())),
                Arg::Elem(el, port) => {
                    let other = self.scope_comps[inst.scope.index()][el.index()];
                    Ok(self.slot(other, port.index()))
                }
                Arg::Ref(p, Sel::Whole) => {
                    self.one_ref(p, inst.scope).map_err(|_| SymbolOf::Unknown)
                }
                // A copy's port, its referent's.
                Arg::Ref(p, Sel::Port(k)) => {
                    let of = self
                        .resolve(p, inst.scope)
                        .and_then(|(target, _)| self.single_component(target, p));
                    match of {
                        Ok(of) if usize::from(k) < self.slots().n_public(of) => {
                            Ok(self.slot(of, usize::from(k)))
                        }
                        Ok(_) => return,
                        Err(_) => Err(SymbolOf::Unknown),
                    }
                }
                Arg::Ref(p, Sel::Coord(j)) => match self.resolve_ref(p, inst.scope, Some(2)) {
                    Err(_) => Err(SymbolOf::Unknown),
                    Ok(targets) => match (&targets[..], targets.get(usize::from(j))) {
                        (&[one], _)
                            if self.value_type(one) == ValueType::Text
                                || self.math_target(one).is_some() =>
                        {
                            Err(SymbolOf::Symbol)
                        }
                        (_, Some(&of)) => Ok(of),
                        _ => return,
                    },
                },
                _ => return,
            };
            match of {
                Ok(of) => reads.push(of),
                Err(found) if !matches!(says, SymbolOf::Symbol) => says = found,
                Err(_) => {}
            }
        });
        if own { SymbolOf::Symbol } else { says }
    }

    /// The slot a `$ref` inside math names: one cell.
    fn one_ref(&mut self, plan: RefId, scope: ScopeId) -> Result<SlotId> {
        self.resolve_one(plan, scope).map_err(|e| match e {
            Error::ArityMismatch { .. } => Error::BadMath {
                text: self.compiled.ref_display(plan),
                reason: crate::error::NOT_ONE_CELL.into(),
            },
            other => other,
        })
    }

    /// When `slot` is a prop that stands for an expression (a symbolic
    /// math's `expr` or `value`, a function, a math answer's props), the
    /// slot of that expression: where its type says ([`ExprOf`](crate::components::ExprOf)), when the
    /// slot it names holds math. An answer's response is one only when
    /// what it submits is (not for a choice or a text answer); a response's
    /// `submitted` unless its input is a boolean input (`add_response`).
    pub(in crate::build) fn math_target(&mut self, slot: SlotId) -> Option<SlotId> {
        self.expr_target(slot)
            // A math cell that stands for no prop's expression (an entry
            // of a math list, ADR 0041) is its own.
            .or_else(|| (self.value_type(slot) == ValueType::Math).then_some(slot))
    }

    /// The expression slot a prop stands for, by its type's [`ExprOf`](crate::components::ExprOf).
    pub(in crate::build) fn expr_target(&mut self, slot: SlotId) -> Option<SlotId> {
        // What a cell chooses among symbolic maths (`$r[$k].m`).
        if let Some(&expr) = self.chosen_exprs.get(&slot) {
            return Some(expr);
        }
        let comp = self.slot_comp[slot.index()];
        if comp == CompIdx::NONE {
            return None;
        }
        let pi = self.slots().port_of(comp, slot);
        let crate::components::ExprOf { at, when } =
            self.components.component_type[comp.index()].expr_of(pi)?;
        let when = usize::from(when);
        (when < self.slots().n_public(comp) && self.port_value_type(comp, when) == ValueType::Math)
            .then(|| self.slot(comp, usize::from(at)))
    }

    /// What port `pi` of `comp` holds: its template port's type, which an
    /// elided port has though it has no slot (ADR 0123).
    pub(in crate::build) fn port_value_type(&self, comp: CompIdx, pi: usize) -> ValueType {
        let i = self.comp_instance[comp.index()];
        if self.elided_ports[comp.index()] == 0 || i.is_none() {
            return self.value_type(self.slot(comp, pi));
        }
        let inst = self.instances[i.index()];
        let off = self.compiled.plans.templates[inst.template.index()]
            .sealed
            .elems[inst.elem.index()]
        .slot_off;
        self.compiled
            .plans
            .port_type(inst.template.index(), off.offset(pi))
            .value_type()
    }

    /// What the cell of `slot` will hold: its template port's type, read
    /// through the aliases of a component the build made; an interface's
    /// stand-in holds what its branches' components hold.
    pub(in crate::build) fn value_type(&self, slot: SlotId) -> ValueType {
        self.value_type_within(slot, 32)
    }

    fn value_type_within(&self, slot: SlotId, depth: u32) -> ValueType {
        if depth == 0 {
            return ValueType::Number;
        }
        if let Some((t, ts)) = self.slots().template_slot(slot) {
            return self.compiled.plans.port_type(t.index(), ts).value_type();
        }
        if let BuiltSource::Alias(t) = self.sources[slot.index()] {
            return self.value_type_within(t, depth - 1);
        }
        // A derived prop's operator holds what it makes (ADR 0127).
        if let Some(&held) = self.derived.get(&slot) {
            return held;
        }
        // An entry inside a math handle is math (ADR 0041), and so is a
        // number made one.
        if let BuiltSource::Op(op, ..) = &self.sources[slot.index()]
            && matches!(
                **op,
                PlannedOp::Spec(OpSpec::Sym(
                    SymKind::Entry
                        | SymKind::EntryInside { .. }
                        | SymKind::ListItem
                        | SymKind::CoordEntry
                        | SymKind::NumberAsMath { .. }
                        | SymKind::NumberAsWritten { .. }
                ))
            )
        {
            return ValueType::Math;
        }
        // A choose holds what its branches hold: text or math when one
        // does (`$tl[$k]`, `$r[$k].t`; ADR 0041).
        // A follow holds what its source and what was written hold (ADR
        // 0012, amended): its two branches.
        let branches = match &self.sources[slot.index()] {
            BuiltSource::Op(op, start, _) => match **op {
                PlannedOp::Spec(OpSpec::Vec(VecOp::Choose { n } | VecOp::ChooseY { n })) => {
                    Some((*start, n))
                }
                PlannedOp::Spec(OpSpec::Vec(VecOp::Follow)) => Some((*start, 2)),
                _ => None,
            },
            _ => None,
        };
        if let Some((start, n)) = branches {
            let start = start.index() + 1;
            let mut kind = ValueType::Number;
            for &t in &self.op_inputs[start..start + n as usize] {
                match self.value_type_within(t, depth - 1) {
                    ValueType::Number => {}
                    k => kind = k,
                }
            }
            return kind;
        }
        let comp = self.slot_comp[slot.index()];
        if comp == CompIdx::NONE {
            return ValueType::Number;
        }
        // A stand-in holds what any branch may: text or math when one
        // does (their kinds agree, checked when compiled).
        let Some(members) = self.stand_ins.get(&comp) else {
            return ValueType::Number;
        };
        let pi = self.slots().port_of(comp, slot) as u32;
        let mut kind = ValueType::Number;
        for &m in members {
            if let crate::components::SameCell::At(q) = self.member_cell(comp, m, pi as usize) {
                let t = self.slot(m, q);
                match self.value_type_within(t, depth - 1) {
                    ValueType::Number => {}
                    k => kind = k,
                }
            }
        }
        kind
    }

    /// Whether a component's `expr` is a math cell: its port's type is
    /// `Math`, for a function, an unbound mathInput, a math with a free
    /// symbol or a reference to an expression, and for a copy or a stand-in
    /// of one.
    pub(in crate::build) fn is_symbolic(&self, comp: CompIdx) -> bool {
        let component_type = self.components.component_type[comp.index()];
        match component_type.prop_index("expr") {
            Some(pi) if pi < self.slots().n_public(comp) => {
                self.value_type(self.slot(comp, pi)) == ValueType::Math
            }
            _ => false,
        }
    }

    /// Copy an expression template into the document's arena with its plan
    /// leaves resolved to slots in `scope`.
    pub(in crate::build) fn instantiate_expr(
        &mut self,
        id: ExprId,
        scope: ScopeId,
    ) -> Result<ExprId> {
        // Equal math is one class (ADR 0033, `Plans::expr_class`): a
        // class is instantiated once per scope, for an element no hold
        // makes its own (`share_math`).
        let class = self
            .share_math
            .then(|| (self.compiled.plans.expr_class[id.index()], scope));
        if let Some(key) = class
            && let Some(&done) = self.instantiated.get(&key)
        {
            return Ok(done);
        }
        let e = self.compiled.plans.arena.get(id).clone();
        let mut math = false;
        let out = match e {
            Expr::Num(v) => Expr::Num(v),
            // `e` and infinity where math is numeric (ADR 0083).
            Expr::Sym(s) if let Some(v) = expr::named_constant(&s) => Expr::Num(v),
            Expr::Sym(s) => Expr::Sym(s),
            Expr::Cell(plan) => Expr::Cell(self.math_ref(plan, scope, &mut math)?),
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => e.with_operands(
                self.instantiate_expr(a, scope)?,
                self.instantiate_expr(b, scope)?,
            ),
            Expr::Neg(a) => Expr::Neg(self.instantiate_expr(a, scope)?),
            Expr::Call(f, args) => Expr::Call(
                f,
                args.into_iter()
                    .map(|a| self.instantiate_expr(a, scope))
                    .collect::<Result<_>>()?,
            ),
            Expr::Operator(args) => Expr::Operator(
                args.into_iter()
                    .map(|a| self.instantiate_expr(a, scope))
                    .collect::<Result<_>>()?,
            ),
            Expr::Shape(xs) => Expr::Shape(
                xs.into_iter()
                    .map(|a| self.instantiate_expr(a, scope))
                    .collect::<Result<_>>()?,
            ),
            Expr::Written(xs) => Expr::Written(
                xs.into_iter()
                    .map(|a| self.instantiate_expr(a, scope))
                    .collect::<Result<_>>()?,
            ),
        };
        let done = self.arena.push(out);
        if math {
            self.math_leaves.insert(done);
        }
        if let Some(key) = class {
            self.instantiated.insert(key, done);
        }
        Ok(done)
    }

    /// Lower a numeric expression to operator slots. A literal is read from
    /// the build's shared constants, so a bare literal gives a slot no prop
    /// may alias. A literal goes second where the operator allows it. The
    /// expression's own operator is a new slot; what it reads is lowered
    /// once per node.
    pub(in crate::build) fn lower(&mut self, id: ExprId, scope: ScopeId) -> SlotId {
        let num = |a: &Arena<SlotId>, e: ExprId| match a.get(e) {
            Expr::Num(v) => Some(*v),
            _ => None,
        };
        let e = self.arena.get(id).clone();
        match e {
            Expr::Num(v) => self.const_slot(v),
            // A math handle read as a number (an entry of a matrix,
            // `2$A[1][1]`) is its numeric value, not the handle (#3326).
            Expr::Cell(slot) if self.value_type(slot) == ValueType::Math => {
                self.op_slot(OpSpec::Sym(SymKind::Evaluate), &[slot], scope)
            }
            Expr::Cell(slot) => slot,
            Expr::Sym(_) | Expr::Operator(_) | Expr::Shape(_) | Expr::Written(_) => {
                unreachable!("lowering a symbolic expression")
            }
            Expr::Neg(a) => {
                let a = self.lower_shared(a, scope);
                self.math_op(OpSpec::Negate, &[a], scope)
            }
            // Commutative: a literal on the left goes second.
            Expr::Add(a, b) | Expr::Mul(a, b) => {
                let spec = match e {
                    Expr::Add(..) => OpSpec::Add,
                    _ => OpSpec::Mul,
                };
                let (a, b) = match num(&self.arena, a) {
                    Some(_) if num(&self.arena, b).is_none() => (b, a),
                    _ => (a, b),
                };
                let (a, b) = (self.lower_shared(a, scope), self.lower_shared(b, scope));
                self.math_op(spec, &[a, b], scope)
            }
            // `k - b` as `-b + k`, so a request reaches `b`.
            Expr::Sub(a, b) if num(&self.arena, a).is_some() && num(&self.arena, b).is_none() => {
                let (k, b) = (self.lower_shared(a, scope), self.lower_shared(b, scope));
                let nb = self.math_op(OpSpec::Negate, &[b], scope);
                self.math_op(OpSpec::Add, &[nb, k], scope)
            }
            Expr::Sub(a, b) => {
                let (a, b) = (self.lower_shared(a, scope), self.lower_shared(b, scope));
                self.math_op(OpSpec::Sub, &[a, b], scope)
            }
            Expr::Div(a, b) => {
                let (a, b) = (self.lower_shared(a, scope), self.lower_shared(b, scope));
                self.math_op(OpSpec::Div, &[a, b], scope)
            }
            Expr::Pow(a, b) => {
                let (a, b) = (self.lower_shared(a, scope), self.lower_shared(b, scope));
                self.math_op(OpSpec::Pow, &[a, b], scope)
            }
            Expr::Call(f, args) => {
                let mut xs = args
                    .iter()
                    .map(|&a| self.lower_shared(a, scope))
                    .collect::<Vec<_>>();
                match f {
                    Func::Round => self.math_op(OpSpec::RoundMath, &xs, scope),
                    Func::Floor => self.math_op(OpSpec::SnapFloor, &xs, scope),
                    Func::Clamp => self.math_op(OpSpec::Vec(VecOp::Clamp), &xs, scope),
                    Func::Mod => self.math_op(OpSpec::Mod, &xs, scope),
                    Func::Atan2 => self.math_op(OpSpec::Atan2, &xs, scope),
                    Func::NPr => self.math_op(OpSpec::NPr, &xs, scope),
                    Func::NCr => self.math_op(OpSpec::NCr, &xs, scope),
                    Func::NthRoot => self.math_op(OpSpec::NthRoot, &xs, scope),
                    // More than two arguments fold from the left.
                    Func::Min | Func::Max => {
                        let spec = if f == Func::Min {
                            OpSpec::Min
                        } else {
                            OpSpec::Max
                        };
                        let first = xs.remove(0);
                        xs.into_iter()
                            .fold(first, |acc, x| self.math_op(spec, &[acc, x], scope))
                    }
                    _ => match f.lowered().expect("a function of one argument") {
                        Lowered::Op(spec) => self.math_op(spec, &xs, scope),
                        // `1 / f(x)`: a reversed division, so a request
                        // reaches `f(x)` (and is dropped there).
                        Lowered::Recip(spec) => {
                            let fx = self.math_op(spec, &xs, scope);
                            let one = self.const_slot(1.0);
                            self.math_op(OpSpec::RDiv, &[fx, one], scope)
                        }
                        Lowered::OfRecip(spec) => {
                            let one = self.const_slot(1.0);
                            let r = self.math_op(OpSpec::RDiv, &[xs[0], one], scope);
                            self.math_op(spec, &[r], scope)
                        }
                    },
                }
            }
        }
    }

    /// `lower`, once per node of the build's arena: a shared node gives one
    /// slot.
    fn lower_shared(&mut self, id: ExprId, scope: ScopeId) -> SlotId {
        if let Some(&s) = self.lowered.get(&id) {
            return s;
        }
        let s = self.lower(id, scope);
        self.lowered.insert(id, s);
        s
    }

    /// `op_slot` for an operator lowered from the author's math,
    /// recorded for orientation.
    fn math_op(&mut self, spec: OpSpec, inputs: &[SlotId], scope: ScopeId) -> SlotId {
        let slot = self.op_slot(spec, inputs, scope);
        self.author_ops.push(slot);
        slot
    }
}
