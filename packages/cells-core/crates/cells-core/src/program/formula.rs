//! A spreadsheet's formulas (`spreadsheet.evaluated-cells`, #2970): a cell
//! whose text starts with `=` is computed from the cells it names, as the
//! current core's formula engine (HyperFormula, with the settings
//! Handsontable gives it) computes it, for the formulas a page writes:
//! numbers, text in quotes, `TRUE` and `FALSE`, addresses (`A1`, `$B$2`)
//! and ranges (`A1:B3`), arithmetic (`+ - * / ^`, a `%` after a value),
//! `&` to join texts, comparisons, parentheses, and the usual functions
//! (`SUM`, `AVERAGE`, `IF`, …). A formula that can't be computed gives
//! its error code: `#DIV/0!`, `#VALUE!`, `#NAME?` for a function that
//! doesn't exist, `#NUM!`, `#CYCLE!` for a formula that reads itself, and
//! `#ERROR!` for one that can't be read.
//!
//! The grid reaches an instruction as one text: its rows joined by the
//! record separator, each its places' texts joined by the unit separator
//! ([`Sep::Record`](super::texts::Sep::Record), [`Sep::Unit`](super::texts::Sep::Unit)),
//! so a row and the grid are each a join of at most so many inputs.

use std::collections::HashMap;

use crate::fmath;

/// What the place at `row` and `col` (from 0) of `grid` (its rows of
/// places' texts, joined) shows once computed: a formula's result written
/// as text, or its error code; any other text as it is.
pub(crate) fn evaluated(grid: &str, row: usize, col: usize) -> String {
    let rows: Vec<Vec<&str>> = grid
        .split('\u{1e}')
        .map(|r| {
            r.split('\u{1f}')
                // A place with no text: the blank.
                .map(|t| {
                    if t == crate::document::table::BLANK {
                        ""
                    } else {
                        t
                    }
                })
                .collect()
        })
        .collect();
    let mut sheet = Sheet {
        rows: &rows,
        memo: HashMap::new(),
        busy: Vec::new(),
    };
    let text = sheet.text(row, col);
    if !text.trim_start().starts_with('=') {
        return text.to_string();
    }
    match sheet.cell(row, col) {
        Value::Empty => "0".to_string(),
        v => v.as_text(),
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Num(f64),
    Str(String),
    Bool(bool),
    Empty,
    Err(&'static str),
}

const DIV0: &str = "#DIV/0!";
const VALUE: &str = "#VALUE!";
const NAME: &str = "#NAME?";
const NUM: &str = "#NUM!";
const CYCLE: &str = "#CYCLE!";
const ERROR: &str = "#ERROR!";
const NA: &str = "#N/A";

impl Value {
    /// As a cell shows it.
    fn as_text(&self) -> String {
        match self {
            Value::Num(n) => number_text(*n),
            Value::Str(s) => s.clone(),
            Value::Bool(b) => if *b { "TRUE" } else { "FALSE" }.to_string(),
            Value::Empty => String::new(),
            Value::Err(e) => (*e).to_string(),
        }
    }

    /// As arithmetic reads it: a text that is a number is that number.
    fn as_num(&self) -> Result<f64, &'static str> {
        match self {
            Value::Num(n) => Ok(*n),
            Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
            Value::Empty => Ok(0.0),
            Value::Str(s) => number_of(s).ok_or(VALUE),
            Value::Err(e) => Err(e),
        }
    }

    /// As a join or a text function reads it.
    fn as_str(&self) -> Result<String, &'static str> {
        match self {
            Value::Err(e) => Err(e),
            v => Ok(v.as_text()),
        }
    }

    fn as_bool(&self) -> Result<bool, &'static str> {
        match self {
            Value::Bool(b) => Ok(*b),
            Value::Num(n) => Ok(*n != 0.0),
            Value::Empty => Ok(false),
            Value::Str(s) if s.eq_ignore_ascii_case("true") => Ok(true),
            Value::Str(s) if s.eq_ignore_ascii_case("false") => Ok(false),
            Value::Str(_) => Err(VALUE),
            Value::Err(e) => Err(e),
        }
    }
}

/// A number as a cell shows it: as JavaScript writes it, to 15
/// significant digits, as the formula engine keeps it.
fn number_text(n: f64) -> String {
    if !n.is_finite() {
        return NUM.to_string();
    }
    if n == 0.0 {
        return "0".to_string();
    }
    let rounded: f64 = format!("{n:.14e}").parse().unwrap_or(n);
    crate::program::texts::js_number_text(rounded)
}

/// A text that is a number, as the engine reads a cell's literal.
fn number_of(s: &str) -> Option<f64> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let (t, scale) = match t.strip_suffix('%') {
        Some(t) => (t.trim_end(), 0.01),
        None => (t, 1.0),
    };
    if !t
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E'))
    {
        return None;
    }
    t.parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .map(|n| n * scale)
}

/// What a cell argument gives a function: one value, or a range's.
enum Arg {
    One(Value),
    Range(Vec<Value>),
}

struct Sheet<'a> {
    rows: &'a [Vec<&'a str>],
    memo: HashMap<(usize, usize), Value>,
    busy: Vec<(usize, usize)>,
}

impl Sheet<'_> {
    fn text(&self, row: usize, col: usize) -> &str {
        self.rows
            .get(row)
            .and_then(|r| r.get(col))
            .copied()
            .unwrap_or("")
    }

    /// The value of the cell at `row` and `col`: a formula's result, else
    /// its literal.
    fn cell(&mut self, row: usize, col: usize) -> Value {
        if let Some(v) = self.memo.get(&(row, col)) {
            return v.clone();
        }
        let text = self.text(row, col).trim().to_string();
        let v = if let Some(formula) = text.strip_prefix('=') {
            if self.busy.contains(&(row, col)) {
                return Value::Err(CYCLE);
            }
            self.busy.push((row, col));
            let v = match parse(formula) {
                Some(expr) => self.eval(&expr),
                None => Value::Err(ERROR),
            };
            self.busy.pop();
            v
        } else if text.is_empty() {
            Value::Empty
        } else if let Some(n) = number_of(&text) {
            Value::Num(n)
        } else if text.eq_ignore_ascii_case("true") {
            Value::Bool(true)
        } else if text.eq_ignore_ascii_case("false") {
            Value::Bool(false)
        } else {
            Value::Str(text)
        };
        self.memo.insert((row, col), v.clone());
        v
    }

    fn arg(&mut self, e: &Expr) -> Arg {
        match e {
            Expr::Range(a, b) => {
                let mut out = Vec::new();
                for r in a.0.min(b.0)..=a.0.max(b.0) {
                    for c in a.1.min(b.1)..=a.1.max(b.1) {
                        out.push(self.cell(r, c));
                    }
                }
                Arg::Range(out)
            }
            e => Arg::One(self.eval(e)),
        }
    }

    fn eval(&mut self, e: &Expr) -> Value {
        match e {
            Expr::Num(n) => Value::Num(*n),
            Expr::Str(s) => Value::Str(s.clone()),
            Expr::Bool(b) => Value::Bool(*b),
            Expr::Cell(r, c) => self.cell(*r, *c),
            // A range where one value is read.
            Expr::Range(..) => Value::Err(VALUE),
            Expr::Neg(x) => match self.eval(x).as_num() {
                Ok(n) => Value::Num(-n),
                Err(e) => Value::Err(e),
            },
            Expr::Percent(x) => match self.eval(x).as_num() {
                Ok(n) => Value::Num(n / 100.0),
                Err(e) => Value::Err(e),
            },
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.eval(a), self.eval(b));
                binary(*op, &a, &b)
            }
            Expr::Call(name, args) => {
                let args: Vec<Arg> = args.iter().map(|a| self.arg(a)).collect();
                call(name, args)
            }
        }
    }
}

fn binary(op: char, a: &Value, b: &Value) -> Value {
    if let Value::Err(e) = a {
        return Value::Err(e);
    }
    if let Value::Err(e) = b {
        return Value::Err(e);
    }
    match op {
        '&' => Value::Str(a.as_text() + &b.as_text()),
        '=' | '≠' | '<' | '>' | '≤' | '≥' => {
            let ord = compare(a, b);
            Value::Bool(match op {
                '=' => ord == std::cmp::Ordering::Equal,
                '≠' => ord != std::cmp::Ordering::Equal,
                '<' => ord == std::cmp::Ordering::Less,
                '>' => ord == std::cmp::Ordering::Greater,
                '≤' => ord != std::cmp::Ordering::Greater,
                _ => ord != std::cmp::Ordering::Less,
            })
        }
        _ => {
            let (x, y) = match (a.as_num(), b.as_num()) {
                (Ok(x), Ok(y)) => (x, y),
                (Err(e), _) | (_, Err(e)) => return Value::Err(e),
            };
            let r = match op {
                '+' => x + y,
                '-' => x - y,
                '*' => x * y,
                '/' if y == 0.0 => return Value::Err(DIV0),
                '/' => x / y,
                _ => fmath::powf(x, y),
            };
            if r.is_finite() {
                Value::Num(r)
            } else {
                Value::Err(NUM)
            }
        }
    }
}

/// Numbers before texts before booleans, as the engine orders them; texts
/// in any case alike.
fn compare(a: &Value, b: &Value) -> std::cmp::Ordering {
    let rank = |v: &Value| match v {
        Value::Num(_) | Value::Empty => 0,
        Value::Str(_) => 1,
        _ => 2,
    };
    match (a, b) {
        (Value::Str(x), Value::Str(y)) => x.to_lowercase().cmp(&y.to_lowercase()),
        (Value::Str(x), Value::Empty) => x.as_str().cmp(""),
        (Value::Empty, Value::Str(y)) => "".cmp(y.as_str()),
        _ if rank(a) == rank(b) => {
            let (x, y) = (a.as_num().unwrap_or(0.0), b.as_num().unwrap_or(0.0));
            x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal)
        }
        _ => rank(a).cmp(&rank(b)),
    }
}

/// The numbers a function that aggregates takes: each argument's, a
/// range's numbers alone (its texts, booleans and blanks skipped).
fn numbers(args: &[Arg]) -> Result<Vec<f64>, &'static str> {
    let mut out = Vec::new();
    for a in args {
        match a {
            Arg::One(v) => out.push(v.as_num()?),
            Arg::Range(vs) => {
                for v in vs {
                    match v {
                        Value::Num(n) => out.push(*n),
                        Value::Err(e) => return Err(e),
                        _ => {}
                    }
                }
            }
        }
    }
    Ok(out)
}

fn one(args: &[Arg], i: usize) -> Value {
    match args.get(i) {
        Some(Arg::One(v)) => v.clone(),
        Some(Arg::Range(_)) => Value::Err(VALUE),
        None => Value::Empty,
    }
}

fn call(name: &str, args: Vec<Arg>) -> Value {
    let num = |f: fn(f64) -> f64, args: &[Arg]| -> Value {
        if args.len() != 1 {
            return Value::Err(NA);
        }
        match one(args, 0).as_num() {
            Ok(x) => {
                let r = f(x);
                if r.is_finite() {
                    Value::Num(r)
                } else {
                    Value::Err(NUM)
                }
            }
            Err(e) => Value::Err(e),
        }
    };
    let agg = |f: &dyn Fn(&[f64]) -> Value| -> Value {
        match numbers(&args) {
            Ok(ns) => f(&ns),
            Err(e) => Value::Err(e),
        }
    };
    match name.to_ascii_uppercase().as_str() {
        "SUM" => agg(&|ns| Value::Num(ns.iter().sum())),
        "PRODUCT" => agg(&|ns| Value::Num(ns.iter().product())),
        "AVERAGE" => agg(&|ns| {
            if ns.is_empty() {
                Value::Err(DIV0)
            } else {
                Value::Num(ns.iter().sum::<f64>() / ns.len() as f64)
            }
        }),
        "MIN" => agg(&|ns| Value::Num(ns.iter().copied().reduce(f64::min).unwrap_or(0.0))),
        "MAX" => agg(&|ns| Value::Num(ns.iter().copied().reduce(f64::max).unwrap_or(0.0))),
        "COUNT" => {
            let n = args
                .iter()
                .map(|a| match a {
                    Arg::One(v) => usize::from(v.as_num().is_ok() && !matches!(v, Value::Empty)),
                    Arg::Range(vs) => vs.iter().filter(|v| matches!(v, Value::Num(_))).count(),
                })
                .sum::<usize>();
            Value::Num(n as f64)
        }
        "ABS" => num(f64::abs, &args),
        "SQRT" => num(|x| if x < 0.0 { f64::NAN } else { x.sqrt() }, &args),
        "EXP" => num(fmath::exp, &args),
        "LN" => num(|x| if x <= 0.0 { f64::NAN } else { fmath::ln(x) }, &args),
        "LOG10" => num(|x| if x <= 0.0 { f64::NAN } else { fmath::log10(x) }, &args),
        "INT" => num(f64::floor, &args),
        "SIN" => num(fmath::sin, &args),
        "COS" => num(fmath::cos, &args),
        "TAN" => num(fmath::tan, &args),
        "PI" if args.is_empty() => Value::Num(std::f64::consts::PI),
        "POWER" | "MOD" | "ROUND" | "LOG" => {
            let x = one(&args, 0).as_num();
            let y = match (name.to_ascii_uppercase().as_str(), args.len()) {
                ("ROUND", 1) => Ok(0.0),
                ("LOG", 1) => Ok(10.0),
                (_, 2) => one(&args, 1).as_num(),
                _ => return Value::Err(NA),
            };
            let (x, y) = match (x, y) {
                (Ok(x), Ok(y)) => (x, y),
                (Err(e), _) | (_, Err(e)) => return Value::Err(e),
            };
            let r = match name.to_ascii_uppercase().as_str() {
                "POWER" => fmath::powf(x, y),
                "MOD" if y == 0.0 => return Value::Err(DIV0),
                "MOD" => x - y * (x / y).floor(),
                "ROUND" => {
                    let k = fmath::powf(10.0, y.trunc());
                    (x.abs() * k + 0.5).floor() / k * x.signum()
                }
                _ if x <= 0.0 || y <= 0.0 || y == 1.0 => return Value::Err(NUM),
                _ => fmath::ln(x) / fmath::ln(y),
            };
            if r.is_finite() {
                Value::Num(r)
            } else {
                Value::Err(NUM)
            }
        }
        "IF" if (2..=3).contains(&args.len()) => match one(&args, 0).as_bool() {
            Ok(true) => one(&args, 1),
            Ok(false) if args.len() == 3 => one(&args, 2),
            Ok(false) => Value::Bool(false),
            Err(e) => Value::Err(e),
        },
        "AND" | "OR" => {
            let mut bools = Vec::new();
            for a in &args {
                match a {
                    Arg::One(v) => match v.as_bool() {
                        Ok(b) => bools.push(b),
                        Err(e) => return Value::Err(e),
                    },
                    Arg::Range(vs) => {
                        for v in vs {
                            match v {
                                Value::Bool(b) => bools.push(*b),
                                Value::Num(n) => bools.push(*n != 0.0),
                                Value::Err(e) => return Value::Err(e),
                                _ => {}
                            }
                        }
                    }
                }
            }
            if bools.is_empty() {
                return Value::Err(VALUE);
            }
            Value::Bool(if name.eq_ignore_ascii_case("and") {
                bools.iter().all(|&b| b)
            } else {
                bools.iter().any(|&b| b)
            })
        }
        "NOT" if args.len() == 1 => match one(&args, 0).as_bool() {
            Ok(b) => Value::Bool(!b),
            Err(e) => Value::Err(e),
        },
        "CONCATENATE" => {
            let mut s = String::new();
            for a in &args {
                match a {
                    Arg::One(v) => match v.as_str() {
                        Ok(t) => s.push_str(&t),
                        Err(e) => return Value::Err(e),
                    },
                    Arg::Range(_) => return Value::Err(VALUE),
                }
            }
            Value::Str(s)
        }
        "LEN" if args.len() == 1 => match one(&args, 0).as_str() {
            Ok(t) => Value::Num(t.chars().count() as f64),
            Err(e) => Value::Err(e),
        },
        "UPPER" | "LOWER" if args.len() == 1 => match one(&args, 0).as_str() {
            Ok(t) if name.eq_ignore_ascii_case("upper") => Value::Str(t.to_uppercase()),
            Ok(t) => Value::Str(t.to_lowercase()),
            Err(e) => Value::Err(e),
        },
        "TRUE" if args.is_empty() => Value::Bool(true),
        "FALSE" if args.is_empty() => Value::Bool(false),
        "PI" | "IF" | "NOT" | "LEN" | "UPPER" | "LOWER" => Value::Err(NA),
        _ => Value::Err(NAME),
    }
}

// ---- reading a formula ----------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Num(f64),
    Str(String),
    Bool(bool),
    Cell(usize, usize),
    Range((usize, usize), (usize, usize)),
    Neg(Box<Expr>),
    Percent(Box<Expr>),
    /// `+ - * / ^ &`, and `= ≠ < > ≤ ≥` for the comparisons.
    Bin(char, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Str(String),
    /// A name: an address, a function's, `TRUE`.
    Name(String),
    Op(char),
}

fn tokens(s: &str) -> Option<Vec<Tok>> {
    let cs: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit()
            || (c == '.' && cs.get(i + 1).is_some_and(char::is_ascii_digit))
        {
            let start = i;
            while i < cs.len() && (cs[i].is_ascii_digit() || cs[i] == '.') {
                i += 1;
            }
            if i < cs.len() && matches!(cs[i], 'e' | 'E') {
                let mut j = i + 1;
                if j < cs.len() && matches!(cs[j], '+' | '-') {
                    j += 1;
                }
                if j < cs.len() && cs[j].is_ascii_digit() {
                    i = j;
                    while i < cs.len() && cs[i].is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            let text: String = cs[start..i].iter().collect();
            out.push(Tok::Num(text.parse().ok()?));
        } else if c == '"' {
            let mut text = String::new();
            i += 1;
            loop {
                match cs.get(i) {
                    None => return None,
                    Some('"') if cs.get(i + 1) == Some(&'"') => {
                        text.push('"');
                        i += 2;
                    }
                    Some('"') => {
                        i += 1;
                        break;
                    }
                    Some(&ch) => {
                        text.push(ch);
                        i += 1;
                    }
                }
            }
            out.push(Tok::Str(text));
        } else if c.is_alphabetic() || c == '$' || c == '_' {
            let start = i;
            while i < cs.len() && (cs[i].is_alphanumeric() || matches!(cs[i], '$' | '_' | '.')) {
                i += 1;
            }
            out.push(Tok::Name(cs[start..i].iter().collect()));
        } else {
            let two = |a: char, b: char| c == a && cs.get(i + 1) == Some(&b);
            let op = if two('<', '>') {
                i += 1;
                '≠'
            } else if two('<', '=') {
                i += 1;
                '≤'
            } else if two('>', '=') {
                i += 1;
                '≥'
            } else if "+-*/^&=<>(),:%".contains(c) {
                c
            } else {
                return None;
            };
            i += 1;
            out.push(Tok::Op(op));
        }
    }
    Some(out)
}

/// An address (`B3`, `$B$3`): its row and column, from 0.
fn address(name: &str) -> Option<(usize, usize)> {
    let s: String = name.chars().filter(|&c| c != '$').collect();
    let split = s.find(|c: char| c.is_ascii_digit())?;
    let (letters, digits) = s.split_at(split);
    if letters.is_empty()
        || letters.len() > 4
        || !letters.chars().all(|c| c.is_ascii_alphabetic())
        || !digits.chars().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let row = digits.parse::<usize>().ok().filter(|&r| r >= 1)?;
    let col = letters.bytes().fold(0usize, |n, b| {
        n * 26 + usize::from(b.to_ascii_uppercase() - b'A' + 1)
    });
    Some((row - 1, col - 1))
}

fn parse(formula: &str) -> Option<Expr> {
    let toks = tokens(formula)?;
    let mut p = Parser { toks: &toks, at: 0 };
    let e = p.comparison()?;
    (p.at == toks.len()).then_some(e)
}

struct Parser<'a> {
    toks: &'a [Tok],
    at: usize,
}

impl Parser<'_> {
    fn peek_op(&self) -> Option<char> {
        match self.toks.get(self.at) {
            Some(Tok::Op(c)) => Some(*c),
            _ => None,
        }
    }

    fn eat(&mut self, op: char) -> bool {
        if self.peek_op() == Some(op) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn binary_level(&mut self, ops: &str, next: fn(&mut Self) -> Option<Expr>) -> Option<Expr> {
        let mut e = next(self)?;
        while let Some(op) = self.peek_op().filter(|c| ops.contains(*c)) {
            self.at += 1;
            let r = next(self)?;
            e = Expr::Bin(op, Box::new(e), Box::new(r));
        }
        Some(e)
    }

    fn comparison(&mut self) -> Option<Expr> {
        self.binary_level("=≠<>≤≥", Self::concat)
    }

    fn concat(&mut self) -> Option<Expr> {
        self.binary_level("&", Self::additive)
    }

    fn additive(&mut self) -> Option<Expr> {
        self.binary_level("+-", Self::multiplicative)
    }

    fn multiplicative(&mut self) -> Option<Expr> {
        self.binary_level("*/", Self::power)
    }

    fn power(&mut self) -> Option<Expr> {
        self.binary_level("^", Self::unary)
    }

    fn unary(&mut self) -> Option<Expr> {
        if self.eat('-') {
            return Some(Expr::Neg(Box::new(self.unary()?)));
        }
        if self.eat('+') {
            return self.unary();
        }
        let mut e = self.primary()?;
        while self.eat('%') {
            e = Expr::Percent(Box::new(e));
        }
        Some(e)
    }

    fn primary(&mut self) -> Option<Expr> {
        let tok = self.toks.get(self.at)?.clone();
        self.at += 1;
        match tok {
            Tok::Num(n) => Some(Expr::Num(n)),
            Tok::Str(s) => Some(Expr::Str(s)),
            Tok::Op('(') => {
                let e = self.comparison()?;
                self.eat(')').then_some(e)
            }
            Tok::Op(_) => None,
            Tok::Name(name) => {
                if self.eat('(') {
                    let mut args = Vec::new();
                    if !self.eat(')') {
                        loop {
                            args.push(self.comparison()?);
                            if self.eat(')') {
                                break;
                            }
                            if !self.eat(',') {
                                return None;
                            }
                        }
                    }
                    return Some(Expr::Call(name, args));
                }
                if let Some(a) = address(&name) {
                    if self.eat(':') {
                        let Some(Tok::Name(other)) = self.toks.get(self.at).cloned() else {
                            return None;
                        };
                        self.at += 1;
                        return Some(Expr::Range(a, address(&other)?));
                    }
                    return Some(Expr::Cell(a.0, a.1));
                }
                if name.eq_ignore_ascii_case("true") {
                    return Some(Expr::Bool(true));
                }
                if name.eq_ignore_ascii_case("false") {
                    return Some(Expr::Bool(false));
                }
                // A name that is no address and no function: one the
                // engine doesn't know, `#NAME?` when computed.
                Some(Expr::Call(format!("#{name}"), Vec::new()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&[&str]]) -> String {
        let rows: Vec<String> = rows.iter().map(|r| r.join("\u{1f}")).collect();
        rows.join("\u{1e}")
    }

    #[test]
    fn the_docs_formulas() {
        let g = grid(&[&[
            "2",
            "3",
            "= A1 + B1",
            "=A1/0",
            "=SUM(A1:B1)",
            "x",
            "=A1*F1",
            "=FOO(1)",
            "=A1+",
        ]]);
        let shown: Vec<String> = (0..9).map(|c| evaluated(&g, 0, c)).collect();
        assert_eq!(
            shown,
            [
                "2", "3", "5", "#DIV/0!", "5", "x", "#VALUE!", "#NAME?", "#ERROR!"
            ]
        );
    }

    #[test]
    fn formulas_read_formulas_and_cycles_are_errors() {
        let g = grid(&[&["2", "=A1*3"], &["=B1+1", "=B2"]]);
        assert_eq!(evaluated(&g, 0, 1), "6");
        assert_eq!(evaluated(&g, 1, 0), "7");
        assert_eq!(evaluated(&g, 1, 1), "#CYCLE!");
    }

    #[test]
    fn functions_texts_and_comparisons() {
        let at = |f: &str| {
            let mut row = vec!["1", "2", "3", "hi"];
            row.push(f);
            evaluated(&grid(&[&row]), 0, 4)
        };
        assert_eq!(at("=AVERAGE(A1:C1)"), "2");
        assert_eq!(at("=MAX(A1:D1)"), "3");
        assert_eq!(at("=D1&\"!\""), "hi!");
        assert_eq!(at("=IF(A1<B1, \"yes\", \"no\")"), "yes");
        assert_eq!(at("=1/3"), "0.333333333333333");
        assert_eq!(at("=2^10"), "1024");
        assert_eq!(at("=-A1+50%"), "-0.5");
        assert_eq!(at("=SQRT(-1)"), "#NUM!");
        assert_eq!(at("=sum(a1, $B$1)"), "3");
    }
}
