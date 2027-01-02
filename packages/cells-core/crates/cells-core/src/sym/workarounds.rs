//! Workarounds for what the math engine (math-expressions) reads or
//! evaluates differently from what DoenetML wants. Each is listed, with the
//! fix that would let it go, in `docs/math-expressions-requests.md`; delete
//! the workaround when the engine is pinned past that fix (the parity test,
//! `compile/ir/expr.spec.rs`, says when).

use std::borrow::Cow;

use math_expressions as me;
use me::{Expr, MathConst};

use crate::compile::ir::expr::{Func, named_constant};
use crate::limits::MAX_MATH_NESTING;

// --- Reading: `^` (requests 2 and 3). ---

/// `text` with each exponent the engine misreads put in parentheses: a
/// signed exponent (`2^-1`, which the engine reads as `2^(-)·1`) and a
/// chain of powers (`2^3^2`, which it reads left to right as `(2^3)^2`).
/// `2^-1` becomes `2^(-1)`, `2^3^2` becomes `2^(3^(2))` and `e^-x^2`
/// becomes `e^(-x^(2))`.
///
/// An exponent is regrouped only when each of its operands is one the
/// rewrite can delimit for sure (a number, one letter, a cell leaf
/// `cellN<i>`, `pi`, `infinity`, or a bracketed group); anything else, a
/// function call in an exponent among them, is left to the engine.
///
/// The rewrite recurses once per exponent of a chain and per bracket in
/// an exponent; past [`MAX_MATH_NESTING`] it leaves the rest as it is. It
/// reads the text once, however long: where each bracket closes and how
/// long each chain is are found once.
pub(crate) fn regroup_powers(text: &str) -> Cow<'_, str> {
    // Most math has no power.
    if !text.contains('^') {
        return Cow::Borrowed(text);
    }
    let s: Vec<char> = text.chars().collect();
    let mut powers = Powers {
        closes: closes(&s),
        links: crate::fx::HashMap::default(),
        out: String::with_capacity(text.len() + 8),
        s: &s,
    };
    powers.rewrite(0, s.len(), 0);
    Cow::Owned(powers.out)
}

/// Where each opening bracket of `s` closes, brackets of every kind
/// counted alike; `None` for one that doesn't and for any other character.
fn closes(s: &[char]) -> Vec<Option<usize>> {
    let mut at = vec![None; s.len()];
    let mut open = Vec::new();
    for (i, c) in s.iter().enumerate() {
        match c {
            '(' | '[' | '{' => open.push(i),
            ')' | ']' | '}' => {
                if let Some(o) = open.pop() {
                    at[o] = Some(i);
                }
            }
            _ => {}
        }
    }
    at
}

/// The rewriting of [`regroup_powers`], over its text's characters.
struct Powers<'a> {
    s: &'a [char],
    closes: Vec<Option<usize>>,
    /// By where an exponent starts, how many links its chain has from
    /// there (a sign is one, and so is each operand); `None` where an
    /// operand is one the rewrite can't delimit.
    links: crate::fx::HashMap<usize, Option<usize>>,
    out: String,
}

impl Powers<'_> {
    /// Writes the characters from `i` to `to`, their powers regrouped.
    fn rewrite(&mut self, mut i: usize, to: usize, depth: usize) {
        while i < to {
            if self.s[i] == '^' {
                let start = skip_spaces(self.s, i + 1);
                // Every link, one deeper than the one before, is within
                // the limit.
                if let Some(n) = self.links_from(start)
                    && depth + n <= MAX_MATH_NESTING
                {
                    self.out.push('^');
                    if n > 1 {
                        self.out.push('(');
                        i = self.exponent(start, depth + 1);
                        self.out.push(')');
                    } else {
                        // As written, but a bracket's inside rewritten.
                        self.out.extend(&self.s[i + 1..start]);
                        i = self.exponent(start, depth + 1);
                    }
                    continue;
                }
            }
            self.out.push(self.s[i]);
            i += 1;
        }
    }

    /// How many links the chain of the exponent starting at `start` has.
    fn links_from(&mut self, start: usize) -> Option<usize> {
        if let Some(&n) = self.links.get(&start) {
            return n;
        }
        let mut starts = Vec::new();
        let mut i = start;
        // The links from the last one found on, once the chain ends.
        let after = loop {
            if let Some(&n) = self.links.get(&i) {
                break n;
            }
            starts.push(i);
            i = if matches!(self.s.get(i), Some('-' | '+')) {
                skip_spaces(self.s, i + 1)
            } else {
                let Some(end) = self.atom_end(i) else {
                    break None;
                };
                let k = skip_spaces(self.s, end);
                if self.s.get(k) != Some(&'^') {
                    break Some(0);
                }
                skip_spaces(self.s, k + 1)
            };
        };
        for (k, &at) in starts.iter().rev().enumerate() {
            self.links.insert(at, after.map(|n| n + k + 1));
        }
        self.links[&start]
    }

    /// Writes the exponent starting at `i`, whose chain can be delimited,
    /// and gives where it ends.
    fn exponent(&mut self, mut i: usize, mut depth: usize) -> usize {
        let mut open = 0;
        let end = loop {
            if let Some(&sign @ ('-' | '+')) = self.s.get(i) {
                self.out.push('(');
                self.out.push(sign);
                i = skip_spaces(self.s, i + 1);
            } else {
                let end = self.atom_end(i).expect("a chain that can be delimited");
                self.atom(i, end, depth);
                let k = skip_spaces(self.s, end);
                if self.s.get(k) != Some(&'^') {
                    break end;
                }
                self.out.push_str("^(");
                i = skip_spaces(self.s, k + 1);
            }
            open += 1;
            depth += 1;
        };
        self.out.extend(std::iter::repeat_n(')', open));
        end
    }

    /// Writes the operand from `i` to `end`, rewritten inside a bracket.
    fn atom(&mut self, i: usize, end: usize, depth: usize) {
        if self.closes[i].is_some() {
            self.out.push(self.s[i]);
            self.rewrite(i + 1, end - 1, depth);
            self.out.push(self.s[end - 1]);
        } else {
            self.out.extend(&self.s[i..end]);
        }
    }

    /// Where the operand starting at `i` ends, when the rewrite can
    /// delimit it.
    fn atom_end(&self, i: usize) -> Option<usize> {
        let s = self.s;
        let c = *s.get(i)?;
        if matches!(c, '(' | '[' | '{') {
            return self.closes[i].map(|j| j + 1);
        }
        let run = |of: fn(&char) -> bool| i + s[i..].iter().take_while(|c| of(c)).count();
        if c.is_ascii_digit() || c == '.' {
            return Some(run(|c| c.is_ascii_digit() || *c == '.'));
        }
        if c.is_alphabetic() {
            let end = run(|c| c.is_alphanumeric());
            let whole = end - i == 1 || {
                let word: String = s[i..end].iter().collect();
                matches!(word.as_str(), "pi" | "infinity" | "Infinity") || is_cell_leaf(&word)
            };
            // A word followed by `(` is a call; leave it to the engine.
            return (whole && s.get(end) != Some(&'(')).then_some(end);
        }
        None
    }
}

/// The leaf of a symbol that is a cell leaf and a sign (`cellN0+`), and the
/// sign: the engine reads a word and a trailing sign, which are all of a
/// text, as one symbol (`A+`).
pub(crate) fn signed_leaf(name: &str) -> Option<(&str, char)> {
    let sign = name
        .chars()
        .next_back()
        .filter(|c| matches!(c, '+' | '-'))?;
    let leaf = &name[..name.len() - 1];
    is_cell_leaf(leaf).then_some((leaf, sign))
}

/// `e`, read from `text`, but one term and a trailing sign (`1+`, `x-`,
/// `$n+`), which are all of a text or of a bracket and which the engine
/// reads as one symbol of that name, a sum with a blank, as `x+y+` is
/// (`math.display-blanks`, #3490). The exponent or the subscript of a power
/// keeps its symbol, an ion's charge (`Fe^(2+)`), and signs alone are the
/// symbol they are. A text with no sign at the end of a part writes none,
/// and `e` is not walked.
pub(crate) fn signs_apart(e: Expr, text: &str) -> Expr {
    let mut after_sign = false;
    let mut ends = false;
    for c in text.chars().filter(|c| !c.is_whitespace()) {
        ends |= after_sign && !c.is_alphanumeric();
        after_sign = is_sign(c);
    }
    if !(ends || after_sign) {
        return e;
    }
    sign_apart(&e)
}

/// The plus and minus signs the engine reads, dashes among them.
fn is_sign(c: char) -> bool {
    matches!(
        c,
        '+' | '-' | '\u{2010}'..='\u{2015}' | '\u{2212}' | '\u{ff0b}' | '\u{ff0d}'
    )
}

fn sign_apart(e: &Expr) -> Expr {
    let kept = |x: &Expr| match x {
        Expr::Sym(_) => x.clone(),
        _ => sign_apart(x),
    };
    match e {
        Expr::Sym(s) => signed_term(&s.name()).unwrap_or_else(|| e.clone()),
        Expr::Pow(a, b) => Expr::Pow(Box::new(sign_apart(a)), Box::new(kept(b))),
        Expr::Index(a, b) => Expr::Index(Box::new(sign_apart(a)), Box::new(kept(b))),
        _ => super::parse_opts::with_parts(e, &sign_apart),
    }
}

/// The sum a symbol of a term and signs after it (`1+`, `x--`) stands for:
/// after the first sign, any others as the engine reads them after a longer
/// term (`x^2++` is `x^2` plus the symbol `+`).
fn signed_term(name: &str) -> Option<Expr> {
    let term = name.trim_end_matches(['+', '-']);
    let mut signs = name[term.len()..].chars();
    let first = signs.next()?;
    if term.is_empty() {
        return None;
    }
    let rest = match signs.as_str() {
        "" => Expr::Blank,
        "-" if first == '+' => Expr::Neg(Box::new(Expr::Blank)),
        more => Expr::sym(more),
    };
    let term = me::TextToAst::new(me::TextToAstOptions {
        split_symbols: false,
        ..super::engine::text_options()
    })
    .convert(term)
    .unwrap_or_else(|_| Expr::sym(term));
    Some(Expr::Add(vec![
        term,
        match first {
            '-' => Expr::Neg(Box::new(rest)),
            _ => rest,
        },
    ]))
}

/// `cellN<i>` or `cellM<i>`: a cell leaf as the core spells it.
fn is_cell_leaf(word: &str) -> bool {
    word.strip_prefix("cellN")
        .or_else(|| word.strip_prefix("cellM"))
        .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

fn skip_spaces(s: &[char], mut i: usize) -> usize {
    while s.get(i).is_some_and(|c| c.is_whitespace()) {
        i += 1;
    }
    i
}

// --- Reading: a long chain overflows the stack (request 4). ---

/// The most terms `text` chains at one bracket level, between commas:
/// counted lexically, a number, a letter (the engine reads `xy` as `x·y`),
/// a cell leaf (`cellN<i>`) or a bracketed group each one term, whatever
/// joins them. The engine builds a sum, a product or a juxtaposition as a
/// chain of binary nodes and recurses through it, past about 2,000 terms
/// overflowing a 1 MB stack; the compile refuses text over
/// [`MAX_MATH_DEPTH`](crate::limits::MAX_MATH_DEPTH) terms before the
/// engine reads it (ADR 0115). The count is an upper bound: `sin(x)` is
/// four terms.
pub(crate) fn longest_chain(text: &str) -> usize {
    let s: Vec<char> = text.chars().collect();
    // The terms of the segment open at each bracket level.
    let mut open = vec![0usize];
    let mut longest = 0;
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        let nested = open.len() > 1;
        let level = open.last_mut().expect("the outermost level");
        if c.is_ascii_digit() || c == '.' {
            *level += 1;
            while s.get(i).is_some_and(|c| c.is_ascii_digit() || *c == '.') {
                i += 1;
            }
            continue;
        }
        if s[i..].starts_with(&['c', 'e', 'l', 'l']) && matches!(s.get(i + 4), Some('N' | 'M')) {
            *level += 1;
            i += 5;
            while s.get(i).is_some_and(char::is_ascii_digit) {
                i += 1;
            }
            continue;
        }
        match c {
            '(' | '[' | '{' | '\u{27e8}' => open.push(0),
            ')' | ']' | '}' | '\u{27e9}' if nested => {
                longest = longest.max(open.pop().expect("an open level"));
                *open.last_mut().expect("the outermost level") += 1;
            }
            ',' => {
                longest = longest.max(*level);
                *level = 0;
            }
            c if c.is_alphabetic() => *level += 1,
            _ => {}
        }
        i += 1;
    }
    open.into_iter().fold(longest, usize::max)
}

// --- Evaluating: no value at an infinity or a pole (request 1). ---

/// `e` evaluated as `f64` arithmetic, with `var` bound: the value where
/// the engine has none, at an infinity or a pole (`exp(-infinity)` is 0,
/// `min(-infinity, 5)` is -infinity). The functions
/// are the numeric lowering's ([`Func`]), so the value is the one a
/// `<number>` gets for the same text. NaN for anything else: a free symbol,
/// a function the lowering does not know, a value with entries.
pub(crate) fn evaluate_f64(e: &Expr, var: Option<(&str, f64)>) -> f64 {
    let go = |e: &Expr| evaluate_f64(e, var);
    match e {
        Expr::Num(n) => n.to_f64(),
        Expr::Const(c) => match c {
            MathConst::Pi => std::f64::consts::PI,
            MathConst::E => std::f64::consts::E,
            MathConst::Inf => f64::INFINITY,
            MathConst::NegInf => f64::NEG_INFINITY,
            _ => f64::NAN,
        },
        Expr::Sym(s) => {
            let name = s.name();
            match var {
                Some((v, x)) if v == name => x,
                _ => named_constant(&name).unwrap_or(f64::NAN),
            }
        }
        Expr::Add(xs) => xs.iter().map(go).sum(),
        Expr::Mul(xs) => xs.iter().map(go).product(),
        Expr::Div(a, b) => go(a) / go(b),
        Expr::Neg(a) => -go(a),
        Expr::Pow(a, b) => crate::program::math_pow(go(a), go(b)),
        Expr::Apply(head, args) => match &**head {
            Expr::Sym(f) => match Func::named(&f.name()) {
                Some(f) if f.takes(args.len()) => f.eval(&args.iter().map(go).collect::<Vec<_>>()),
                _ => f64::NAN,
            },
            _ => f64::NAN,
        },
        // The engine evaluates `nCr`, but not the `binom` it stands for.
        Expr::OtherOp(name, args) if name.name() == "binom" && args.len() == 2 => {
            Func::NCr.eval(&[go(&args[0]), go(&args[1])])
        }
        _ => f64::NAN,
    }
}

#[cfg(test)]
#[path = "workarounds.spec.rs"]
mod spec;
