//! Reading a record from another template: an extend whose referent sits
//! in another template (`<point extend="$r[2].P" y="5"/>`) rebases each of
//! the referent's references through the path the extend names, so a `$v`
//! in the referent's attribute means what it means at the referent, in the
//! iteration the path names.

use crate::compile::*;

/// Rewrites a record read through an extend's `path`: each reference in
/// it composed with the path (`rebase_ref`), each math text's references
/// too (`rebase_expr`).
struct Rebaser<'r, 'a> {
    rd: SourceReader<'a>,
    ar: &'r mut Arenas,
    path: RefId,
    /// How many templates the path enters.
    down: u32,
}

/// What rewrites the references of a record read from where another
/// element sits.
pub(in crate::compile) trait Rewriter {
    fn reference(&mut self, p: &mut RefId);
    fn expr(&mut self, id: &mut ExprId);
    /// Whether `nodes` are text and references, no element among them:
    /// content read where it is written ([`Arenas::written_at`]).
    fn no_elements(&self, nodes: &[NodeId]) -> bool;
    /// Whether the record is read from the same template, so the nodes its
    /// children name mean what they did.
    fn same_template(&self) -> bool {
        false
    }
}

impl Rewriter for Rebaser<'_, '_> {
    fn reference(&mut self, p: &mut RefId) {
        *p = self.rd.rebase_ref(self.ar, self.path, self.down, *p);
    }

    fn expr(&mut self, id: &mut ExprId) {
        *id = self.rd.rebase_expr(self.ar, self.path, self.down, *id);
    }

    fn no_elements(&self, nodes: &[NodeId]) -> bool {
        let d = self.rd.dast;
        nodes.iter().all(|&n| d.kind(n) != NodeKind::Element)
    }
}

/// Reading the source, a record from another template: the referent's
/// references rebased through the path an extend names. Run by planning, for an
/// extend whose referent is in another template.
impl<'a> SourceReader<'a> {
    /// Record `record`, the referent's, as read from the template the
    /// extend `path` is planned from: every reference in it composed with
    /// `path` (`rebase_ref`), every math text's references too; and whether
    /// it lost content ([`record::Record::rebase`]).
    pub(in crate::compile) fn rebase_record(
        &self,
        ar: &mut Arenas,
        path: RefId,
        mut record: record::Record,
    ) -> (record::Record, record::Lost) {
        let down = self.levels_entered(ar, path);
        let mut rw = Rebaser {
            rd: *self,
            ar,
            path,
            down,
        };
        let lost = record.rebase(&mut rw);
        (record, lost)
    }

    /// Source `source`, planned where the referent sits, as read from the
    /// template the extend `path` is planned from (ADR 0056: a copy's
    /// table-planned attribute).
    pub(in crate::compile) fn rebase_source(
        &self,
        ar: &mut Arenas,
        path: RefId,
        mut source: Source,
    ) -> Source {
        let down = self.levels_entered(ar, path);
        let mut rw = Rebaser {
            rd: *self,
            ar,
            path,
            down,
        };
        crate::compile::ir::record::rebase_source(&mut source, &mut rw);
        source
    }

    /// A `<math>`'s parsed text `math`, the referent's, as read from the
    /// template the extend `path` is planned from: each expression's
    /// references composed with `path` (`rebase_expr`).
    pub(in crate::compile) fn rebase_math(
        &self,
        ar: &mut Arenas,
        path: RefId,
        math: ParsedMath,
    ) -> ParsedMath {
        let down = self.levels_entered(ar, path);
        match math {
            ParsedMath::Expr(id) => ParsedMath::Expr(self.rebase_expr(ar, path, down, id)),
            ParsedMath::Held(id, ids) => ParsedMath::Held(
                self.rebase_expr(ar, path, down, id),
                ids.into_iter()
                    .map(|id| self.rebase_expr(ar, path, down, id))
                    .collect(),
            ),
            ParsedMath::Entries(ids) => ParsedMath::Entries(
                ids.into_iter()
                    .map(|id| self.rebase_expr(ar, path, down, id))
                    .collect(),
            ),
            ParsedMath::Bracketed(shape, parts) => ParsedMath::Bracketed(
                shape,
                parts
                    .into_iter()
                    .map(|part| match part {
                        BracketPart::Value(id) => {
                            BracketPart::Value(self.rebase_expr(ar, path, down, id))
                        }
                        BracketPart::List(p, id) => BracketPart::List(
                            self.rebase_ref(ar, path, down, p),
                            self.rebase_expr(ar, path, down, id),
                        ),
                    })
                    .collect(),
            ),
        }
    }

    /// Plan `inner`, planned from the template `path` reaches, as a plan
    /// from the template `path` is planned from ([`Self::rebase_ref`]).
    pub(in crate::compile) fn rebase_ref_through(
        &self,
        ar: &mut Arenas,
        path: RefId,
        inner: RefId,
    ) -> RefId {
        let down = self.levels_entered(ar, path);
        self.rebase_ref(ar, path, down, inner)
    }

    /// How many templates the steps of `path` enter: an index into a
    /// repeat or a select, an interface name into a branch. A name after a
    /// pick (`$s[2].x`) is in the option the pick entered.
    fn levels_entered(&self, ar: &Arenas, path: RefId) -> u32 {
        let steps = &ar.refs[path.index()].steps;
        (0..steps.len()).filter(|&k| enters_at(steps, k)).count() as u32
    }

    /// Plan `inner`, planned from the referent's template `down` levels
    /// below the template `path` reaches after its hops, as a plan from
    /// the template `path` is planned from: the path to the template
    /// `inner`'s hops reach, then `inner`'s steps, with an iteration index
    /// `inner` names by hops named as the path names it.
    pub(in crate::compile) fn rebase_ref(
        &self,
        ar: &mut Arenas,
        path: RefId,
        down: u32,
        inner: RefId,
    ) -> RefId {
        let path_plan = ar.refs[path.index()].clone();
        let inner_plan = ar.refs[inner.index()].clone();
        let (hops, mut steps) = if inner_plan.hops >= down {
            (path_plan.hops + inner_plan.hops - down, Vec::new())
        } else {
            // The path's steps up to the one entering the level `inner`
            // is rooted at.
            let want = down - inner_plan.hops;
            let mut entered = 0;
            let mut prefix = Vec::new();
            let mut steps = path_plan.steps.iter().enumerate().peekable();
            while let Some((k, step)) = steps.next() {
                prefix.push(step.clone());
                if enters_at(&path_plan.steps, k) {
                    entered += 1;
                    if entered == want {
                        // The pick as one option's goes with the pick
                        // (#3894).
                        if let Some(&(_, next @ Step::InOption(_))) = steps.peek() {
                            prefix.push(next.clone());
                        }
                        break;
                    }
                }
            }
            (path_plan.hops, prefix)
        };
        // An iteration index in `inner`'s own indices: `k` templates up
        // from the referent is a level the path entered, whose index the
        // path's step gives, or above the path's start.
        let index_at_level = |level: u32| -> Option<IndexPlan> {
            let mut entered = 0;
            for (k, step) in path_plan.steps.iter().enumerate() {
                entered += u32::from(enters_at(&path_plan.steps, k));
                if let Step::Iter(ip) | Step::Item(Collection::Picks, ip) = step
                    && entered == level
                {
                    return Some(ip.clone());
                }
            }
            None
        };
        for step in &inner_plan.steps {
            steps.push(match step {
                Step::Iter(ip) | Step::Item(_, ip) => {
                    let mut terms = Vec::new();
                    for term in &ip.terms {
                        match term {
                            IndexTerm::Const(k) => terms.push(IndexTerm::Const(*k)),
                            IndexTerm::Iter(k) if *k < down => {
                                match index_at_level(down - *k) {
                                    Some(at) => terms.extend(at.terms),
                                    // A level entered by a branch has no
                                    // iteration: the index names nothing.
                                    None => terms.push(IndexTerm::Const(0)),
                                }
                            }
                            IndexTerm::Iter(k) => {
                                terms.push(IndexTerm::Iter(path_plan.hops + *k - down))
                            }
                            IndexTerm::Holding(h) if h.hops < down => {
                                let at = index_at_level(down - h.hops)
                                    .unwrap_or_else(|| IndexPlan::constant(0));
                                terms.push(h.at(&at).unwrap_or_else(|| {
                                    ar.warn(
                                        path_plan.node,
                                        "cells-unsupported",
                                        "unsupported: a shape's vertex, of a repeat with several points an iteration, read again at a place a value gives",
                                    );
                                    IndexTerm::Const(0)
                                }));
                            }
                            IndexTerm::Holding(h) => terms.push(IndexTerm::Holding(Holding {
                                hops: path_plan.hops + h.hops - down,
                                ..*h
                            })),
                            // The cell is read from where the referent sits.
                            IndexTerm::Cell(p, neg) => terms
                                .push(IndexTerm::Cell(self.rebase_ref(ar, path, down, *p), *neg)),
                        }
                    }
                    let ip = IndexPlan { terms };
                    match step {
                        Step::Iter(_) => Step::Iter(ip),
                        Step::Item(c, _) => Step::Item(*c, ip),
                        _ => unreachable!(),
                    }
                }
                other => other.clone(),
            });
        }
        // An entry's index is a literal or a cell, read from where the
        // referent sits.
        let entries = inner_plan
            .entries
            .iter()
            .map(|entry| EntryIndex {
                index: IndexPlan {
                    terms: entry
                        .index
                        .terms
                        .iter()
                        .map(|term| match term {
                            IndexTerm::Cell(p, neg) => {
                                IndexTerm::Cell(self.rebase_ref(ar, path, down, *p), *neg)
                            }
                            other => other.clone(),
                        })
                        .collect(),
                },
                width: entry.width,
            })
            .collect();
        let plan = RefPlan {
            then: inner_plan.then,
            hops,
            steps,
            prop: inner_plan.prop,
            entries,
            display: RefDisplay::Spelled(
                format!(
                    "{} (of {})",
                    display_of(self.dast, &inner_plan),
                    display_of(self.dast, &path_plan)
                )
                .into(),
            ),
            node: inner_plan.node,
        };
        let new = ar.push_ref(plan);
        ar.read_as(new, inner);
        new
    }

    /// Expression `id`, its cell leaves rebased (`rebase_ref`), as a new
    /// expression; its symbolic text, when it has one, rebased with it.
    fn rebase_expr(&self, ar: &mut Arenas, path: RefId, down: u32, id: ExprId) -> ExprId {
        let e = ar.arena.get(id).clone();
        let out = match e {
            Expr::Num(v) => Expr::Num(v),
            Expr::Sym(s) => Expr::Sym(self.rebase_spelled(ar, path, down, &s)),
            Expr::Cell(p) => Expr::Cell(self.rebase_ref(ar, path, down, p)),
            Expr::Neg(a) => {
                let a = self.rebase_expr(ar, path, down, a);
                Expr::Neg(a)
            }
            Expr::Call(f, args) => {
                let args = args
                    .into_iter()
                    .map(|a| self.rebase_expr(ar, path, down, a))
                    .collect();
                Expr::Call(f, args)
            }
            Expr::Shape(xs) => Expr::Shape(
                xs.into_iter()
                    .map(|a| self.rebase_expr(ar, path, down, a))
                    .collect(),
            ),
            Expr::Operator(args) => Expr::Operator(
                args.into_iter()
                    .map(|a| self.rebase_expr(ar, path, down, a))
                    .collect(),
            ),
            Expr::Written(args) => Expr::Written(
                args.into_iter()
                    .map(|a| self.rebase_expr(ar, path, down, a))
                    .collect(),
            ),
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => {
                let (na, nb) = (
                    self.rebase_expr(ar, path, down, a),
                    self.rebase_expr(ar, path, down, b),
                );
                e.with_operands(na, nb)
            }
        };
        let new = ar.arena.push(out);
        if let Some(text) = ar.sym_text.get(&id).cloned() {
            let text = match text {
                SymText::Nodes { nodes, plans, opts } => SymText::Nodes {
                    nodes,
                    opts,
                    plans: plans
                        .iter()
                        .map(|&p| self.rebase_ref(ar, path, down, p))
                        .collect(),
                },
                SymText::Leaf(p) => SymText::Leaf(self.rebase_ref(ar, path, down, p)),
                SymText::Piece(p) => SymText::Piece(self.rebase_ref(ar, path, down, p)),
                SymText::Exact(s) => SymText::Exact(s),
                SymText::Spelled(s) => SymText::Spelled(self.rebase_spelled(ar, path, down, &s)),
                SymText::SpelledAs(s, opts) => {
                    SymText::SpelledAs(self.rebase_spelled(ar, path, down, &s), opts)
                }
            };
            ar.sym_text.insert(new, text);
        }
        new
    }

    /// Text `text` spelled for the engine, each `cellN<plan>` leaf naming
    /// its plan rebased (`rebase_ref`).
    fn rebase_spelled(&self, ar: &mut Arenas, path: RefId, down: u32, text: &str) -> String {
        respelled(ar, text, &mut |ar, p| self.rebase_ref(ar, path, down, p))
    }
}

/// Whether step `k` of `steps` enters a template the one before it has not
/// ([`enters_template`]).
fn enters_at(steps: &[Step], k: usize) -> bool {
    enters_template(&steps[k])
        && !(matches!(steps[k], Step::Iface(..))
            && k > 0
            && matches!(steps[k - 1], Step::Item(Collection::Picks, _)))
}

/// Whether a step enters another template: an index into a repeat or a
/// select's picks, an interface name into a branch. A gathered item or a
/// list's point stays in the template.
pub(in crate::compile) fn enters_template(step: &Step) -> bool {
    matches!(
        step,
        Step::Iter(_) | Step::Item(Collection::Picks, _) | Step::Iface(..)
    )
}

/// Text `text` spelled for the engine, each `cellN<plan>` leaf in it naming
/// what `to` gives for its plan.
pub(in crate::compile) fn respelled(
    ar: &mut Arenas,
    text: &str,
    to: &mut dyn FnMut(&mut Arenas, RefId) -> RefId,
) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find("cellN") {
        let (before, after) = rest.split_at(i + "cellN".len());
        out.push_str(before);
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        let (n, tail) = after.split_at(digits);
        match n.parse::<usize>() {
            Ok(k) if k < ar.refs.len() => {
                let q = to(ar, RefId::from_index(k));
                out.push_str(&q.index().to_string());
            }
            _ => out.push_str(n),
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}
