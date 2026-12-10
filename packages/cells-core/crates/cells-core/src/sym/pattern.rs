//! `<matchesPattern>`: whether a math matches a pattern, and what each
//! placeholder of the pattern matched, as the current core's
//! `MatchesPattern.js` asks its engine (`math.match(pattern, params)`).
//!
//! The matcher is the engine's, on the current core's math tree (the
//! JavaScript AST): `math-expressions-rs-wasm`'s `js_match.rs` at the
//! revision the core pins, which the `math-expressions` crate does not
//! export (`docs/math-expressions-requests.md`, request 4). It is copied
//! below [`matches()`] as it stands there, its default-mode entry, its tree
//! utilities and its tests left out.

// Copied as the engine has it (request 4), its nesting kept.
#![allow(clippy::collapsible_if)]

use math_expressions as me;
use me::Expr;
use me::expr::serde::{to_js, try_from_js};
use serde_json::{Map, Value};
use std::cell::Cell;
use std::collections::{HashMap, HashSet};

const BLANK: &str = "\u{ff3f}";

/// What a `<matchesPattern>` asks of a match, beside its pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PatternOpts {
    /// `allowImplicitIdentities`: a placeholder may take `0` in a sum or
    /// `1` in a product the math has no operand for.
    pub implicit_identities: bool,
    /// `allowPermutations` (on by default): the operands of `+` and `*` in
    /// any order.
    pub permutations: bool,
    /// `requireNumericMatches`: each placeholder matches a number.
    pub numeric: bool,
    /// `requireVariableMatches`: each placeholder matches a variable.
    pub variables: bool,
    /// `matchExpressionWithBlanks`: a math holding a blank may match.
    pub with_blanks: bool,
}

/// What [`matches()`] found: none when the math does not match; else what
/// each placeholder matched, in the order of the parameters (or of the
/// pattern's blanks), the blank for one the pattern never binds.
pub(crate) fn matches(
    math: &Expr,
    pattern: Option<&Expr>,
    parameters: Option<&Expr>,
    exclude: Option<&Expr>,
    opts: PatternOpts,
) -> Option<Vec<Expr>> {
    let tree = to_js(math);
    if !opts.with_blanks && contains_blank(&tree) {
        return None;
    }
    let (pattern, placeholders) = placeholders(pattern?, parameters);
    let kind = if opts.numeric {
        VarKind::Number
    } else if opts.variables {
        VarKind::Variable
    } else {
        VarKind::Any
    };
    let options = MatchOptions {
        variables: Some(placeholders.iter().map(|p| (p.clone(), kind)).collect()),
        allow_permutations: opts.permutations,
        implicit_identities: if opts.implicit_identities {
            placeholders.iter().cloned().collect()
        } else {
            HashSet::new()
        },
        implicit_identities_all: false,
    };
    let found = match_template_with_options(&tree, &pattern, &options).ok()??;
    // No match binds a variable `excludeMatches` names.
    let excluded: Vec<Expr> = match exclude {
        Some(Expr::Seq(_, xs)) => xs.clone(),
        Some(e) => vec![e.clone()],
        None => Vec::new(),
    };
    let eq = me::EqOptions::default();
    let excludes = found.values().any(|m| {
        try_from_js(m).is_ok_and(|m| {
            me::variables(&m).iter().any(|v| {
                let v = Expr::sym(v);
                excluded.iter().any(|x| me::equals_syntactic(x, &v, &eq))
            })
        })
    });
    if excludes {
        return None;
    }
    Some(
        placeholders
            .iter()
            .map(|p| {
                found
                    .get(p)
                    .and_then(|m| try_from_js(m).ok())
                    .unwrap_or(Expr::Blank)
            })
            .collect(),
    )
}

/// Whether the tree holds the blank, past any operator's name.
fn contains_blank(tree: &Value) -> bool {
    match tree {
        Value::Array(a) => a.iter().skip(1).any(contains_blank),
        Value::String(s) => s == BLANK,
        _ => false,
    }
}

/// The pattern with its placeholders named apart, and their names in
/// order: without `parameters`, each blank of the pattern a placeholder
/// of its own; with them, each parameter that is a variable (a name, or a
/// name with a subscript), wherever it stands, and the blanks literal.
fn placeholders(pattern: &Expr, parameters: Option<&Expr>) -> (Value, Vec<String>) {
    let tree = to_js(pattern);
    let used: Vec<String> = me::variables(pattern);
    // `aaa`, `aab`, ...: names the pattern does not use.
    let mut next = 26 * 27 + 1;
    let mut fresh = || loop {
        let name = crate::program::texts::letters(next, true);
        next += 1;
        if !used.contains(&name) {
            return name;
        }
    };
    let mut names = Vec::new();
    let tree = match parameters {
        None => replace(&tree, &mut |node| {
            (node.as_str() == Some(BLANK)).then(|| {
                let name = fresh();
                names.push(name.clone());
                name
            })
        }),
        Some(parameters) => {
            let given: Vec<Value> = match parameters {
                Expr::Seq(_, xs) => xs.iter().map(to_js).collect(),
                e => vec![to_js(e)],
            };
            let mut keyed: Vec<(Value, String)> = Vec::new();
            for p in given {
                if is_variable(&p) && !keyed.iter().any(|(k, _)| *k == p) {
                    let name = fresh();
                    names.push(name.clone());
                    keyed.push((p, name));
                }
            }
            replace(&tree, &mut |node| {
                keyed
                    .iter()
                    .find(|(k, _)| is_variable(node) && k == node)
                    .map(|(_, name)| name.clone())
            })
        }
    };
    (tree, names)
}

/// Whether `tree` names a variable, as the current core's
/// `isValidVariable` reads one: a name other than the blank, or a name
/// with a subscript that is a name or a number.
fn is_variable(tree: &Value) -> bool {
    match tree {
        Value::String(s) => s != BLANK,
        Value::Array(a) => {
            a.len() == 3
                && a[0].as_str() == Some("_")
                && a[1].is_string()
                && (a[2].is_string() || a[2].is_number())
        }
        _ => false,
    }
}

/// `tree` with each node `with` names replaced by that name, a node
/// offered before its operands and an operator's head left alone.
fn replace(tree: &Value, with: &mut impl FnMut(&Value) -> Option<String>) -> Value {
    if let Some(name) = with(tree) {
        return Value::String(name);
    }
    match tree {
        Value::Array(a) if !a.is_empty() => {
            let mut out = vec![a[0].clone()];
            out.extend(a[1..].iter().map(|x| replace(x, with)));
            Value::Array(out)
        }
        _ => tree.clone(),
    }
}

// ---- The engine's matcher (`js_match.rs`), as it stands there. ----

/// Move a unary minus onto a factor, folding it into a numeric literal.
///
/// `-(9·y)` matched against `b·y` binds `b`. Wrapping the literal as
/// `["-", 9]` is the same *value* as `-9`, but it is not a *number* to anything
/// that inspects the binding, and these bindings are read as coefficients:
/// DoenetML's `<matchesPattern>` hands them straight to components that expect
/// `-9`. A non-numeric factor keeps the wrapper, since there is nothing to fold
/// into.
fn negate_factor(v: &Value) -> Value {
    if let Some(i) = v.as_i64() {
        if let Some(neg) = i.checked_neg() {
            return Value::Number(neg.into());
        }
    } else if let Some(f) = v.as_f64() {
        if let Some(n) = serde_json::Number::from_f64(-f) {
            return Value::Number(n);
        }
    }
    Value::Array(vec![Value::String("-".to_string()), v.clone()])
}

/// Is this operator associative in the JS tree sense (`flatten.is_associative`)?
fn is_associative(op: &str) -> bool {
    matches!(op, "+" | "*" | "and" | "or" | "union" | "intersect")
}

/// May a wildcard absorb a group of operands under this operator?
/// (JS: associative operators plus tuple/vector shapes.)
fn allows_groups(op: &str) -> bool {
    is_associative(op) || matches!(op, "tuple" | "vector" | "altvector")
}

fn head(tree: &Value) -> Option<&str> {
    tree.as_array()?.first()?.as_str()
}

/// All operands of `tree` as though nested same-operator applications had
/// been flattened (JS `flatten.allChildren`).
fn all_children<'a>(tree: &'a Value, out: &mut Vec<&'a Value>) {
    let Some(arr) = tree.as_array() else { return };
    let Some(op) = arr.first().and_then(Value::as_str) else {
        return;
    };
    for operand in &arr[1..] {
        if is_associative(op) && head(operand) == Some(op) {
            all_children(operand, out);
        } else {
            out.push(operand);
        }
    }
}

/// Collect the wildcard names of a pattern: every distinct string leaf in
/// operand position (mirrors JS `variables_in(pattern)`, which drops
/// operators and `apply` heads).
fn pattern_variables(pattern: &Value, out: &mut HashSet<String>) {
    match pattern {
        Value::String(s) => {
            out.insert(s.clone());
        }
        Value::Array(arr) => {
            let is_apply = arr.first().and_then(Value::as_str) == Some("apply");
            for (i, operand) in arr.iter().enumerate().skip(1) {
                // The function name of an `apply` is not a variable.
                if is_apply && i == 1 && operand.is_string() {
                    continue;
                }
                pattern_variables(operand, out);
            }
        }
        _ => {}
    }
}

/// What a declared parameter is allowed to bind.
///
/// The closed replacement for legacy's predicate-function and `RegExp`
/// conditions, which are deprecated and wontfix — see the module docs. These
/// three are what DoenetML actually asks for, declared instead of computed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum VarKind {
    /// Any subtree (JS `true`).
    #[default]
    Any,
    /// Must evaluate to a real numeric constant — DoenetML's
    /// `requireNumericMatches`. `π` and `√3` qualify; `a` and `x+1` do not.
    Number,
    /// Must be a bare variable, i.e. a string leaf — DoenetML's
    /// `requireVariableMatches`. `x` qualifies; `x+x` does not.
    Variable,
    /// Admits nothing: a parameter declared with an unusable condition (JS
    /// `false`, an unknown kind string, or a deprecated `RegExp`/predicate). A
    /// pattern that must bind it therefore cannot match, so `match` fails
    /// gracefully (returns no match) rather than throwing — the legacy contract
    /// tested by `invalid matching conditions fail gracefully`.
    #[allow(dead_code)]
    Nothing,
}

/// Options for [`match_template_with_options`].
#[derive(Clone, Debug, Default)]
pub(crate) struct MatchOptions {
    /// Declared parameters and their kinds. `None` keeps the legacy default,
    /// where *every* string leaf in the pattern is a wildcard. `Some(map)`
    /// means only these names bind and every other leaf is a literal — so an
    /// empty map declares no placeholders and only an exact match succeeds.
    pub variables: Option<HashMap<String, VarKind>>,
    /// Match operands of `+` and `*` in any order.
    pub allow_permutations: bool,
    /// Parameters that may bind the operator's identity (`0` for `+`, `1` for
    /// `*`) when the tree has no operand for them, so `a x + b` matches `x`
    /// with `a = 1`, `b = 0`.
    pub implicit_identities: HashSet<String>,
    /// Every parameter may take an identity — the legacy `true` spelling.
    ///
    /// Separate from stuffing all the names into `implicit_identities` because
    /// in default mode the parameters are the *pattern's* string leaves, which
    /// a caller cannot enumerate; only the matcher knows them.
    pub implicit_identities_all: bool,
}

/// Everything the recursion needs: the declared wildcards, the two flags, and
/// the step budget that keeps the search from running away.
struct Ctx {
    wildcards: HashMap<String, VarKind>,
    allow_permutations: bool,
    implicit_identities: HashSet<String>,
    implicit_identities_all: bool,
    /// Steps left in this search, and whether one was ever refused.
    ///
    /// `Cell` rather than `&mut` because the recursion threads `&Ctx` through
    /// `match_inner` → `match_operands` → `go` → `match_inner` and holds
    /// overlapping borrows across those frames. wasm is single-threaded, so
    /// the shared mutability costs nothing.
    budget: Cell<u64>,
    exhausted: Cell<bool>,
}

impl Ctx {
    fn kind_of(&self, name: &str) -> Option<VarKind> {
        self.wildcards.get(name).copied()
    }
    /// Charge one step, or refuse once the budget is gone. A refusal unwinds
    /// the whole search as "no match", and the `exhausted` flag is what turns
    /// that into [`MatchBudgetExceeded`] at the entry point rather than a
    /// silent — and wrong — "the tree did not match".
    fn spend(&self) -> bool {
        match self.budget.get() {
            0 => {
                self.exhausted.set(true);
                false
            }
            n => {
                self.budget.set(n - 1);
                true
            }
        }
    }
    fn is_implicit(&self, pattern: &Value) -> bool {
        matches!(pattern, Value::String(s)
            if (self.implicit_identities_all || self.implicit_identities.contains(s))
                && self.wildcards.contains_key(s))
    }
}

/// The search ran past [`MAX_MATCH_STEPS`], so no answer was reached. Distinct
/// from `Ok(None)` — "the tree does not match" — because on a grading path the
/// two must never be confused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MatchBudgetExceeded;

/// Ceiling on the steps (one per [`match_inner`] entry) that a single
/// `match_template*` call may take.
///
/// [`MAX_PERMUTED_OPERANDS`] bounds the orderings tried at *one* node, but
/// `match_operands` recurses back into `match_inner`, so with
/// `allow_permutations` the costs of nested `+`/`*` levels **multiply**. A
/// 341-character tree of 7 summands of 7 factors each ran past 90 s against a
/// three-operand pattern; wasm cannot be interrupted and the grading call is
/// synchronous, so that is a hung worker. A per-node cap cannot fix a product
/// across nodes — only a budget for the search as a whole can.
///
/// Sized against measurement rather than taste: a real three-operand pattern
/// against a quadratic settles in single-digit milliseconds, while the
/// pathological trees above exhaust this in well under half a second. That is
/// two orders of magnitude of headroom over legitimate use and still a bound a
/// synchronous grading call can absorb — reaching it means the input is
/// pathological, not merely large.
pub(crate) const MAX_MATCH_STEPS: u64 = 250_000;

/// Rewrite every ordered relation to its left-pointing form, reversing the
/// operands: `a > b` → `b < a`, `a ≥ b` → `b ≤ a`, and the containment pair
/// `∋`/`⊃` → `∈`/`⊂`. Recursive, and a no-op on everything else.
fn orient_relations(v: &Value) -> Value {
    let Value::Array(items) = v else {
        return v.clone();
    };
    let mut out: Vec<Value> = items.iter().map(orient_relations).collect();
    let Some(Value::String(op)) = out.first().cloned() else {
        return Value::Array(out);
    };
    let flipped = match op.as_str() {
        ">" => "<",
        "ge" => "le",
        "ni" => "in",
        "notni" => "notin",
        "superset" => "subset",
        "notsuperset" => "notsubset",
        // `superseteq`, not the LaTeX command `supseteq`: these are JS AST
        // operator names, spelled by `RelOp`'s `Display` in `expr/tree.rs`.
        "superseteq" => "subseteq",
        "notsuperseteq" => "notsubseteq",
        _ => return Value::Array(out),
    };
    // Binary form only: a chained relation ("x < y < z") carries its operators
    // differently and is left alone.
    if out.len() != 3 {
        return Value::Array(out);
    }
    out.swap(1, 2);
    out[0] = Value::String(flipped.to_string());
    Value::Array(out)
}

/// `match_template` with the JS `match` options honored rather than dropped.
pub(crate) fn match_template_with_options(
    tree: &Value,
    pattern: &Value,
    opts: &MatchOptions,
) -> Result<Option<Map<String, Value>>, MatchBudgetExceeded> {
    let wildcards = match &opts.variables {
        Some(declared) => declared.clone(),
        None => {
            let mut names = HashSet::new();
            pattern_variables(pattern, &mut names);
            names.into_iter().map(|n| (n, VarKind::Any)).collect()
        }
    };
    let ctx = Ctx {
        wildcards,
        allow_permutations: opts.allow_permutations,
        implicit_identities: opts.implicit_identities.clone(),
        implicit_identities_all: opts.implicit_identities_all,
        budget: Cell::new(MAX_MATCH_STEPS),
        exhausted: Cell::new(false),
    };
    // Under permutations, point every ordered relation the same way first.
    // `x > y` and `y < x` are one statement, and which one an author typed
    // must not decide whether a pattern matches — JS did this by running
    // `default_order` over both trees here, "as it orients operators such as
    // inequalities and containments to a direction that won't be affected by
    // permutations". Only the orienting part is needed: the sorting half of
    // that pass is what this matcher's permutation search already does.
    let (oriented_tree, oriented_pattern);
    let (tree, pattern) = if opts.allow_permutations {
        oriented_tree = orient_relations(tree);
        oriented_pattern = orient_relations(pattern);
        (&oriented_tree, &oriented_pattern)
    } else {
        (tree, pattern)
    };
    let found = match_inner(tree, pattern, &ctx);
    // A refused step unwinds as `None`, so an exhausted search is
    // indistinguishable from a genuine non-match here — report it as neither.
    if ctx.exhausted.get() {
        return Err(MatchBudgetExceeded);
    }
    Ok(found)
}

/// Does `tree` satisfy the declared kind for a parameter?
fn kind_admits(kind: VarKind, tree: &Value) -> bool {
    match kind {
        VarKind::Any => true,
        VarKind::Nothing => false,
        VarKind::Variable => tree.is_string(),
        // Mirrors DoenetML's `isNumericConstant(fromAst(m).evaluate_to_constant())`,
        // which is a *finiteness* test. `evaluate_to_constant` deliberately
        // reports a proven `NaN` or `±∞` as a value rather than declining, so
        // both have to be excluded here rather than falling out of the `None`
        // case — otherwise a `"number"` coefficient slot binds `1/0`.
        VarKind::Number => math_expressions::expr::serde::try_from_js(tree)
            .ok()
            .and_then(|e| math_expressions::evaluate_to_constant(&e))
            .is_some_and(|c| c.re.is_finite() && c.im == 0.0),
    }
}

/// The identity element of an associative operator, for implicit-identity
/// binding: `0` for `+`, `1` for `*`.
fn identity_of(op: &str) -> Option<Value> {
    match op {
        "+" => Some(Value::Number(0.into())),
        "*" => Some(Value::Number(1.into())),
        _ => None,
    }
}

fn match_inner(tree: &Value, pattern: &Value, ctx: &Ctx) -> Option<Map<String, Value>> {
    // Every branch of the search reaches here, so charging one step per entry
    // bounds the whole thing — including the permutation loop below, whose
    // cost multiplies across nested levels.
    if !ctx.spend() {
        return None;
    }

    // A wildcard binds the whole tree, provided its declared kind admits it.
    if let Value::String(name) = pattern {
        if let Some(kind) = ctx.kind_of(name) {
            if !kind_admits(kind, tree) {
                return None;
            }
            let mut m = Map::new();
            m.insert(name.clone(), tree.clone());
            return Some(m);
        }
    }

    // Non-array pattern with no binding: leaves must be identical.
    // (Numbers compare as JSON values; `1` vs `1.0` both parse to the same
    // f64 and serde_json preserves the distinction only in spelling.)
    let Value::Array(parr) = pattern else {
        return leaf_eq(tree, pattern).then(Map::new);
    };
    let op = parr.first()?.as_str()?;
    let pattern_operands = &parr[1..];

    let mut tree_operands: Vec<&Value> = Vec::new();
    let matches_shape = head(tree) == Some(op);
    if matches_shape {
        all_children(tree, &mut tree_operands);
    }

    // JS special case: a `*` pattern also matches `-(a·b·…)`, with the
    // minus moved onto the first factor.
    let mut neg_first: Option<Value> = None;
    if (!matches_shape || tree_operands.len() < pattern_operands.len()) && op == "*" {
        if let Some(arr) = tree.as_array() {
            if arr.len() == 2 && arr[0].as_str() == Some("-") && head(&arr[1]) == Some("*") {
                tree_operands.clear();
                all_children(&arr[1], &mut tree_operands);
                // A degenerate nullary product `["*"]` leaves no factors to
                // carry the minus; leave `neg_first` unset so the `None` path
                // below is taken instead of indexing an empty vec (an abort
                // under `panic = "abort"` — `match_template` is `pub` and runs
                // on raw caller-supplied JS trees).
                if !tree_operands.is_empty() {
                    neg_first = Some(negate_factor(tree_operands[0]));
                }
            }
        }
    }
    // With implicit identities on, a pattern operand may take the operator's
    // identity instead of a tree operand. That makes a tree which is not a
    // `+`/`*` at all still matchable — `x` against `a x + b` is the whole tree
    // as the single summand, with `b` taking the `0` — so the arity checks
    // below have to let those through rather than bail early.
    let can_implicit =
        identity_of(op).is_some() && pattern_operands.iter().any(|p| ctx.is_implicit(p));
    if neg_first.is_none() {
        if !matches_shape {
            if !can_implicit {
                return None;
            }
            tree_operands.push(tree);
        }
        if tree_operands.len() < pattern_operands.len() && !can_implicit {
            return None;
        }
    }

    // Materialize the operands once so a permutation can reorder them.
    let owned_first = neg_first;
    let operands: Vec<&Value> = (0..tree_operands.len())
        .map(|i| match (&owned_first, i) {
            (Some(v), 0) => v,
            _ => tree_operands[i],
        })
        .collect();

    // Permutations are for the commutative operators only. The count is the
    // *tree's* operand count, so it is bounded before it is enumerated;
    // above the cap the in-order match stands rather than the match silently
    // becoming a very slow one.
    if ctx.allow_permutations
        && matches!(op, "+" | "*")
        && (2..=MAX_PERMUTED_OPERANDS).contains(&operands.len())
    {
        for order in permutations(operands.len()) {
            let permuted: Vec<&Value> = order.iter().map(|&i| operands[i]).collect();
            if let Some(m) = match_operands(op, &permuted, pattern_operands, ctx) {
                return Some(m);
            }
        }
        return None;
    }

    match_operands(op, &operands, pattern_operands, ctx)
}

/// Cap on how many tree operands will be permuted **at one node**. `8! =
/// 40_320` orderings is the most we will enumerate there.
///
/// This is not on its own a bound on the search: `match_operands` recurses
/// back into `match_inner`, so a nested tree multiplies this cost level by
/// level. [`MAX_MATCH_STEPS`] is what actually bounds the total.
const MAX_PERMUTED_OPERANDS: usize = 8;

/// All orderings of `0..n`, in lexicographic order.
fn permutations(n: usize) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    let mut cur: Vec<usize> = (0..n).collect();
    let mut used = vec![false; n];
    fn go(
        n: usize,
        used: &mut Vec<bool>,
        cur: &mut Vec<usize>,
        depth: usize,
        out: &mut Vec<Vec<usize>>,
    ) {
        if depth == n {
            out.push(cur.clone());
            return;
        }
        for i in 0..n {
            if used[i] {
                continue;
            }
            used[i] = true;
            cur[depth] = i;
            go(n, used, cur, depth + 1, out);
            used[i] = false;
        }
    }
    go(n, &mut used, &mut cur, 0, &mut out);
    out
}

/// Sequential operand matching with grouping (the JS default path of
/// `matchOperands`): pattern operand `i` tries absorbing 1..=max_group
/// consecutive tree operands (max_group > 1 only for group-allowing
/// operators); the last pattern operand must absorb the remainder exactly.
fn match_operands(
    op: &str,
    tree_operands: &[&Value],
    pattern_operands: &[Value],
    ctx: &Ctx,
) -> Option<Map<String, Value>> {
    fn chunk(op: &str, operands: &[&Value], start: usize, len: usize) -> Value {
        if len == 1 {
            operands[start].clone()
        } else {
            let mut arr = vec![Value::String(op.to_string())];
            arr.extend(operands[start..start + len].iter().map(|v| (*v).clone()));
            Value::Array(arr)
        }
    }

    fn consistent(a: &Map<String, Value>, b: &Map<String, Value>) -> bool {
        a.iter().all(|(k, v)| b.get(k).is_none_or(|w| v == w))
    }

    fn go(
        op: &str,
        operands: &[&Value],
        pattern_operands: &[Value],
        ctx: &Ctx,
        start: usize,
        pat_ind: usize,
        acc: &Map<String, Value>,
    ) -> Option<Map<String, Value>> {
        let n_pats = pattern_operands.len();
        let remaining = operands.len() - start;
        if pat_ind == n_pats {
            return (remaining == 0).then(|| acc.clone());
        }
        let last = pat_ind == n_pats - 1;
        // How many operands the *later* pattern operands still need. Normally
        // one each, but an implicit-identity parameter can take none, so it
        // must not reserve an operand this group could have absorbed —
        // otherwise `a x + b` against `x` leaves nothing for `a x`.
        let later_required = pattern_operands[pat_ind + 1..]
            .iter()
            .filter(|p| !ctx.is_implicit(p))
            .count();
        let max_group = if allows_groups(op) {
            remaining.saturating_sub(later_required)
        } else {
            1
        };
        // The last pattern operand must absorb everything left (JS: no
        // extended match). For non-group operators that means exactly one.
        let mut sizes: Vec<usize> = if last {
            (remaining == max_group.max(1) && remaining >= 1)
                .then_some(remaining)
                .into_iter()
                .collect()
        } else {
            (1..=max_group).collect()
        };
        // A declared implicit-identity parameter may absorb *nothing* and take
        // the operator's identity instead. Tried last, so a real operand always
        // wins over an invented one: `a x + b` against `2x+y` binds `b = y`
        // rather than `b = 0` with `y` left over.
        if ctx.is_implicit(&pattern_operands[pat_ind]) && !sizes.contains(&0) {
            sizes.push(0);
        }
        for size in sizes {
            let m = if size == 0 {
                let identity = identity_of(op)?;
                match_inner(&identity, &pattern_operands[pat_ind], ctx)
            } else {
                match_inner(
                    &chunk(op, operands, start, size),
                    &pattern_operands[pat_ind],
                    ctx,
                )
            };
            let Some(m) = m else { continue };
            if !consistent(&m, acc) {
                continue;
            }
            let mut combined = acc.clone();
            combined.extend(m);
            if let Some(result) = go(
                op,
                operands,
                pattern_operands,
                ctx,
                start + size,
                pat_ind + 1,
                &combined,
            ) {
                return Some(result);
            }
        }
        None
    }

    go(op, tree_operands, pattern_operands, ctx, 0, 0, &Map::new())
}

/// Leaf equality: strings by identity, numbers by numeric value, booleans by
/// value (JS `tree === pattern`).
fn leaf_eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        _ => a == b,
    }
}
