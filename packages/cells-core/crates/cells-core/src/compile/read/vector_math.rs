//! A point written as arithmetic over tuples and points (ADR 0083):
//! `(3,4) + 2(1,-1)`, `2$m - 3$P`, `($P + $Q)/2`. The current core
//! evaluates such math as a vector; here each coordinate is the same
//! arithmetic over the coordinates, scalars shared, lowered as any math.

use crate::compile::*;

/// What part of a point's text is: a scalar, a pair of coordinates, or a
/// matrix.
enum Part {
    Scalar(ExprId),
    Pair([ExprId; 2]),
    /// A reference to a `<matrix>`, which multiplies a pair as a column
    /// (`$A$P`, #3326).
    Matrix(RefId, ComponentType),
}

/// Reading the source, a point as vector arithmetic.
impl SourceReader<'_> {
    /// The coordinates of math text `toks` that is arithmetic over pairs
    /// (`(a, b)`) and points (a reference to one): sums and differences of
    /// pairs, a pair times or over a scalar, a pair negated. `None` for text
    /// that is no such pair (a scalar, a product of pairs, a tuple of other
    /// than two entries).
    pub(in crate::compile) fn vector_point(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        toks: &[Token],
    ) -> Result<Option<[ExprId; 2]>> {
        let Ok(id) = crate::compile::ir::lower::parse(toks, &mut ar.arena) else {
            return Ok(None);
        };
        Ok(match self.part(ar, t, id)? {
            Some(Part::Pair(xy)) => Some(xy),
            // Arithmetic over maths that may come to be pairs (`2$i`).
            Some(Part::Scalar(id)) if !matches!(ar.arena.get(id), Expr::Cell(_)) => {
                self.as_pair(ar, t, id)
            }
            _ => None,
        })
    }

    /// Whether element `e` of template `t` writes no content of its own and
    /// is an extend or a copy of a `<math>` written as a pair.
    fn copies_a_pair(&self, ar: &Arenas, mut t: TemplateId, mut e: ElemId) -> bool {
        // A chain longer than this is a cycle.
        for _ in 0..16 {
            let el = self.elem(t, e);
            if el.node == NodeId::NONE
                || el.component_type.resolve_prop("entries").is_none()
                || self
                    .math_text(self.dast.children(el.node))
                    .is_ok_and(|mt| !mt.tokens().is_empty())
            {
                return false;
            }
            let Some(p) = el.extend.filter(|p| {
                let plan = &ar.refs[p.index()];
                plan.prop.is_none() && plan.entries.is_empty()
            }) else {
                return false;
            };
            let Some(of) = self.static_target(ar, t, p) else {
                return false;
            };
            (t, e) = of;
            if self.held_entries(ar, t, e) == Some(2) || self.writes_a_vector(t, e) {
                return true;
            }
        }
        false
    }

    /// A coordinate `id` that vector arithmetic gives, as one written there
    /// is ([`Self::plan_coord`]): its number, or its math where what it
    /// reads gives none (`$m + (1,1)` of an `$m` that is `(a,2)`).
    pub(in crate::compile) fn plan_vector_coord(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        id: ExprId,
    ) -> Source {
        let mut toks = Vec::new();
        if !tokens_of(&ar.arena, id, &mut toks) {
            toks.clear();
        }
        self.plan_coord(ar, t, id, &toks)
    }

    /// The points of a point list written as vector arithmetic
    /// (`vertices="2(2,-3)+(3,4) 3$P $P+2$m"`), its items the pieces
    /// between spaces outside any bracket pair, as the current core splits
    /// one; `None` when an item is no point of [`Self::vector_point`], one
    /// reference or a math that is no point ([`Self::whole_math_point`]).
    pub(in crate::compile) fn vector_point_list(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        nodes: &[NodeId],
        toks: &[Token],
    ) -> Result<Option<Vec<GivenPoint>>> {
        let Some(items) = self.items_between_spaces(nodes, toks) else {
            return Ok(None);
        };
        let mut out = Vec::with_capacity(items.len());
        for item in items {
            match item {
                [Token::Cell(p)] => out.push(GivenPoint::Ref(*p)),
                _ => match self.vector_point(ar, t, item)? {
                    Some([x, y]) => out.push(GivenPoint::Tuple([
                        self.plan_vector_coord(ar, t, x),
                        self.plan_vector_coord(ar, t, y),
                    ])),
                    // A symbol among them keeps its math (#4070).
                    None => match self.whole_math_point(ar, t, item) {
                        Some(point) => out.push(point),
                        None => return Ok(None),
                    },
                },
            }
        }
        Ok(Some(out))
    }

    /// The piece between spaces of `toks`, the tokens of `nodes`, that
    /// starts at token `i` ([`Self::items_between_spaces`]).
    pub(in crate::compile) fn item_at<'t>(
        &self,
        nodes: &[NodeId],
        toks: &'t [Token],
        i: usize,
    ) -> Option<&'t [Token]> {
        let mut start = 0;
        self.items_between_spaces(nodes, toks)?
            .into_iter()
            .find(|item| {
                start += item.len();
                start - item.len() == i
            })
    }

    /// `toks`, the tokens of `nodes`, split where the text has a space
    /// outside any bracket pair; `None` when the text does not tokenize
    /// to them.
    fn items_between_spaces<'t>(
        &self,
        nodes: &[NodeId],
        toks: &'t [Token],
    ) -> Option<Vec<&'t [Token]>> {
        let d = self.dast;
        let mut cuts = Vec::new();
        let (mut at, mut depth) = (0usize, 0i32);
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Text => {
                    let text = d.str(n);
                    let mut word = String::new();
                    let flush = |word: &mut String, at: &mut usize, depth: &mut i32| {
                        let mut run = Vec::new();
                        expr::tokenize(word, &mut run).ok()?;
                        for tok in &run {
                            if tok.opens() {
                                *depth += 1;
                            } else if tok.closes() {
                                *depth -= 1;
                            }
                        }
                        *at += run.len();
                        word.clear();
                        Some(())
                    };
                    for c in text.chars() {
                        if c.is_whitespace() {
                            flush(&mut word, &mut at, &mut depth)?;
                            if depth == 0 && at > 0 && cuts.last() != Some(&at) {
                                cuts.push(at);
                            }
                        } else {
                            word.push(c);
                        }
                    }
                    flush(&mut word, &mut at, &mut depth)?;
                }
                NodeKind::Macro => at += 1,
                _ => {}
            }
        }
        if at != toks.len() {
            return None;
        }
        let mut items = Vec::new();
        let mut start = 0;
        for cut in cuts.into_iter().chain([toks.len()]) {
            if cut > start {
                items.push(&toks[start..cut]);
            }
            start = cut;
        }
        Some(items)
    }

    /// The coordinates of scalar `id` where it is a math whose value may be
    /// a pair ([`Self::names_live_math`]), one times or over a scalar, or a
    /// sum of such: its entries, missing while it has none.
    /// Each is noted ([`Arenas::read_as_pairs`]).
    fn as_pair(&self, ar: &mut Arenas, t: TemplateId, id: ExprId) -> Option<[ExprId; 2]> {
        let noted = ar.read_as_pairs.len();
        let xy = self.entries_as_pair(ar, t, id);
        if xy.is_none() {
            ar.read_as_pairs.truncate(noted);
        }
        xy
    }

    /// [`Self::as_pair`], which takes back what this notes where it is None.
    fn entries_as_pair(&self, ar: &mut Arenas, t: TemplateId, id: ExprId) -> Option<[ExprId; 2]> {
        let e = ar.arena.get(id).clone();
        let each = |ar: &mut Arenas, xy: [Expr<RefId>; 2]| Some(xy.map(|x| ar.arena.push(x)));
        match e {
            Expr::Cell(p) => {
                if !self.names_live_math(ar, t, p) {
                    return None;
                }
                let ty = self.ref_target_type(ar, t, p).ok()??;
                let x = self.plan_entry_inside(ar, (p, ty), &[1])?;
                let y = self.plan_entry_inside(ar, (p, ty), &[2])?;
                ar.read_as_pairs.push(p);
                each(ar, [x, y].map(Expr::Cell))
            }
            Expr::Add(a, b) | Expr::Sub(a, b) => {
                let [ax, ay] = self.as_pair(ar, t, a)?;
                let [bx, by] = self.as_pair(ar, t, b)?;
                each(ar, [e.with_operands(ax, bx), e.with_operands(ay, by)])
            }
            // A product of two that may be pairs is none.
            Expr::Mul(a, b) => match (self.as_pair(ar, t, a), self.as_pair(ar, t, b)) {
                (Some([x, y]), None) => each(ar, [Expr::Mul(x, b), Expr::Mul(y, b)]),
                (None, Some([x, y])) => each(ar, [Expr::Mul(a, x), Expr::Mul(a, y)]),
                _ => None,
            },
            Expr::Div(a, b) if self.as_pair(ar, t, b).is_none() => {
                let [x, y] = self.as_pair(ar, t, a)?;
                each(ar, [Expr::Div(x, b), Expr::Div(y, b)])
            }
            Expr::Neg(a) => {
                let [x, y] = self.as_pair(ar, t, a)?;
                each(ar, [Expr::Neg(x), Expr::Neg(y)])
            }
            _ => None,
        }
    }

    /// Expression `id` as a scalar or a pair; `None` where it is neither
    /// (a pair where a scalar must be).
    fn part(&self, ar: &mut Arenas, t: TemplateId, id: ExprId) -> Result<Option<Part>> {
        use Part::{Matrix, Pair, Scalar};
        let e = ar.arena.get(id).clone();
        let pair = |ar: &mut Arenas, x: Expr<RefId>, y: Expr<RefId>| {
            Pair([ar.arena.push(x), ar.arena.push(y)])
        };
        Ok(Some(match e {
            Expr::Num(_) | Expr::Sym(_) => Scalar(id),
            Expr::Cell(p) => {
                // A point, or a math holding a pair (ADR 0064 §1), whose `x`
                // and `y` are its entries.
                let whole = self
                    .static_target(ar, t, p)
                    .filter(|_| ar.refs[p.index()].prop.is_none());
                let pair_math = whole.and_then(|(rt, re)| self.held_entries(ar, rt, re)) == Some(2);
                // One in angle brackets, held whole (#4400), or a copy or an
                // extend of a pair, which holds what that one does (#5260).
                let vector = whole.is_some_and(|(rt, re)| {
                    ar.refs[p.index()].entries.is_empty()
                        && (self.writes_a_vector(rt, re) || self.copies_a_pair(ar, rt, re))
                });
                let matrix = match self.ref_target_type(ar, t, p)? {
                    Some(ty)
                        if ty.def().flags.matrix
                            && ar.refs[p.index()].prop.is_none()
                            && ar.refs[p.index()].entries.is_empty() =>
                    {
                        Some(ty)
                    }
                    _ => None,
                };
                if let Some(ty) = matrix {
                    Matrix(p, ty)
                } else if pair_math {
                    let x = self.plan_entry(ar, t, p, 1)?;
                    let y = self.plan_entry(ar, t, p, 2)?;
                    pair(ar, Expr::Cell(x), Expr::Cell(y))
                } else if vector
                    && let Some(ty) = self.ref_target_type(ar, t, p)?
                    && let Some(x) = self.plan_entry_inside(ar, (p, ty), &[1])
                    && let Some(y) = self.plan_entry_inside(ar, (p, ty), &[2])
                {
                    pair(ar, Expr::Cell(x), Expr::Cell(y))
                } else if self.ref_value_kind(ar, t, p) == Some(ValueKind::Point) {
                    let [x, y] = match coordinates_named(ar, p) {
                        Some(xy) => xy,
                        None => [
                            self.plan_with_prop(ar, t, p, "x")?,
                            self.plan_with_prop(ar, t, p, "y")?,
                        ],
                    };
                    pair(ar, Expr::Cell(x), Expr::Cell(y))
                } else {
                    Scalar(id)
                }
            }
            Expr::Shape(xs) => match xs[..] {
                [x, y] => match (self.part(ar, t, x)?, self.part(ar, t, y)?) {
                    (Some(Scalar(x)), Some(Scalar(y))) => Pair([x, y]),
                    _ => return Ok(None),
                },
                _ => return Ok(None),
            },
            Expr::Add(a, b) | Expr::Sub(a, b) => {
                match (self.part(ar, t, a)?, self.part(ar, t, b)?) {
                    (Some(Scalar(_)), Some(Scalar(_))) => Scalar(id),
                    (Some(Pair([ax, ay])), Some(Pair([bx, by]))) => {
                        pair(ar, e.with_operands(ax, bx), e.with_operands(ay, by))
                    }
                    // A math that may come to be a pair (a math input's)
                    // beside one is read as one, a blank while it is none
                    // (VALUES-2.3, #5868).
                    (Some(Pair([ax, ay])), Some(Scalar(b)))
                        if let Some([bx, by]) = self.as_pair(ar, t, b) =>
                    {
                        pair(ar, e.with_operands(ax, bx), e.with_operands(ay, by))
                    }
                    (Some(Scalar(a)), Some(Pair([bx, by])))
                        if let Some([ax, ay]) = self.as_pair(ar, t, a) =>
                    {
                        pair(ar, e.with_operands(ax, bx), e.with_operands(ay, by))
                    }
                    _ => return Ok(None),
                }
            }
            Expr::Mul(a, b) => match (self.part(ar, t, a)?, self.part(ar, t, b)?) {
                (Some(Scalar(_)), Some(Scalar(_))) => Scalar(id),
                // A 2 by 2 matrix times a pair, the pair a column: each
                // coordinate a row of the matrix dotted with it.
                (Some(Matrix(m, ty)), Some(Pair([x, y]))) => {
                    let row = |ar: &mut Arenas, i: i64| {
                        let mut terms = [x, y];
                        for (j, term) in (1..).zip(terms.iter_mut()) {
                            let entry = self.plan_matrix_entry(ar, (m, ty), (i, j))?;
                            let a = ar.arena.push(Expr::Cell(entry));
                            *term = ar.arena.push(Expr::Mul(a, *term));
                        }
                        Some(ar.arena.push(Expr::Add(terms[0], terms[1])))
                    };
                    match (row(ar, 1), row(ar, 2)) {
                        (Some(px), Some(py)) => Pair([px, py]),
                        _ => return Ok(None),
                    }
                }
                (Some(Scalar(s)), Some(Pair([x, y]))) | (Some(Pair([x, y])), Some(Scalar(s))) => {
                    pair(ar, Expr::Mul(s, x), Expr::Mul(s, y))
                }
                _ => return Ok(None),
            },
            Expr::Div(a, b) => match (self.part(ar, t, a)?, self.part(ar, t, b)?) {
                (Some(Scalar(_)), Some(Scalar(_))) => Scalar(id),
                (Some(Pair([x, y])), Some(Scalar(s))) => pair(ar, Expr::Div(x, s), Expr::Div(y, s)),
                _ => return Ok(None),
            },
            Expr::Neg(a) => match self.part(ar, t, a)? {
                Some(Scalar(_)) => Scalar(id),
                Some(Pair([x, y])) => pair(ar, Expr::Neg(x), Expr::Neg(y)),
                _ => return Ok(None),
            },
            Expr::Pow(a, b) => match (self.part(ar, t, a)?, self.part(ar, t, b)?) {
                (Some(Scalar(_)), Some(Scalar(_))) => Scalar(id),
                _ => return Ok(None),
            },
            Expr::Call(_, args) => {
                for a in args {
                    if !matches!(self.part(ar, t, a)?, Some(Scalar(_))) {
                        return Ok(None);
                    }
                }
                Scalar(id)
            }
            Expr::Operator(_) | Expr::Written(_) => return Ok(None),
        }))
    }
}

/// The two coordinates of the point plan `p` names by a prop of what holds
/// it: a circle's `center`, a line's `point1` or `points[1]` (#4449). None
/// for a component, or its own coordinates.
fn coordinates_named(ar: &mut Arenas, p: RefId) -> Option<[RefId; 2]> {
    let plan = ar.refs[p.index()].clone();
    let rp = plan.prop.filter(|rp| !rp.is_own_parts())?;
    let of = |j: usize| -> Option<RefPlan> {
        let mut plan = plan.clone();
        match plan.entries.last() {
            Some(point) if point.width == 2 => plan.entries.push(EntryIndex {
                index: IndexPlan::constant(j as i64 + 1),
                width: 1,
            }),
            Some(_) => return None,
            None => {
                let at = match rp.sel {
                    PropSel::Parts { list: false, .. } if rp.is_pair() => {
                        PropAt::Position(*rp.sel.parts().get(j)? as usize)
                    }
                    PropSel::At(PropAt::Item(k)) => PropAt::Coord(k, j),
                    _ => return None,
                };
                plan.prop = Some(RefProp::of(rp.of, PropSel::At(at)));
            }
        }
        plan.display = RefDisplay::Prop(Box::new(plan.display), ["x", "y"][j]);
        Some(plan)
    };
    let [x, y] = [of(0)?, of(1)?];
    Some([ar.push_ref(x), ar.push_ref(y)])
}

/// Pushes math text of `id`, every operation in it in parentheses; false
/// for one that has no text here.
fn tokens_of(arena: &Arena<RefId>, id: ExprId, out: &mut Vec<Token>) -> bool {
    let e = arena.get(id);
    let (op, a, b) = match e {
        Expr::Num(v) if *v >= 0.0 => {
            out.push(Token::Num(*v));
            return true;
        }
        Expr::Num(v) if *v < 0.0 => {
            out.extend([Token::LParen, Token::Op('-'), Token::Num(-v), Token::RParen]);
            return true;
        }
        Expr::Sym(name) => {
            out.push(Token::Ident(name.clone()));
            return true;
        }
        Expr::Cell(p) => {
            out.push(Token::Cell(*p));
            return true;
        }
        Expr::Call(f, args) => {
            out.extend([Token::Ident(f.name().into()), Token::LParen]);
            for (k, &a) in args.iter().enumerate() {
                if k > 0 {
                    out.push(Token::Comma);
                }
                if !tokens_of(arena, a, out) {
                    return false;
                }
            }
            out.push(Token::RParen);
            return f.engine_reads();
        }
        Expr::Neg(a) => {
            out.extend([Token::LParen, Token::Op('-')]);
            let read = tokens_of(arena, *a, out);
            out.push(Token::RParen);
            return read;
        }
        Expr::Add(a, b) => ('+', *a, *b),
        Expr::Sub(a, b) => ('-', *a, *b),
        Expr::Mul(a, b) => ('*', *a, *b),
        Expr::Div(a, b) => ('/', *a, *b),
        Expr::Pow(a, b) => ('^', *a, *b),
        _ => return false,
    };
    out.push(Token::LParen);
    let mut read = tokens_of(arena, a, out);
    out.push(Token::Op(op));
    read &= tokens_of(arena, b, out);
    out.push(Token::RParen);
    read
}
