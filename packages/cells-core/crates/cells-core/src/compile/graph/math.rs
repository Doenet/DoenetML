//! Math in the template graph, as a build stamps it
//! (`build/expand/math.rs`): an expression instantiated per template, its
//! leaves the nodes they name, shared by class within a template for an
//! element no hold makes its own (ADR 0033); numeric math lowered to
//! operator nodes, once per node of the instantiated expression; symbolic
//! math a template over its leaves.

use super::*;
use crate::compile::ir::expr::{Bracketed, Func, Lowered};
use crate::compile::ir::symbols::{SymbolOf, reaches_symbol};
use crate::components::values::math::{MAX_FORMS, WrittenForm, form_ports, written_form};

/// Stamping, math: an expression instantiated per template, numeric math
/// lowered to operator nodes, symbolic math a template over its leaves.
impl<'c> Stamp<'c> {
    /// Instantiate expression `id` of the plans in template `t`: each
    /// reference leaf a leaf node reading what it names.
    pub(super) fn instantiate(&mut self, id: ExprId, t: TemplateId) -> ExprId {
        let class = self
            .share_math
            .then(|| (self.c.plans.expr_class[id.index()], t));
        if let Some(key) = class
            && let Some(&done) = self.instantiated.get(&key)
        {
            return done;
        }
        let e = self.c.plans.arena.get(id).clone();
        let mut math = false;
        let out = match e {
            Expr::Num(v) => Expr::Num(v),
            // `e` and infinity where math is numeric (ADR 0083).
            Expr::Sym(s) if let Some(v) = expr::named_constant(&s) => Expr::Num(v),
            Expr::Sym(s) => Expr::Sym(s),
            Expr::Cell(plan) => {
                let (target, label) = self.math_ref(plan, t, &mut math);
                Expr::Cell(self.leaf(target, t, &label))
            }
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => {
                let (a, b) = (self.instantiate(a, t), self.instantiate(b, t));
                e.with_operands(a, b)
            }
            Expr::Neg(a) => Expr::Neg(self.instantiate(a, t)),
            Expr::Call(f, args) => Expr::Call(
                f,
                args.into_iter().map(|a| self.instantiate(a, t)).collect(),
            ),
            Expr::Shape(xs) => {
                Expr::Shape(xs.into_iter().map(|a| self.instantiate(a, t)).collect())
            }
            Expr::Operator(args) => {
                Expr::Operator(args.into_iter().map(|a| self.instantiate(a, t)).collect())
            }
            Expr::Written(args) => {
                Expr::Written(args.into_iter().map(|a| self.instantiate(a, t)).collect())
            }
        };
        let done = self.x.push(out);
        if math {
            self.math_leaves.insert(done);
        }
        if let Some(key) = class {
            self.instantiated.insert(key, done);
        }
        done
    }

    /// The node a reference inside math lowered to numbers names, and the
    /// reference's label: one cell, else a failure (the missing value
    /// stands in). A text is the number it writes, read in the tick
    /// (`SymKind::TextAsNumber`; REFERENCES-2.2, ADR 0064 §3), as a build reads it:
    /// the read carries the reference's label. `math` is set where what it
    /// names is math, or a text, and a coordinate may read it.
    fn math_ref(&mut self, p: RefId, t: TemplateId, math: &mut bool) -> (GraphNode, Label) {
        let (target, label) = self.one_ref(p, t);
        *math = !self.c.plans.coord_maths.is_empty()
            && (self.value_type(target) == PortType::Text
                || self.math_target(target).is_some()
                || self.holds_symbol(target));
        if self.value_type(target) == PortType::Text {
            // A text read as LaTeX, or by the math's settings (VALUES-2.7,
            // #4336, #4049): the number the math
            // it writes evaluates to.
            let number = if self.c.plans.text_reads.contains_key(&p) {
                let parse = self.c.plans.parse_of_text(p);
                let math = self.op(t, parse, vec![target]);
                self.label(math, target, &label);
                self.op(t, OpSpec::Sym(SymKind::Evaluate), vec![math])
            } else {
                self.op(
                    t,
                    OpSpec::Sym(SymKind::TextAsNumber {
                        nan: true,
                        latex: false,
                    }),
                    vec![target],
                )
            };
            self.label(number, target, &label);
            return (number, Label::new());
        }
        // A math cell is the number its expression evaluates to (#3818).
        if self.value_type(target) == PortType::Math {
            let number = self.op(t, OpSpec::Sym(SymKind::Evaluate), vec![target]);
            self.label(number, target, &label);
            return (number, Label::new());
        }
        (target, label)
    }

    /// Whether the number `target` may hold a symbolic number, as a build
    /// asks it (`Builder::holds_symbol`).
    fn holds_symbol(&mut self, target: GraphNode) -> bool {
        if !self.c.plans.symbols {
            return false;
        }
        let mut known = std::mem::take(&mut self.known_symbols);
        let found = reaches_symbol(target, &mut known, &mut |node, reads| {
            self.symbol_reads(node, reads)
        });
        self.known_symbols = known;
        found
    }

    /// What `target` itself says of it, `reads` given the nodes it reads.
    fn symbol_reads(&mut self, target: GraphNode, reads: &mut Vec<GraphNode>) -> SymbolOf {
        if matches!(self.value_type(target), PortType::Math | PortType::Text)
            || self.math_target(target).is_some()
        {
            return SymbolOf::Symbol;
        }
        let Some((c, pi)) = self.comp_of(target) else {
            return SymbolOf::AsThose;
        };
        let (t, e) = match c {
            Comp::Elem(t, e) => (t, e),
            Comp::Made(w) => {
                if let MadeKind::StandIn { members } = self.g.made[w as usize].kind.clone() {
                    for &m in members.iter() {
                        if pi < self.component_type(m).prop_defs().len() {
                            reads.push(self.slot(m, pi));
                        }
                    }
                }
                return SymbolOf::AsThose;
            }
        };
        let c_plans = &self.c.plans;
        let plan = c_plans.templates[t.index()].plan(e);
        let Some(source) = plan.props.get(pi) else {
            return SymbolOf::AsThose;
        };
        let mut symbol = false;
        let own = c_plans.symbol_from(source, &mut |arg| {
            let of = match arg {
                Arg::Own(port) => Some(self.slot(c, port.index())),
                Arg::Elem(el, port) => Some(self.slot(Comp::Elem(t, el), port.index())),
                Arg::Ref(p, Sel::Whole) => Some(self.one_ref(p, t).0),
                // A copy's port, its referent's.
                Arg::Ref(p, Sel::Port(k)) => {
                    let (node, _) = self.over_items_one(t, &|this| {
                        let (at, _, label) = this.resolve(p, t);
                        let node = match at {
                            walk::At::Missing => None,
                            at => this
                                .single_component(at)
                                .filter(|&c| this.has_port(c, usize::from(k)))
                                .map(|c| this.slot(c, usize::from(k))),
                        };
                        (node, label)
                    });
                    node
                }
                Arg::Ref(p, Sel::Coord(j)) => {
                    let (targets, _) = self.resolve_ref(p, t, Some(2));
                    if let [Some(one)] = targets[..]
                        && (self.value_type(one) == PortType::Text
                            || self.math_target(one).is_some())
                    {
                        symbol = true;
                    }
                    targets.get(usize::from(j)).copied().flatten()
                }
                _ => None,
            };
            reads.extend(of);
        });
        if own || symbol {
            SymbolOf::Symbol
        } else {
            SymbolOf::AsThose
        }
    }

    /// The node a reference inside math names, and the reference's label:
    /// one cell, else a failure (the missing value stands in).
    fn one_ref(&mut self, p: RefId, t: TemplateId) -> (GraphNode, Label) {
        let (nodes, label) = self.resolve_ref(p, t, Some(1));
        let target = match nodes[..] {
            [one] => self.or_missing(one),
            // Several values where one is read: no math that fails to
            // parse (#4273), but a list, or a choice showing one, written
            // as one value (an item of a list, which reads it as math).
            [_, _, ..] => {
                let shown = self.c.ref_display(p);
                let shown = if shown.starts_with('<') {
                    shown
                } else {
                    format!("${shown}")
                };
                self.fail(Error::Unsupported(format!(
                    "`{shown}` names several values (a point's coordinates, or the items of a list, or of a choice or a select showing one) where one is read: a value in math, or an item of a list"
                )));
                self.or_missing(None)
            }
            _ => {
                self.fail(Error::BadMath {
                    text: self.c.ref_display(p),
                    reason: crate::error::NOT_ONE_CELL.into(),
                });
                self.or_missing(None)
            }
        };
        (target, label)
    }

    /// The node standing for a reference leaf inside math, made in
    /// template `t`: an alias of `target`, so the read can carry the
    /// reference's label.
    fn leaf(&mut self, target: GraphNode, t: TemplateId, label: &[Coord]) -> GraphNode {
        let leaf = self.value(t, Def::Alias(target));
        self.label(leaf, target, label);
        leaf
    }

    /// Lower numeric expression `id` of `x` to operator nodes in template
    /// `t`. A literal is a shared constant, and goes second where the
    /// operator allows; `k - b` is `-b + k`, so a request reaches `b`.
    pub(super) fn lower(&mut self, id: ExprId, t: TemplateId) -> GraphNode {
        let num = |x: &Arena<GraphNode>, e: ExprId| match x.get(e) {
            Expr::Num(v) => Some(*v),
            _ => None,
        };
        let e = self.x.get(id).clone();
        match e {
            Expr::Num(v) => self.constant(v),
            // A math handle read as a number, as the build reads it.
            Expr::Cell(n) if self.value_type(n) == PortType::Math => {
                self.op(t, OpSpec::Sym(SymKind::Evaluate), vec![n])
            }
            Expr::Cell(n) => n,
            Expr::Sym(_) | Expr::Operator(_) | Expr::Shape(_) | Expr::Written(_) => {
                unreachable!("lowering a symbolic expression")
            }
            Expr::Neg(a) => {
                let a = self.lower_shared(a, t);
                self.math_op(OpSpec::Negate, vec![a], t)
            }
            Expr::Add(a, b) | Expr::Mul(a, b) => {
                let spec = match e {
                    Expr::Add(..) => OpSpec::Add,
                    _ => OpSpec::Mul,
                };
                let (a, b) = match num(&self.x, a) {
                    Some(_) if num(&self.x, b).is_none() => (b, a),
                    _ => (a, b),
                };
                let (a, b) = (self.lower_shared(a, t), self.lower_shared(b, t));
                self.math_op(spec, vec![a, b], t)
            }
            Expr::Sub(a, b) if num(&self.x, a).is_some() && num(&self.x, b).is_none() => {
                let (k, b) = (self.lower_shared(a, t), self.lower_shared(b, t));
                let nb = self.math_op(OpSpec::Negate, vec![b], t);
                self.math_op(OpSpec::Add, vec![nb, k], t)
            }
            Expr::Sub(a, b) | Expr::Div(a, b) | Expr::Pow(a, b) => {
                let spec = match e {
                    Expr::Sub(..) => OpSpec::Sub,
                    Expr::Div(..) => OpSpec::Div,
                    _ => OpSpec::Pow,
                };
                let (a, b) = (self.lower_shared(a, t), self.lower_shared(b, t));
                self.math_op(spec, vec![a, b], t)
            }
            Expr::Call(f, args) => {
                let mut xs: Vec<GraphNode> =
                    args.iter().map(|&a| self.lower_shared(a, t)).collect();
                match f {
                    Func::Round => self.math_op(OpSpec::RoundMath, xs, t),
                    Func::Floor => self.math_op(OpSpec::SnapFloor, xs, t),
                    Func::Clamp => self.math_op(OpSpec::Vec(VecOp::Clamp), xs, t),
                    Func::Mod => self.math_op(OpSpec::Mod, xs, t),
                    Func::Atan2 => self.math_op(OpSpec::Atan2, xs, t),
                    Func::NPr => self.math_op(OpSpec::NPr, xs, t),
                    Func::NCr => self.math_op(OpSpec::NCr, xs, t),
                    Func::NthRoot => self.math_op(OpSpec::NthRoot, xs, t),
                    // More than two arguments fold from the left.
                    Func::Min | Func::Max => {
                        let spec = if f == Func::Min {
                            OpSpec::Min
                        } else {
                            OpSpec::Max
                        };
                        let first = xs.remove(0);
                        xs.into_iter()
                            .fold(first, |acc, x| self.math_op(spec, vec![acc, x], t))
                    }
                    _ => match f.lowered().expect("a function of one argument") {
                        Lowered::Op(spec) => self.math_op(spec, xs, t),
                        // `1 / f(x)`: a reversed division, so a request
                        // reaches `f(x)` (and is dropped there).
                        Lowered::Recip(spec) => {
                            let fx = self.math_op(spec, xs, t);
                            let one = self.constant(1.0);
                            self.math_op(OpSpec::RDiv, vec![fx, one], t)
                        }
                        Lowered::OfRecip(spec) => {
                            let one = self.constant(1.0);
                            let r = self.math_op(OpSpec::RDiv, vec![xs[0], one], t);
                            self.math_op(spec, vec![r], t)
                        }
                    },
                }
            }
        }
    }

    /// `lower`, once per node of `x`.
    fn lower_shared(&mut self, id: ExprId, t: TemplateId) -> GraphNode {
        if let Some(&n) = self.lowered.get(id.index())
            && !n.is_none()
        {
            return n;
        }
        let n = self.lower(id, t);
        if self.lowered.len() <= id.index() {
            self.lowered.resize(id.index() + 1, GraphNode::NONE);
        }
        self.lowered[id.index()] = n;
        n
    }

    /// An operator node lowered from the author's math, listed for
    /// orientation.
    fn math_op(&mut self, spec: OpSpec, inputs: Vec<GraphNode>, t: TemplateId) -> GraphNode {
        let n = self.op(t, spec, inputs);
        self.g.author_ops.push(n);
        n
    }

    /// A math cell from math text `id`, read from template `t`: a constant
    /// handle without cell leaves, an alias of the leaf when the text is
    /// one math leaf and nothing else, else a template over its leaves, a
    /// leaf node per occurrence, each reading what it names or the
    /// expression it stands for.
    pub(super) fn sym_source(&mut self, id: ExprId, post: Post, t: TemplateId) -> Def {
        self.check_sym_text(id);
        let mut plans = Vec::new();
        occurrences(&self.c.plans.arena, id, &mut plans);
        // A condition's operand is text the compile spelled: its leaves are
        // the references written in it, which a build binds all the same.
        if let (Expr::Sym(_), Some(text)) =
            (self.c.plans.arena.get(id), self.c.plans.sym_text.get(&id))
            && plans.is_empty()
        {
            plans = text.plans();
        }
        if plans.is_empty() {
            self.origin = Some(MathOrigin::Constant(id, post));
            return Def::Const(Known::NONE);
        }
        let mut leaves = Vec::with_capacity(plans.len());
        let mut math = Vec::with_capacity(plans.len());
        let shaped = self.bind_leaves(&plans, t, &mut leaves, &mut math);
        if let (Expr::Cell(_), Post::None, [true]) = (self.c.plans.arena.get(id), post, &math[..]) {
            return Def::Alias(leaves[0]);
        }
        // One reference to a value of several cells alone, read as the
        // tuple of them (a math input bound to a point, ADR 0089): the
        // tuple of its cells, whose inverse writes each (ADR 0064 §1), as
        // a build makes it.
        if let (
            Expr::Cell(_),
            Post::None,
            [Some((crate::compile::ir::expr::LeafShape::Tuple { .. }, n))],
        ) = (self.c.plans.arena.get(id), post, &shaped[..])
            && let Ok(n) = u8::try_from(*n)
            && usize::from(n) == leaves.len()
        {
            return Def::op(
                GraphOp::Spec(OpSpec::Sym(SymKind::Tuple { n, kinds: 0 })),
                leaves,
            );
        }
        if leaves.len() > crate::limits::MAX_REFERENCES {
            self.fail(Error::BadMath {
                text: self.sym_text(id),
                reason: format!("more than {} references", crate::limits::MAX_REFERENCES),
            });
        }
        let template = self.g.templates.len() as u32;
        self.g.templates.push(TemplateOp {
            expr: id,
            post,
            math,
            shaped,
            blank: false,
            lone: matches!(self.c.plans.arena.get(id), Expr::Cell(_))
                && !matches!(self.c.plans.sym_text.get(&id), Some(SymText::Piece(_))),
        });
        Def::op(GraphOp::Template(template), leaves)
    }

    /// The value of coordinate `id`, math with references, read as math, as
    /// a build makes it.
    pub(super) fn coord_math(&mut self, id: ExprId, t: TemplateId) -> GraphNode {
        let math = self.sym_source(id, Post::None, t);
        let math = self.value(t, math);
        self.op(t, OpSpec::Sym(SymKind::Coordinate), vec![math])
    }

    /// Whether coordinate `id`, math with references, instantiated as
    /// `made`, reads a value that is math, or a text, as a build asks it.
    pub(super) fn is_math_coord(&self, id: ExprId, made: ExprId) -> bool {
        self.c.plans.coord_maths.contains(&id)
            && self
                .x
                .any_cell(made, &|leaf| self.math_leaves.contains(&leaf))
    }

    /// The leaf nodes of reference leaves `plans`, in order, appended to
    /// `leaves` with whether each is a math leaf: one per occurrence, or,
    /// where a reference names a value of several cells (ADR 0089), one
    /// per cell, as a build binds them. Each occurrence's shape and count
    /// of leaves, `None` for one.
    fn bind_leaves(
        &mut self,
        plans: &[RefId],
        t: TemplateId,
        leaves: &mut Vec<GraphNode>,
        math: &mut Vec<bool>,
    ) -> Vec<Option<(LeafShape, u32)>> {
        let mut shaped = Vec::with_capacity(plans.len());
        for &p in plans {
            let targets = match self.c.plans.leaf_shapes.get(&p) {
                None => {
                    shaped.push(None);
                    let (target, label) = self.one_ref(p, t);
                    vec![(target, label)]
                }
                // A capped list read whole: one value of its live entries
                // (ADR 0041 decision 2), as a build binds it.
                // A list in one math cell in brackets: what they make of
                // its entries, as a build binds it (LISTS-2.9).
                Some(&LeafShape::ListCell { bracket }) => {
                    shaped.push(None);
                    let (target, label) = self.one_ref(p, t);
                    let target = self.math_target(target).unwrap_or(target);
                    let node =
                        self.op(t, OpSpec::Sym(SymKind::ListAmong { bracket }), vec![target]);
                    self.label(node, target, &label);
                    math.push(true);
                    leaves.push(self.leaf(node, t, &label));
                    continue;
                }
                Some(&LeafShape::Live { width, bracket }) => {
                    shaped.push(None);
                    let (node, label) = self.live_list(p, t, width, bracket);
                    math.push(true);
                    leaves.push(self.leaf(node, t, &label));
                    continue;
                }
                Some(&shape) => {
                    let (mut nodes, label) = self.resolve_ref(p, t, None);
                    nodes.truncate(shape.cells_read(nodes.len()));
                    let missing = self.missing;
                    // Nothing named, or a list of none: the missing value.
                    if nodes.iter().all(|n| n.is_none() || *n == missing) {
                        shaped.push(None);
                        let target = self.or_missing(None);
                        vec![(target, label)]
                    } else {
                        shaped.push(Some((shape, nodes.len() as u32)));
                        let targets: Vec<(GraphNode, Label)> = nodes
                            .into_iter()
                            .map(|n| (self.or_missing(n), label.clone()))
                            .collect();
                        if targets
                            .iter()
                            .any(|&(n, _)| self.value_type(n) == PortType::Text)
                        {
                            self.fail(Error::UnsupportedFor {
                                reason: "textInMath",
                                message: format!(
                                    "a text value (${}) inside math",
                                    self.c.ref_display(p)
                                ),
                            });
                        }
                        targets
                    }
                }
            };
            for (target, label) in targets {
                // A text is the expression it writes, parsed in the tick
                // (REFERENCES-2.2, ADR 0064 §3), as a build binds it: the parse
                // reads the text through the reference's label.
                if self.value_type(target) == PortType::Text {
                    let parse = self.c.plans.parse_of_text(p);
                    let parsed = self.op(t, parse, vec![target]);
                    self.label(parsed, target, &label);
                    math.push(true);
                    leaves.push(self.leaf(parsed, t, &[]));
                    continue;
                }
                let (target, is_math) = match self.math_target(target) {
                    Some(m) => (m, true),
                    // A lowered math as written, as a build binds it.
                    None => match self.lowered_form(target, t, &label) {
                        Some(form) => {
                            math.push(true);
                            leaves.push(self.leaf(form, t, &[]));
                            continue;
                        }
                        None => (target, false),
                    },
                };
                math.push(is_math);
                leaves.push(self.leaf(target, t, &label));
            }
        }
        shaped
    }

    /// A lowered math whose `expr` or `value` is `target`, read with
    /// `label`, as math that reads it holds it: as the build's
    /// `lowered_form`.
    pub(super) fn lowered_form(
        &mut self,
        target: GraphNode,
        t: TemplateId,
        label: &[Coord],
    ) -> Option<GraphNode> {
        if let Some(&chosen) = self.chosen_exprs.get(&target) {
            return Some(chosen);
        }
        let inputs = self.lowered_ports(target, MAX_FORMS)?;
        let form = self.op(
            t,
            OpSpec::Sym(SymKind::NumberAsWritten { symbolic: false }),
            inputs.to_vec(),
        );
        for input in inputs {
            self.label(form, input, label);
        }
        Some(form)
    }

    /// The `written` of `<math>$q</math>`, one reference: that of the
    /// lowered math it names, if it has one; with a `post` to apply, that
    /// of an entry of a math too (`<math simplify>$m.x</math>`), which is
    /// as written.
    pub(super) fn referent_form(
        &mut self,
        expr: ExprId,
        post: Post,
        t: TemplateId,
    ) -> Option<GraphNode> {
        let &Expr::Cell(p) = self.c.plans.arena.get(expr) else {
            return None;
        };
        if self.c.plans.leaf_shapes.contains_key(&p) {
            return None;
        }
        let (target, label) = self.one_ref(p, t);
        let form = self.lowered_form(target, t, &label);
        if form.is_some() || post == Post::None {
            return form;
        }
        let (c, pi) = self.comp_of(target)?;
        let ty = self.component_type(c);
        let entry = form_ports(ty).is_some()
            && pi >= ty.prop_defs().len()
            && self.value_type(target) == PortType::Num;
        entry.then(|| {
            let form = self.op(
                t,
                crate::components::values::math::NUMBER_AS_MATH,
                vec![target],
            );
            self.label(form, target, &label);
            form
        })
    }

    /// The `value`, `written` and `expr` nodes of the lowered math
    /// `target` is one of, when it has a text as written.
    fn lowered_ports(&mut self, target: GraphNode, depth: u32) -> Option<[GraphNode; 3]> {
        let (c, pi) = self.comp_of(target)?;
        let ports = form_ports(self.component_type(c))?;
        if depth == 0 || !ports.contains(&pi) || self.is_symbolic(c) {
            return None;
        }
        let (t, e) = match c {
            Comp::Elem(t, e) => (t, e),
            // What a conditional shows has one where a case's math does.
            Comp::Made(w) => {
                let MadeKind::StandIn { members } = self.g.made[w as usize].kind.clone() else {
                    return None;
                };
                let has = members.iter().any(|&m| {
                    form_ports(self.component_type(m)).is_some_and(|[value, ..]| {
                        let value = self.slot(m, value);
                        self.lowered_ports(value, depth - 1).is_some()
                    })
                });
                return has.then(|| ports.map(|pi| self.slot(c, pi)));
            }
        };
        let plan = self.c.plans.templates[t.index()].plan(e);
        let has = match written_form(self.component_type(c), self.c.plans, &plan.props) {
            WrittenForm::Own => true,
            WrittenForm::None => false,
            WrittenForm::Of(p) => {
                let (of, _) = self.one_ref(p, t);
                self.chosen_exprs.contains_key(&of) || self.lowered_ports(of, depth - 1).is_some()
            }
        };
        has.then(|| ports.map(|pi| self.slot(c, pi)))
    }

    /// A capped list reference `p` reads whole, as one math value: a
    /// `SymKind::LiveList` node over its live length and its entries,
    /// `width` cells each; the missing node when it names no capped list.
    fn live_list(
        &mut self,
        p: RefId,
        t: TemplateId,
        width: u8,
        bracket: Bracketed,
    ) -> (GraphNode, Label) {
        let (node, label) = self.over_items_one(t, &|this| {
            let (node, label) = this.live_list_of_one(p, t, width, bracket);
            (Some(node), label)
        });
        (self.or_missing(node), label)
    }

    /// [`Self::live_list`] in one iteration.
    fn live_list_of_one(
        &mut self,
        p: RefId,
        t: TemplateId,
        width: u8,
        bracket: Bracketed,
    ) -> (GraphNode, Label) {
        let (at, prop, label) = self.resolve(p, t);
        // The type whose list it reads: the prop's, or the element's own
        // for a bare reference.
        let ty = self.type_named(&at);
        let of = match (&prop, ty) {
            (Some(q), Some(ty)) => Some((q.of, q.sel_on(ty))),
            (Some(q), None) => Some((q.of, Some(q.sel))),
            (None, Some(ty)) => Some((ty, ty.value_sel())),
            (None, None) => None,
        };
        let Some((of, sel, live_at)) =
            of.and_then(|(of, sel)| Some((of, sel, of.live_value(sel)?)))
        else {
            return (self.or_missing(None), label);
        };
        // Whether it is in angle brackets, where a flag says (#3428).
        let (flag, label) = match (bracket, of.angle_position()) {
            (Bracketed::Angled, Some(k)) => {
                let (flag, label) = self.part_of(p, &at, of, k, label, t);
                (Some(flag), label)
            }
            _ => (None, label),
        };
        // A point's coordinates (#2989), every one it can have; else a
        // list's entries.
        let (entries, live, label) = match sel {
            Some(sel @ PropSel::Parts { .. }) => self.coords_of(p, &at, of, sel, live_at, label, t),
            _ => {
                let (entries, label) = self.port_targets(p, at.clone(), prop, label, t, None);
                let live_prop = RefProp::of(of, PropSel::At(PropAt::Position(live_at)));
                let (live, _) =
                    self.port_targets(p, at, Some(live_prop), label.clone(), t, Some(1));
                let Some(&live) = live.first() else {
                    return (self.or_missing(None), label);
                };
                (entries, live, label)
            }
        };
        let n = entries.len() / usize::from(width.max(1));
        let mut inputs = Vec::with_capacity(1 + entries.len());
        inputs.push(self.or_missing(live));
        inputs.extend(entries.into_iter().map(|e| self.or_missing(e)));
        inputs.extend(flag.map(|f| self.or_missing(f)));
        let spec = OpSpec::Sym(SymKind::LiveList {
            n: crate::limits::two_bytes(n),
            width,
            bracket,
            kinds: 0,
        });
        (self.op(t, spec, inputs), label)
    }

    /// Every coordinate a point or a vector can have and the count of those
    /// it has, as the build reads them (`Expander::coords_of`).
    #[allow(clippy::too_many_arguments)]
    fn coords_of(
        &mut self,
        p: RefId,
        at: &super::walk::At,
        of: crate::components::ComponentType,
        sel: PropSel,
        live_at: usize,
        mut label: Label,
        t: TemplateId,
    ) -> (Vec<Option<GraphNode>>, Option<GraphNode>, Label) {
        let mut nodes = Vec::with_capacity(1 + sel.parts().len());
        for pi in sel
            .parts()
            .iter()
            .map(|&pi| usize::from(pi))
            .chain([live_at])
        {
            let (one, l) = self.part_of(p, at, of, pi, label, t);
            nodes.push(one);
            label = l;
        }
        let live = nodes.pop().flatten();
        (nodes, live, label)
    }

    /// The prop at table position `pi` of what `at`, of type `of`, names.
    fn part_of(
        &mut self,
        p: RefId,
        at: &super::walk::At,
        of: crate::components::ComponentType,
        pi: usize,
        label: Label,
        t: TemplateId,
    ) -> (Option<GraphNode>, Label) {
        let part = RefProp::of(of, PropSel::At(PropAt::Position(pi)));
        let (one, label) = self.value_targets(p, at.clone(), Some(part), label, t, Some(1));
        (one.first().copied().flatten(), label)
    }

    /// The coordinates of a point or a vector whose count follows a value,
    /// where `prop` of `at` is them, as the build finds them
    /// (`Expander::live_coords`).
    pub(super) fn live_coords(
        &mut self,
        p: RefId,
        at: &super::walk::At,
        prop: RefProp,
        label: Label,
        t: TemplateId,
    ) -> Option<(Vec<Option<GraphNode>>, Option<GraphNode>, Label)> {
        let c = self.component_named(at)?;
        let ty = self.component_type(c);
        let sel = prop
            .sel_on(ty)
            .filter(|s| matches!(s, PropSel::Parts { .. }))?;
        let live_at = ty.live_parts(sel, crate::aggregate::AggregateTree::plan_props(self, c))?;
        Some(self.coords_of(p, at, ty, sel, live_at, label, t))
    }

    /// What makes the coordinates of a point or a vector whose count, or
    /// whose brackets, follow a value, and over what,
    /// where `prop` of `at` is them, as the build finds them
    /// (`Expander::made_coords`).
    pub(super) fn made_coords(
        &mut self,
        p: RefId,
        at: &super::walk::At,
        prop: RefProp,
        label: Label,
        t: TemplateId,
    ) -> Option<(SymKind, Vec<Option<GraphNode>>, Label)> {
        let c = self.component_named(at)?;
        let ty = self.component_type(c);
        let sel = prop
            .sel_on(ty)
            .filter(|s| matches!(s, PropSel::Parts { .. }))?;
        let props = crate::aggregate::AggregateTree::plan_props(self, c);
        let (live_at, flag) = ty.made_parts(sel, props)?;
        let (parts, live, mut label) = self.coords_of(p, at, ty, sel, live_at, label, t);
        let kind = SymKind::live_coords(parts.len(), flag.is_some());
        let mut inputs = vec![live];
        inputs.extend(parts);
        if let Some(k) = flag {
            let (one, l) = self.part_of(p, at, ty, k, label, t);
            inputs.push(one);
            label = l;
        }
        Some((kind, inputs, label))
    }

    /// The type of the component `at` names, as a build finds it: an
    /// iteration's, its one component's; one an index chooses, any of them.
    fn type_named(&self, at: &super::walk::At) -> Option<crate::components::ComponentType> {
        self.component_named(at).map(|c| self.component_type(c))
    }

    /// The component [`type_named`](Self::type_named) reads the type of.
    pub(super) fn component_named(&self, at: &super::walk::At) -> Option<Comp> {
        use super::walk::At;
        match at {
            At::Comp(c) => Some(*c),
            At::Iter(s) => match self.root_children(*s)[..] {
                [one] => Some(one),
                _ => None,
            },
            At::Chosen { items, .. } => items.iter().find_map(|x| self.component_named(x)),
            At::Missing => None,
        }
    }

    /// The value prop of element `e` that stands for its expression prop
    /// `pi`, when it is a lowered `<math>`'s value of math text `id`: the
    /// numeric math whose expression shows while its value is missing.
    pub(super) fn lowered_value(
        &self,
        t: TemplateId,
        e: ElemId,
        pi: usize,
        id: ExprId,
    ) -> Option<usize> {
        let vp = self.component_type(Comp::Elem(t, e)).value_of_expr(pi)?;
        let plan = self.c.plans.templates[t.index()].plan(e);
        matches!(plan.props.get(vp), Some(Source::Flow(Flow::MathValue(x))) if *x == id)
            .then_some(vp)
    }

    /// A lowered math's expression (ADR 0046): math text `id` with `post`,
    /// made from its leaves only while `value` is missing, as a build makes
    /// it. Text no build makes an expression of (a `clamp`, text that does
    /// not parse, no leaf) is NaN, the numeric math's
    /// expression, and no failure: the value was lowered all the same.
    pub(super) fn blank_source(
        &mut self,
        id: ExprId,
        post: Post,
        t: TemplateId,
        value: Option<GraphNode>,
    ) -> Def {
        if !self.makes_blank(id) {
            return Def::Const(Known::of(f64::NAN));
        }
        let mut plans = Vec::new();
        occurrences(&self.c.plans.arena, id, &mut plans);
        if plans.is_empty() {
            return Def::Const(Known::of(f64::NAN));
        }
        // A blank template reads the value first; a written one (#3471)
        // only its leaves.
        let mut leaves: Vec<GraphNode> = value.into_iter().collect();
        let mut math = Vec::with_capacity(plans.len());
        let shaped = self.bind_leaves(&plans, t, &mut leaves, &mut math);
        let template = self.g.templates.len() as u32;
        self.g.templates.push(TemplateOp {
            expr: id,
            post,
            math,
            shaped,
            blank: value.is_some(),
            lone: false,
        });
        Def::op(GraphOp::Template(template), leaves)
    }

    /// Whether a build makes a lowered math's expression of math text
    /// `id`: recorded, with no function the engine does not read (a
    /// `clamp`), and parsed.
    fn makes_blank(&mut self, id: ExprId) -> bool {
        let c = self.c;
        let Some(sym) = c.plans.sym_text.get(&id) else {
            return false;
        };
        if c.plans.arena.calls_outside_engine(id) || id_has_leafless_text(c, id) {
            return false;
        }
        let engine = self.engine.get_or_insert_with(crate::sym::Engine::new);
        match c.plans.sym_trees.get(&id) {
            Some(cached) => cached
                .get_or_init(|| sym.parse_tree(c.dast, engine))
                .is_ok(),
            None => sym.parse_tree::<RefId>(c.dast, engine).is_ok(),
        }
    }
}

/// Whether math text `id` has no reference leaf: nothing a value of it can
/// be missing by.
fn id_has_leafless_text(c: CompiledRef<'_>, id: ExprId) -> bool {
    let mut plans = Vec::new();
    occurrences(&c.plans.arena, id, &mut plans);
    plans.is_empty()
}

/// Stamping, math text: a symbolic math's text spelled and checked.
impl Stamp<'_> {
    /// Math text `id` as spelled.
    fn sym_text(&self, id: ExprId) -> String {
        self.c.plans.sym_text[&id].spell(self.c.dast)
    }

    /// Whether math text `id` is math a build can make, as every build
    /// checks it: recorded, with no numeric-only function, and parsed (or
    /// a constant all the same).
    fn check_sym_text(&mut self, id: ExprId) {
        let c = self.c;
        let Some(sym) = c.plans.sym_text.get(&id) else {
            self.fail(Error::BadMath {
                text: format!("{:?}", c.plans.arena.get(id)),
                reason: "no math text recorded".into(),
            });
            return;
        };
        if self.failure.is_some() {
            return;
        }
        let text = sym.spell(c.dast);
        if c.plans.arena.has_call(id) {
            self.fail(Error::BadMath {
                text,
                reason: "clamp is for numeric math only".into(),
            });
            return;
        }
        let engine = self.engine.get_or_insert_with(crate::sym::Engine::new);
        let parsed;
        let tree = if let Some(cached) = c.plans.sym_trees.get(&id) {
            cached.get_or_init(|| sym.parse_tree(c.dast, engine))
        } else {
            parsed = sym.parse_tree::<RefId>(c.dast, engine);
            &parsed
        };
        if let Err(reason) = tree
            && sym.parse_constant(c.dast, engine).is_err()
        {
            let reason = reason.clone();
            self.fail(Error::BadMath { text, reason });
        }
    }
}

/// Every reference leaf of expression `id`, in order, once per occurrence.
fn occurrences(arena: &Arena<RefId>, id: ExprId, out: &mut Vec<RefId>) {
    match arena.get(id) {
        Expr::Cell(p) => out.push(*p),
        Expr::Num(_) | Expr::Sym(_) => {}
        Expr::Add(a, b) | Expr::Sub(a, b) | Expr::Mul(a, b) | Expr::Div(a, b) | Expr::Pow(a, b) => {
            occurrences(arena, *a, out);
            occurrences(arena, *b, out);
        }
        Expr::Neg(a) => occurrences(arena, *a, out),
        Expr::Call(_, args) | Expr::Operator(args) | Expr::Shape(args) | Expr::Written(args) => {
            for &a in args {
                occurrences(arena, a, out);
            }
        }
    }
}
