//! Logic counted as a number: `<number convertBoolean>($n > 1) + $b</number>`
//! (VALUES-1.4, #3511). Every boolean written in the expression, a
//! comparison, logic or a word, is 1 or 0 in the arithmetic around it.
//! Each piece of logic is planned as a condition is, a hidden port; the
//! arithmetic around them is planned over those ports.

use super::*;
use crate::compile::ir::expr::{Arena, Func, Lowered, named_constant};
use std::ops::Range;

/// Whether `t` writes a boolean: a comparison, logic, a word, or a
/// function that tells one.
fn writes_boolean(t: &Token) -> bool {
    is_condition_token(t) || matches!(t, Token::Ident(w) if literal_word(w).is_some() || tells(w))
}

/// Whether `w` is a function whose value is true or false.
fn tells(w: &str) -> bool {
    ["isnumber", "isinteger", "isblank"]
        .iter()
        .any(|f| w.eq_ignore_ascii_case(f))
}

/// What the words `true` and `false` count as, in any case (VALUES-1.6).
fn literal_word(w: &str) -> Option<f64> {
    match w {
        w if w.eq_ignore_ascii_case("true") => Some(1.0),
        w if w.eq_ignore_ascii_case("false") => Some(0.0),
        _ => None,
    }
}

impl Planning<'_> {
    /// The value of a number that counts booleans (`convertBoolean`) whose
    /// content `nodes` writes one, over the `hidden` ports its element of
    /// `component_type` has so far; `None` where it writes none, and reads
    /// as any number's content does.
    pub(in crate::compile::stages::plan) fn plan_counted(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
        component_type: ComponentType,
        hidden: &mut Vec<Source>,
    ) -> Result<Option<Source>> {
        // Text that isn't read is the caller's to report.
        let Ok(text) = self.rd.math_text(nodes) else {
            return Ok(None);
        };
        if text.toks.len() < 2 || !text.toks.iter().any(writes_boolean) {
            return Ok(None);
        }
        let mut wiring = ElemWiring::continuing(component_type, hidden.clone());
        let compare = Compare::default();
        // A comparison of texts, of the whole content.
        let source = if spans_logic(&text.toks)
            && let Some(port) = self.plan_text_condition(t, scope, nodes, compare, &mut wiring)?
        {
            Source::computed(OpSpec::Truthy, vec![port])
        } else {
            let (mut toks, src) = self.condition_tokens(t, scope, nodes)?;
            let kinds = self.ref_kinds(t, &toks);
            let mut given = Vec::new();
            self.text_pieces((t, scope, nodes), &mut toks, &mut given, &mut wiring)?;
            let p = CondParser {
                t,
                toks: &toks,
                pos: 0,
                dast: self.rd.dast,
                src,
                compare,
                unordered: Vec::new(),
                unordered_by_value: Vec::new(),
                kinds,
                counting: true,
            };
            p.counted(self, &mut wiring, 0..toks.len(), given)?
        };
        *hidden = wiring
            .into_ports()
            .split_off(component_type.prop_defs().len());
        Ok(Some(source))
    }

    /// Each comparison of a text in brackets of `toks`, the tokens of
    /// `nodes` (`($ti = 7) + 1`), planned from the text as written, as a
    /// condition of its own is, its port pushed to `given` and its tokens
    /// the leaf that stands for it ([`piece_leaf`]).
    fn text_pieces(
        &mut self,
        (t, scope, nodes): (TemplateId, ElemId, &[NodeId]),
        toks: &mut Vec<Token>,
        given: &mut Vec<Port>,
        wiring: &mut ElemWiring,
    ) -> Result<()> {
        let (spelled, refs) = self.spelled(nodes);
        // The brackets and commas of the text and of its tokens, one for
        // one: what lies between two is the same in both.
        let marks: Vec<usize> = spelled
            .char_indices()
            .filter(|&(_, c)| matches!(c, '(' | ')' | ','))
            .map(|(i, _)| i)
            .collect();
        let at: Vec<usize> = (0..toks.len())
            .filter(|&i| matches!(toks[i], Token::LParen | Token::RParen | Token::Comma))
            .collect();
        let same = marks.len() == at.len()
            && marks.iter().zip(&at).all(|(&m, &k)| match toks[k] {
                Token::LParen => spelled[m..].starts_with('('),
                Token::RParen => spelled[m..].starts_with(')'),
                _ => spelled[m..].starts_with(','),
            });
        // Left to the parser, which refuses a text it reads.
        if !same {
            return Ok(());
        }
        let clauses = Clauses {
            t,
            scope,
            nodes,
            refs: &refs,
            compare: Compare::default(),
        };
        let mut found: Vec<(Range<usize>, RefId)> = Vec::new();
        let mut i = 0;
        while i < at.len() {
            // The part that starts after this mark, to the mark that ends it.
            let mut depth = 0i32;
            let end = (i + 1..at.len()).find(|&j| match toks[at[j]] {
                Token::LParen => {
                    depth += 1;
                    false
                }
                Token::RParen => {
                    depth -= 1;
                    depth < 0
                }
                _ => depth == 0,
            });
            let opens = !matches!(toks[at[i]], Token::RParen);
            // What a function that tells a boolean is asked of is the
            // condition parser's.
            if matches!(toks[at[i]], Token::LParen)
                && at[i] > 0
                && matches!(&toks[at[i] - 1], Token::Ident(w) if tells(w))
            {
                i = end.unwrap_or(at.len());
                continue;
            }
            if let Some(j) = end.filter(|_| opens)
                && spans_logic(&toks[at[i] + 1..at[j]])
                && let Some(port) =
                    self.plan_spelled_text(&clauses, &spelled[marks[i] + 1..marks[j]], wiring)?
            {
                let port = wiring.hidden(Source::computed(OpSpec::Truthy, vec![port]));
                found.push((at[i] + 1..at[j], piece_leaf(given.len())));
                given.push(port);
                i = j;
            } else {
                i += 1;
            }
        }
        for (span, leaf) in found.into_iter().rev() {
            toks.splice(span, [Token::Cell(leaf)]);
        }
        Ok(())
    }
}

/// Whether `toks` are logic as a whole: a comparison or a connective is
/// written outside every bracket.
fn spans_logic(toks: &[Token]) -> bool {
    let mut depth = 0i32;
    toks.iter().any(|t| {
        depth += i32::from(t.opens()) - i32::from(t.closes());
        depth == 0 && is_condition_token(t)
    })
}

impl CondParser<'_> {
    /// Whether the tokens in `span` write a boolean among other math.
    pub(super) fn counts(&self, span: &Range<usize>) -> bool {
        self.counting && span.len() > 1 && self.toks[span.clone()].iter().any(writes_boolean)
    }

    /// Whether the tokens in `span` are one call to a function that tells a
    /// boolean (`isnumber(x)`).
    pub(super) fn is_telling_call(&self, span: &Range<usize>) -> bool {
        matches!(&self.toks[span.clone()], [Token::Ident(w), Token::LParen, ..] if tells(w))
            && self.matching(span.start + 1).ok() == Some(span.end - 1)
    }

    /// The tokens in `span` as a number, each boolean in them 1 or 0;
    /// `pieces` are the ports of the leaves they hold already.
    pub(super) fn counted(
        &self,
        cp: &mut Planning,
        wiring: &mut ElemWiring,
        span: Range<usize>,
        mut pieces: Vec<Port>,
    ) -> Result<Source> {
        let toks = &self.toks[span.clone()];
        if spans_logic(toks) || self.is_telling_call(&span) {
            let mut p = CondParser {
                t: self.t,
                toks,
                pos: 0,
                dast: self.dast,
                src: self.src,
                compare: self.compare,
                unordered: Vec::new(),
                unordered_by_value: Vec::new(),
                kinds: self.kinds.clone(),
                counting: true,
            };
            let port = p.or(cp, wiring)?;
            if p.pos != toks.len() {
                return Err(p.err(format!("unexpected {:?}", toks[p.pos])));
            }
            // Two-valued, a blank in it false (VALUES-1.3).
            return Ok(Source::computed(OpSpec::Truthy, vec![port]));
        }
        // The arithmetic, parsed with a leaf in place of each piece of
        // logic, in an arena of its own.
        let mut text = Vec::new();
        self.with_leaves(cp, wiring, span, &mut text, &mut pieces)?;
        let mut arena: Arena<RefId> = Arena::default();
        let id = crate::compile::ir::lower::parse(&text, &mut arena).map_err(|r| self.err(r))?;
        self.arithmetic(cp, wiring, &arena, id, &pieces)
    }

    /// Appends the tokens in `span` to `out`, a word as the number it
    /// counts as, and each piece of logic as a leaf ([`piece_leaf`]) for
    /// the port pushed to `pieces`.
    fn with_leaves(
        &self,
        cp: &mut Planning,
        wiring: &mut ElemWiring,
        span: Range<usize>,
        out: &mut Vec<Token>,
        pieces: &mut Vec<Port>,
    ) -> Result<()> {
        let mut i = span.start;
        while i < span.end {
            match &self.toks[i] {
                Token::Ident(w) if let Some(v) = literal_word(w) => out.push(Token::Num(v)),
                Token::Ident(w)
                    if tells(w) && matches!(self.toks.get(i + 1), Some(Token::LParen)) =>
                {
                    let close = self.matching(i + 1)?;
                    self.piece(cp, wiring, i..close + 1, out, pieces)?;
                    i = close;
                }
                open if open.opens() => {
                    let close = self.matching(i)?;
                    out.push(open.clone());
                    for (k, part) in self.parts(i + 1..close).into_iter().enumerate() {
                        if k > 0 {
                            out.push(Token::Comma);
                        }
                        if spans_logic(&self.toks[part.clone()]) {
                            self.piece(cp, wiring, part, out, pieces)?;
                        } else {
                            self.with_leaves(cp, wiring, part, out, pieces)?;
                        }
                    }
                    out.push(self.toks[close].clone());
                    i = close;
                }
                tok => out.push(tok.clone()),
            }
            i += 1;
        }
        Ok(())
    }

    /// Appends to `out` the leaf for the logic in `span`, its port to
    /// `pieces`.
    fn piece(
        &self,
        cp: &mut Planning,
        wiring: &mut ElemWiring,
        span: Range<usize>,
        out: &mut Vec<Token>,
        pieces: &mut Vec<Port>,
    ) -> Result<()> {
        let source = self.counted(cp, wiring, span, Vec::new())?;
        out.push(Token::Cell(piece_leaf(pieces.len())));
        pieces.push(wiring.hidden(source));
        Ok(())
    }

    /// The parts of `span` between the commas outside its brackets.
    fn parts(&self, span: Range<usize>) -> Vec<Range<usize>> {
        let mut depth = 0i32;
        let mut parts = Vec::new();
        let mut start = span.start;
        for i in span.clone() {
            let t = &self.toks[i];
            depth += i32::from(t.opens()) - i32::from(t.closes());
            if depth == 0 && matches!(t, Token::Comma) {
                parts.push(start..i);
                start = i + 1;
            }
        }
        parts.push(start..span.end);
        parts
    }

    /// Expression `id` of `arena`, over references and the leaves of
    /// `pieces`, as a source over hidden ports: the operators math lowers
    /// to (`Expand::lower`).
    fn arithmetic(
        &self,
        cp: &mut Planning,
        wiring: &mut ElemWiring,
        arena: &Arena<RefId>,
        id: ExprId,
        pieces: &[Port],
    ) -> Result<Source> {
        let op = |cp: &mut Planning, wiring: &mut ElemWiring, spec: OpSpec, args: &[ExprId]| {
            let args = args
                .iter()
                .map(|&a| {
                    let a = self.arithmetic(cp, wiring, arena, a, pieces)?;
                    Ok(wiring.hidden(a))
                })
                .collect::<Result<Vec<_>>>()?;
            Ok::<_, Error>(Source::computed(spec, args))
        };
        Ok(match arena.get(id) {
            Expr::Num(v) => Source::constant(*v),
            Expr::Sym(s) => Source::constant(named_constant(s).unwrap_or(f64::NAN)),
            Expr::Cell(p) => match piece_of(*p, pieces.len()) {
                Some(k) => Source::own(pieces[k]),
                None => Source::math(cp.ar.arena.push(Expr::Cell(*p))),
            },
            Expr::Neg(a) => op(cp, wiring, OpSpec::Negate, &[*a])?,
            Expr::Add(a, b) => op(cp, wiring, OpSpec::Add, &[*a, *b])?,
            Expr::Sub(a, b) => op(cp, wiring, OpSpec::Sub, &[*a, *b])?,
            Expr::Mul(a, b) => op(cp, wiring, OpSpec::Mul, &[*a, *b])?,
            Expr::Div(a, b) => op(cp, wiring, OpSpec::Div, &[*a, *b])?,
            Expr::Pow(a, b) => op(cp, wiring, OpSpec::Pow, &[*a, *b])?,
            Expr::Call(f @ (Func::Min | Func::Max), args) => {
                let spec = match f {
                    Func::Min => OpSpec::Min,
                    _ => OpSpec::Max,
                };
                let mut acc = self.arithmetic(cp, wiring, arena, args[0], pieces)?;
                for &a in &args[1..] {
                    let a = self.arithmetic(cp, wiring, arena, a, pieces)?;
                    let (x, y) = (wiring.hidden(acc), wiring.hidden(a));
                    acc = Source::computed(spec, vec![x, y]);
                }
                acc
            }
            Expr::Call(f, args) => match (f, f.lowered()) {
                (_, Some(Lowered::Op(spec))) => op(cp, wiring, spec, args)?,
                (_, Some(Lowered::Recip(spec))) => {
                    let x = op(cp, wiring, spec, args)?;
                    let x = wiring.hidden(x);
                    Source::computed_k(OpSpec::RDiv, x, 1.0)
                }
                (_, Some(Lowered::OfRecip(spec))) => {
                    let x = self.arithmetic(cp, wiring, arena, args[0], pieces)?;
                    let x = wiring.hidden(x);
                    let x = wiring.hidden(Source::computed_k(OpSpec::RDiv, x, 1.0));
                    Source::computed(spec, vec![x])
                }
                (Func::Round, _) => op(cp, wiring, OpSpec::RoundMath, args)?,
                (Func::Floor, _) => op(cp, wiring, OpSpec::SnapFloor, args)?,
                (Func::Clamp, _) => op(cp, wiring, OpSpec::Vec(VecOp::Clamp), args)?,
                (Func::Mod, _) => op(cp, wiring, OpSpec::Mod, args)?,
                (Func::Atan2, _) => op(cp, wiring, OpSpec::Atan2, args)?,
                (Func::NPr, _) => op(cp, wiring, OpSpec::NPr, args)?,
                (Func::NCr, _) => op(cp, wiring, OpSpec::NCr, args)?,
                (Func::NthRoot, _) => op(cp, wiring, OpSpec::NthRoot, args)?,
                (f, None) => unreachable!("{f:?} lowers to one operator"),
            },
            Expr::Operator(_) | Expr::Shape(_) | Expr::Written(_) => {
                return Err(self.err(
                    "a number that counts true and false as 1 and 0 reads only arithmetic around \
                     them; write the rest in a number of its own"
                        .into(),
                ));
            }
        })
    }
}

/// The leaf standing for piece of logic `k` while the arithmetic around it
/// is parsed: no reference plan's, counted from the last id.
fn piece_leaf(k: usize) -> RefId {
    RefId::from_index(LAST_LEAF - k)
}

/// The highest a [`piece_leaf`] is: the one below [`RefId::NONE`].
const LAST_LEAF: usize = u32::MAX as usize - 2;

/// Which of the `n` pieces of logic `p` stands for, if it does.
fn piece_of(p: RefId, n: usize) -> Option<usize> {
    let k = LAST_LEAF.checked_sub(p.index())?;
    (k < n).then_some(k)
}

#[cfg(test)]
mod piece_leaf_tests {
    use super::*;

    /// A piece's leaf is no reference's, and not the sentinel for none.
    #[test]
    fn a_piece_leaf_is_not_none() {
        assert_ne!(piece_leaf(0), RefId::NONE);
        assert_eq!(piece_of(RefId::NONE, 3), None);
        assert_eq!(piece_of(piece_leaf(2), 3), Some(2));
        assert_eq!(piece_of(piece_leaf(3), 3), None);
    }
}
