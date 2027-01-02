//! Math text parsed by the symbolic engine and lowered into the parse arena
//! (ADR 0115): the compile's one reading of math text.
//!
//! The text's tokens are spelled as the engine reads them, each `$ref` its
//! leaf (`cellN<plan>`), parsed by math-expressions' text parser, and the
//! engine's expression lowered node by node into the [`Arena`]. A sum or
//! product of several terms becomes the chain of binary operators the
//! numeric lowering and its inverses read; what the arena has no node for
//! (a relation, logic, a call to another function) is
//! [`Expr::Written`], symbolic, which the engine reads from the text.

use crate::fx::HashMap;
use std::cell::RefCell;

use math_expressions as me;
use me::{MathConst, Number, TextToAst};

use super::RefId;
use super::expr::{Arena, Expr, ExprId, Func, Token, spell_into, too_deep};
use crate::limits::MAX_MATH_DEPTH;
use crate::sym::engine::{compile_text_options, has_blank, leaf_of};
use crate::sym::workarounds::{longest_chain, regroup_powers, signed_leaf, signs_apart};

thread_local! {
    /// The engine's parser the compile reads math text with: building one
    /// costs several parses (ADR 0115), so a thread keeps one.
    static PARSER: RefCell<TextToAst> = RefCell::new(TextToAst::new(compile_text_options()));
    /// What the engine parsed each text to, the text spelled with its
    /// references and its numbers each a leaf, numbered by where they first
    /// appear (`cellN0 + cellN1`): a repeat's or a generated document's
    /// elements write the same text over other references and numbers
    /// (`$c3 + 3`, `$c4 + 4`), parsed once.
    static PARSED: RefCell<HashMap<String, Result<me::Expr, String>>> =
        RefCell::new(HashMap::default());
}

thread_local! {
    /// What a parse fills and empties again, kept so that a parse
    /// allocates none of it.
    static SCRATCH: RefCell<Scratch> = RefCell::new(Scratch::default());
}

/// A parse's working buffers: the text as [`PARSED`] keys it, what each of
/// its leaves stands for, and how deep each node lowered is.
#[derive(Default)]
struct Scratch {
    text: String,
    leaves: Vec<Leaf>,
    depths: Vec<u32>,
}

/// What a leaf `cellN<k>` of a text as [`PARSED`] keys it stands for.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Leaf {
    Ref(RefId),
    Num(f64),
}

/// How many texts [`PARSED`] holds before it starts over.
const PARSED_TEXTS: usize = 4096;

/// Why text the engine reads only by filling in a missing operand is refused.
pub(crate) const MISSING: &str = "a missing operand";

/// The symbol the engine spells the blank as: no text at all.
const BLANK: &str = "\u{ff3f}";

/// `toks` parsed by the engine into `arena`, or why not: the one parse of
/// math text (ADR 0115). No text at all is the blank expression; text the
/// engine reads only by filling in a missing operand (`2 + * 3`, `x^()`)
/// is refused, as is text the tokenizer did not read ([`Token::Opaque`]),
/// which only a `<math>`'s own text hands to the engine whole (ADR 0083).
pub(crate) fn parse(toks: &[Token], arena: &mut Arena<RefId>) -> Result<ExprId, String> {
    let _s = crate::trace::tally("parse");
    // No text at all (`<math/>`, an `<answer>` with only an input): the
    // blank expression, a symbol the engine spells `＿`.
    if toks.is_empty() {
        return Ok(arena.push(Expr::Sym(BLANK.into())));
    }
    if let Some(Token::Opaque(reason)) = toks.iter().find(|t| matches!(t, Token::Opaque(_))) {
        return Err(reason.clone());
    }
    if toks.iter().any(|t| matches!(t, Token::Latex(_))) {
        return Err("LaTeX, which the engine reads".into());
    }
    SCRATCH.with(|scratch| {
        let mut scratch = scratch.borrow_mut();
        let Scratch {
            text,
            leaves,
            depths,
        } = &mut *scratch;
        text.clear();
        leaves.clear();
        depths.clear();
        // The references and numbers, each a leaf numbered by where it
        // first appears: equal ones share a leaf.
        spell_into(toks, text, |t| {
            let leaf = match t {
                Token::Cell(r) => Leaf::Ref(*r),
                Token::Num(v) => Leaf::Num(*v),
                _ => return None,
            };
            let same = |l: &Leaf| match (l, leaf) {
                (Leaf::Num(a), Leaf::Num(b)) => a.to_bits() == b.to_bits(),
                (a, b) => *a == b,
            };
            let k = leaves.iter().position(same).unwrap_or_else(|| {
                leaves.push(leaf);
                leaves.len() - 1
            });
            Some(k as u32)
        });
        PARSED.with(|parsed| {
            let mut parsed = parsed.borrow_mut();
            if !parsed.contains_key(text.as_str()) {
                if parsed.len() >= PARSED_TEXTS {
                    parsed.clear();
                }
                let e = engine_parse(text);
                parsed.insert(text.clone(), e);
            }
            let e = parsed[text.as_str()].as_ref().map_err(String::clone)?;
            let mut lower = Lower {
                base: arena.nodes.len(),
                arena,
                leaves,
                depths,
                exact: Vec::new(),
            };
            lower.expr(e)
        })
    })
}

/// Spelled math text as the engine parses it, flattened: a sum or product
/// one node of its terms.
pub(crate) fn engine_parse(text: &str) -> Result<me::Expr, String> {
    // The engine recurses through a long chain of terms (request 4).
    if longest_chain(text) > MAX_MATH_DEPTH {
        return Err(too_deep(MAX_MATH_DEPTH));
    }
    let e = PARSER
        .with(|p| p.borrow_mut().convert(&regroup_powers(text)))
        .map(|e| signs_apart(e, text))
        .map_err(|e| engine_reason(&e.to_string()))?;
    Ok(me::expr::flatten(e))
}

/// The engine's reason a text does not parse, as the compile gives it: its
/// own words, but for nesting past its limit, which is
/// [`too_deep`]'s.
/// Its position (` (at 17)`) is left out: it counts characters of the text
/// as the compile spelled it, not as the author wrote it.
fn engine_reason(reason: &str) -> String {
    let reason = match reason.rfind(" (at ") {
        Some(at) if reason.ends_with(')') => &reason[..at],
        _ => reason,
    };
    if reason.contains("too deeply nested") {
        format!("{reason}: deeper than math is read; split it into smaller maths")
    } else {
        reason.to_string()
    }
}

/// Lowering an engine expression into the arena, counting how deep the
/// tree it builds is (a sum of many terms is a chain, which every walk of
/// the arena recurses through).
struct Lower<'a> {
    arena: &'a mut Arena<RefId>,
    /// The reference or number each leaf `cellN<k>` of the text stands for.
    leaves: &'a [Leaf],
    /// The first node this lowering made, and the depth of each one since.
    base: usize,
    depths: &'a mut Vec<u32>,
    /// The constants made that are quotients of whole numbers, exact, as the
    /// current core evaluates arithmetic: `3*10^25` is 3e25 and `1/49*49` 1,
    /// where the operations on floats give neither.
    exact: Vec<(ExprId, Number)>,
}

impl Lower<'_> {
    /// Pushes `e`, refusing it when its tree is deeper than
    /// [`MAX_MATH_DEPTH`].
    fn push(&mut self, e: Expr<RefId>) -> Result<ExprId, String> {
        let depth = |l: &Self, id: &ExprId| l.depths[id.index() - l.base];
        let below = match &e {
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => depth(self, a).max(depth(self, b)),
            Expr::Neg(a) => depth(self, a),
            Expr::Call(_, args)
            | Expr::Operator(args)
            | Expr::Shape(args)
            | Expr::Written(args) => args.iter().map(|a| depth(self, a)).max().unwrap_or(0),
            Expr::Num(_) | Expr::Sym(_) | Expr::Cell(_) => 0,
        };
        if below as usize >= MAX_MATH_DEPTH {
            return Err(too_deep(MAX_MATH_DEPTH));
        }
        // A constant folded as it is pushed keeps the depth of the text it
        // was written as, which the engine reads too.
        let exact = self.exact(&e);
        let id = self.arena.push(e);
        if let Some(q) = exact {
            self.arena.nodes[id.index()] = Expr::Num(q.to_f64());
            self.exact.push((id, q));
        }
        debug_assert_eq!(id.index(), self.base + self.depths.len());
        self.depths.push(below + 1);
        Ok(id)
    }

    /// What the operation `e` gives, where each number in it is a whole one or
    /// one made exactly; none where it has no value.
    fn exact(&self, e: &Expr<RefId>) -> Option<Number> {
        let of = |id: &ExprId| match *self.arena.get(*id) {
            // `-0` is the float's alone: `1/(-0)` is -∞.
            Expr::Num(v) if v.fract() == 0.0 && v.abs() < 9e15 && v.to_bits() != 1 << 63 => {
                Some(Number::Int(v as i64))
            }
            _ => (self.exact.iter().rev())
                .find(|(at, _)| at == id)
                .map(|(_, q)| q.clone()),
        };
        let q = match e {
            Expr::Add(a, b) => of(a)?.add(&of(b)?),
            Expr::Sub(a, b) => of(a)?.sub(&of(b)?),
            Expr::Mul(a, b) => of(a)?.mul(&of(b)?),
            Expr::Div(a, b) => of(a)?.checked_div(&of(b)?)?,
            Expr::Neg(a) => of(a)?.neg(),
            Expr::Pow(a, b) => match (of(a)?, of(b)?) {
                (a, Number::Int(k)) if k.abs() <= 400 && !(k == 0 && a.is_zero()) => {
                    a.checked_pow_int(k)?
                }
                _ => return None,
            },
            _ => return None,
        };
        q.to_f64().is_finite().then_some(q)
    }

    /// What the leaf `cellN<k>` stands for, as a node: a reference or a
    /// number. The text is spelled from tokens, whose author words never
    /// spell a leaf (`expr::tokenize` refuses them), so every leaf is one of
    /// [`Self::leaves`].
    fn leaf(&self, k: u32) -> Result<Expr<RefId>, String> {
        match self.leaves.get(k as usize) {
            Some(Leaf::Ref(r)) => Ok(Expr::Cell(*r)),
            Some(Leaf::Num(v)) => Ok(Expr::Num(*v)),
            None => Err(format!("no leaf {k} in the text")),
        }
    }

    /// A symbol's name with each number leaf in it spelled as its number:
    /// the engine reads a trailing sign as part of a symbol (a charge, as in
    /// `Fe^(2+)`), so `2+` is the symbol `cellN0+` as parsed, and `2+` here.
    fn numbers_spelled(&self, name: String) -> String {
        if !name.contains("cellN") {
            return name;
        }
        let mut out = String::with_capacity(name.len());
        let mut rest = name.as_str();
        while let Some(at) = rest.find("cellN") {
            out.push_str(&rest[..at]);
            let digits = rest[at + 5..]
                .bytes()
                .take_while(u8::is_ascii_digit)
                .count();
            let word = &rest[at..at + 5 + digits];
            match leaf_of(word).and_then(|(k, _)| self.leaves.get(k as usize)) {
                Some(Leaf::Num(v)) => out.push_str(&crate::sym::engine::number_text(*v)),
                _ => out.push_str(word),
            }
            rest = &rest[at + 5 + digits..];
        }
        out.push_str(rest);
        out
    }

    fn expr(&mut self, e: &me::Expr) -> Result<ExprId, String> {
        use me::Expr as E;
        match e {
            E::Num(n) => self.push(Expr::Num(n.to_f64())),
            E::Sym(s) => {
                let name = s.name();
                // A reference and a trailing sign lacks an operand in an
                // exponent too (`x^($n+)`), where a number's is a charge
                // (`Fe^(2+)`).
                if let Some((leaf, _)) = signed_leaf(&name)
                    && let Some((k, _)) = leaf_of(leaf)
                    && matches!(self.leaves.get(k as usize), Some(Leaf::Ref(_)))
                {
                    return Err(MISSING.into());
                }
                self.push(match leaf_of(&name) {
                    Some((k, _)) => self.leaf(k)?,
                    // π, which the parser reads as a symbol.
                    None if name == "pi" => Expr::Num(std::f64::consts::PI),
                    None => Expr::Sym(self.numbers_spelled(name)),
                })
            }
            E::Const(MathConst::Pi) => self.push(Expr::Num(std::f64::consts::PI)),
            // Euler's number where math is numeric, a symbol where it is
            // not (`named_constant`, ADR 0083).
            E::Const(MathConst::E) => self.push(Expr::Sym("e".into())),
            E::Const(MathConst::Inf) => self.push(Expr::Num(f64::INFINITY)),
            E::Const(MathConst::NegInf) => self.push(Expr::Num(f64::NEG_INFINITY)),
            E::Blank => Err(MISSING.into()),
            // `a - b` is the engine's `a + (-b)`, and `a - 3` its
            // `a + (-3)`: a `Sub`, as written.
            E::Add(terms) => self.chain(terms, |acc, t, l| match t {
                E::Neg(b) => Ok(Expr::Sub(acc, l.expr(b)?)),
                E::Num(n) if n.to_f64() < 0.0 => {
                    let b = l.push(Expr::Num(-n.to_f64()))?;
                    Ok(Expr::Sub(acc, b))
                }
                t => Ok(Expr::Add(acc, l.expr(t)?)),
            }),
            E::Mul(factors) => self.chain(factors, |acc, f, l| Ok(Expr::Mul(acc, l.expr(f)?))),
            E::Div(a, b) => {
                let (a, b) = (self.expr(a)?, self.expr(b)?);
                self.push(Expr::Div(a, b))
            }
            E::Pow(a, b) => {
                let (a, b) = (self.expr(a)?, self.expr(b)?);
                self.push(Expr::Pow(a, b))
            }
            E::Neg(a) => {
                let a = self.expr(a)?;
                self.push(Expr::Neg(a))
            }
            E::Apply(head, args) => match &**head {
                // `log(x, b)` and `round(x, n)` are the engine's, kept as
                // written, a `<number>` of them NaN, as the current core
                // keeps them (CORE-REQUESTS row 195).
                E::Sym(f)
                    if matches!(Func::named(&f.name()), Some(Func::Ln | Func::Round))
                        && args.len() == 2 =>
                {
                    self.written(e)
                }
                E::Sym(f) if let Some(func) = Func::named(&f.name()) => {
                    self.call(func, &f.name(), args)
                }
                // A logarithm of a base, `log_2(x)`, as the engine evaluates it.
                E::Index(f, base) if matches!(&**f, E::Sym(f) if f.name() == "log") => {
                    let [x] = &args[..] else {
                        return self.written(e);
                    };
                    let x = self.call(Func::Ln, "log", std::slice::from_ref(x))?;
                    let base = self.call(Func::Ln, "log", std::slice::from_ref(&**base))?;
                    self.push(Expr::Div(x, base))
                }
                _ => self.written(e),
            },
            // A subscripted symbol (`x_1`, a function's default variable,
            // ADR 0081) is one symbol, as the engine reads it.
            E::Index(base, sub) => match (&**base, &**sub) {
                (E::Sym(x), E::Num(n)) => {
                    self.push(Expr::Sym(format!("{}_{}", x.name(), n.to_f64())))
                }
                (E::Sym(x), E::Sym(i)) if leaf_of(&i.name()).is_none() => {
                    self.push(Expr::Sym(format!("{}_{}", x.name(), i.name())))
                }
                _ => self.written(e),
            },
            // A value with entries (ADR 0041, decision 8).
            E::Seq(_, xs) => self.shape(xs.iter()),
            E::Interval { endpoints, .. } => self.shape([&endpoints.0, &endpoints.1].into_iter()),
            E::Matrix(m) => self.shape(m.entries().iter()),
            E::OtherOp(name, args) if name.name() == "binom" => self.call(Func::NCr, "nCr", args),
            // A unit is its value where math is numeric, as the current
            // core's (math.notation): `50%` is 0.5, `180 deg` is π and `$5`
            // is 5 (the dollar only marks its value). A unit with no value
            // (`circ`) is the engine's.
            E::OtherOp(name, _) if name.name() == "unit" => {
                let plain = me::desugar_units(e);
                if plain == *e {
                    return self.written(e);
                }
                let dollar = std::collections::HashMap::from([(
                    "$".to_string(),
                    crate::sym::engine::number(1.0),
                )]);
                self.expr(&me::substitute(&plain, &dollar))
            }
            _ => self.written(e),
        }
    }

    /// The terms of an n-ary sum or product as a left-to-right chain of
    /// binary operators, each joined to what comes before by `join`.
    fn chain(
        &mut self,
        terms: &[me::Expr],
        join: impl Fn(ExprId, &me::Expr, &mut Self) -> Result<Expr<RefId>, String>,
    ) -> Result<ExprId, String> {
        let (first, rest) = terms.split_first().ok_or("an empty sum or product")?;
        let mut acc = self.expr(first)?;
        for t in rest {
            let e = join(acc, t, self)?;
            acc = self.push(e)?;
        }
        Ok(acc)
    }

    /// A call to a function the lowering knows, `name` as written.
    fn call(&mut self, f: Func, name: &str, args: &[me::Expr]) -> Result<ExprId, String> {
        if !f.takes(args.len()) {
            return Err(format!("{name} does not take {} arguments", args.len()));
        }
        let args = args
            .iter()
            .map(|a| self.expr(a))
            .collect::<Result<Vec<_>, _>>()?;
        if f == Func::Clamp {
            let bound = |e: ExprId| match self.arena.get(e) {
                Expr::Num(v) if !v.is_nan() => Some(*v),
                _ => None,
            };
            match (bound(args[1]), bound(args[2])) {
                (Some(lo), Some(hi)) if lo <= hi => {}
                (Some(_), Some(_)) => return Err("clamp's lower bound is above its upper".into()),
                _ => return Err("clamp's bounds must be numbers".into()),
            }
        }
        self.push(Expr::Call(f, args))
    }

    fn shape<'e>(&mut self, xs: impl Iterator<Item = &'e me::Expr>) -> Result<ExprId, String> {
        let xs = xs.map(|x| self.expr(x)).collect::<Result<Vec<_>, _>>()?;
        self.push(Expr::Shape(xs))
    }

    /// What the arena has no node for, which only the engine reads
    /// (ADR 0083): over its references and its free symbols, which make it
    /// symbolic.
    fn written(&mut self, e: &me::Expr) -> Result<ExprId, String> {
        if has_blank(e) {
            return Err(MISSING.into());
        }
        let mut args = Vec::new();
        for name in me::variables(e) {
            let arg = match leaf_of(&name) {
                Some((k, _)) => match self.leaf(k)? {
                    // A number is neither a reference nor a symbol.
                    Expr::Num(_) => continue,
                    leaf => leaf,
                },
                None => Expr::Sym(name),
            };
            args.push(self.push(arg)?);
        }
        self.push(Expr::Written(args))
    }
}

#[cfg(test)]
#[path = "lower.spec.rs"]
mod spec;
