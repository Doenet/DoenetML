//! What a condition written with no reference in it says (`2 > 1`, `not
//! true`), as the DoenetML alone shows. A boolean attribute that writes one
//! is settled as the document loads, so every reader of it reads `true` or
//! `false` ([`crate::dast::Dast::settle_attributes`]).

use super::is_condition_token;
use crate::compile::Arena;
use crate::compile::ir::expr::{Token, tokenize};
use crate::compile::ir::lower;
use crate::compile::stages::plan::display::constant_expr;
use crate::program::EQ_TOL;

/// What a constant condition says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Verdict {
    /// Whether it holds.
    pub(crate) holds: bool,
    /// Whether it holds a type mix, a number where true or false is
    /// wanted, or the other way (VALUES-1.4): a blank in its place, which
    /// does not hold.
    pub(crate) mixed: bool,
}

/// What `text` says as a condition; None when it isn't one of numbers and
/// the words `true` and `false` alone.
pub(crate) fn constant_condition(text: &str) -> Option<Verdict> {
    let mut toks = Vec::new();
    tokenize(text, &mut toks).ok()?;
    let mut reader = Reader {
        toks: &toks,
        pos: 0,
        mixed: false,
    };
    let v = reader.or()?;
    let holds = reader.truth(v);
    (reader.pos == toks.len()).then_some(Verdict {
        holds,
        mixed: reader.mixed,
    })
}

/// A constant in a condition.
#[derive(Debug, Clone, Copy)]
enum Constant {
    Truth(bool),
    Number(f64),
}

struct Reader<'a> {
    toks: &'a [Token],
    pos: usize,
    mixed: bool,
}

impl Reader<'_> {
    /// `v` where logic is wanted: a number there is a type mix.
    fn truth(&mut self, v: Constant) -> bool {
        match v {
            Constant::Truth(b) => b,
            Constant::Number(_) => {
                self.mixed = true;
                false
            }
        }
    }

    /// Whether the next token is the word `word`, or the doubled operator
    /// `op`; reads it.
    fn takes(&mut self, word: &str, op: char) -> bool {
        let n = match &self.toks[self.pos..] {
            [Token::Ident(w), ..] if w.eq_ignore_ascii_case(word) => 1,
            [Token::Op(a), Token::Op(b), ..] if *a == op && *b == op => 2,
            _ => return false,
        };
        self.pos += n;
        true
    }

    fn or(&mut self) -> Option<Constant> {
        let mut v = self.and()?;
        while self.takes("or", '|') {
            let next = self.and()?;
            v = Constant::Truth(self.truth(v) | self.truth(next));
        }
        Some(v)
    }

    fn and(&mut self) -> Option<Constant> {
        let mut v = self.not()?;
        while self.takes("and", '&') {
            let next = self.not()?;
            v = Constant::Truth(self.truth(v) & self.truth(next));
        }
        Some(v)
    }

    fn not(&mut self) -> Option<Constant> {
        if matches!(self.toks.get(self.pos), Some(Token::Ident(w)) if w.eq_ignore_ascii_case("not"))
        {
            self.pos += 1;
            let v = self.not()?;
            return Some(Constant::Truth(!self.truth(v)));
        }
        self.comparison()
    }

    /// Operands and the comparisons between neighbours, which all hold.
    fn comparison(&mut self) -> Option<Constant> {
        let first = self.operand()?;
        let mut before = first;
        let mut held = None;
        while let Some((rel, n)) = super::relation_at(&self.toks[self.pos..]) {
            self.pos += n;
            let next = self.operand()?;
            let one = self.relate(before, rel, next)?;
            held = Some(held.unwrap_or(true) && one);
            before = next;
        }
        Some(held.map_or(first, Constant::Truth))
    }

    fn relate(&mut self, a: Constant, rel: &str, b: Constant) -> Option<bool> {
        Some(match (a, b) {
            (Constant::Number(a), Constant::Number(b)) => match rel {
                "=" => same(a, b),
                "!=" => !same(a, b),
                "<" => a < b,
                "<=" => a <= b,
                ">" => a > b,
                _ => a >= b,
            },
            (Constant::Truth(a), Constant::Truth(b)) => match rel {
                "=" => a == b,
                "!=" => a != b,
                _ => return None,
            },
            // A blank, which equals nothing (VALUES-1.3).
            _ => {
                self.mixed = true;
                rel == "!="
            }
        })
    }

    /// A word, a condition in parentheses, or math of numbers.
    fn operand(&mut self) -> Option<Constant> {
        let start = self.pos;
        let mut depth = 0;
        while let Some(t) = self.toks.get(self.pos) {
            match t {
                t if t.opens() => depth += 1,
                t if t.closes() && depth == 0 => break,
                t if t.closes() => depth -= 1,
                t if depth == 0 && is_condition_token(t) => break,
                _ => {}
            }
            self.pos += 1;
        }
        match &self.toks[start..self.pos] {
            [Token::Ident(w)] if w.eq_ignore_ascii_case("true") => Some(Constant::Truth(true)),
            [Token::Ident(w)] if w.eq_ignore_ascii_case("false") => Some(Constant::Truth(false)),
            [Token::LParen, inner @ .., Token::RParen] if encloses(inner) => {
                let mut reader = Reader {
                    toks: inner,
                    pos: 0,
                    mixed: false,
                };
                let v = reader.or()?;
                self.mixed |= reader.mixed;
                (reader.pos == inner.len()).then_some(v)
            }
            math => {
                let mut arena = Arena::default();
                let id = lower::parse(math, &mut arena).ok()?;
                let v = constant_expr(&arena, id)?;
                (!v.is_nan()).then_some(Constant::Number(v))
            }
        }
    }
}

/// Whether two numbers are one, as a condition compares them.
fn same(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() <= EQ_TOL * a.abs().max(b.abs()) && a.is_finite() && b.is_finite()
}

/// Whether the parentheses around `inner` close each other: none in it
/// closes the first.
fn encloses(inner: &[Token]) -> bool {
    let mut depth = 0;
    inner.iter().all(|t| {
        depth += i32::from(t.opens()) - i32::from(t.closes());
        depth >= 0
    })
}

#[cfg(test)]
mod tests {
    use super::constant_condition;

    #[test]
    fn a_condition_of_constants_says_true_or_false() {
        let said = |text: &str| constant_condition(text).map(|v| (v.holds, v.mixed));
        for (text, verdict) in [
            ("2 > 1", Some((true, false))),
            ("not true", Some((false, false))),
            ("1 < 2 < 2", Some((false, false))),
            ("0.1 + 0.2 = 0.3", Some((true, false))),
            ("(1 = 2 or 3 >= 3) and not false", Some((true, false))),
            ("1 && true", Some((false, true))),
            ("not 1", Some((true, true))),
            ("1", Some((false, true))),
            ("1 = true", Some((false, true))),
            ("1 != true", Some((true, true))),
            ("(1) = (1)", Some((true, false))),
            ("x > 1", None),
            ("abc", None),
            ("2 >", None),
            ("(1, 2) = (1, 2)", None),
            ("", None),
        ] {
            assert_eq!(said(text), verdict, "{text}");
        }
    }
}
