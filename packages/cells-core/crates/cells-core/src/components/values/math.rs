//! `<math>`: its definition and its planner.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::program::{Post, SymKind};

component! {
    /// `<math>`: lowered to a numeric chain in `value` when its expression is
    /// all numbers and numeric cells (`expr` is then NaN). Otherwise a math
    /// cell: `expr` holds an engine handle, instantiated from the template
    /// whenever a leaf changes (then simplified or expanded if the attribute
    /// says so), and `value` evaluates it (NaN with free symbols).
    tags: ["math"],
    flags: [copyable],
    text: Math(expr, value),
    settle: FromMathText(settled_type),
    extend_value: Expr(extended),
    default_prop: value,
    // A math written as a tuple keeps one cell per entry, `expr` the
    // tuple of them (ADR 0064 §1); any other has none.
    sequence: entries,
    props {
        // Both of a math's props are set by the builder from its children.
        expr: children { rendered, expr_of: expr },
        value: children { rendered, expr_of: expr },
        // How many entries its value holds (ADR 0041, inside the handle).
        numDimensions: computed(OpSpec::Sym(SymKind::Count), [expr]),
        // How its value shows (ADR 0058).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        displayBlanks: display,
        // Shown neither drawn nor in its parent's text; planned as a
        // display setting is (ADR 0071).
        hide: display,
        ..anchor
    }
    attributes {
        expand: On,
        simplify: On,
        createVectors: On,
        createIntervals: On,
        // Read where it is compared (ADR 0041, decision 7): a comparison
        // with this math alone on a side matches entries in any order.
        unordered: On,
        // How its text is read (ADR 0083), as written: read while
        // outlining (`Outline::math_read`), refused with a reference.
        format: Text,
        splitSymbols: Bool(true),
        functionSymbols: Text,
    }
    // Parsed as the type outlining settled (`compile/stages/parse.rs`), not here.
    children: Math,
    planner: Plan(plan),
}

/// The position of `expr`: the engine handle of the expression; NaN when numeric.
pub const EXPR: usize = Props::AT.expr;
/// The position of `value`: the expression's numeric value.
pub const VALUE: usize = Props::AT.value;

/// A math's props: its expression, with `post` applied, and its value.
pub(crate) fn props_of(id: ExprId, post: Post) -> Vec<Source> {
    wiring_of(id, post).finish().0
}

/// A math that `extend="$x.prop"` makes of the value: expression `id`,
/// a leaf of it, unsimplified.
pub(crate) fn extended(id: ExprId) -> Vec<Source> {
    props_of(id, Post::None)
}

/// A math's wiring: its expression, with `post` applied, and its value.
fn wiring_of(id: ExprId, post: Post) -> ElemWiring {
    wiring_of_type(ComponentType::Math, id, post)
}

/// The wiring of a type whose props are a math's (`expr`, `value`), as a
/// math's: an `<interval>`'s.
pub(crate) fn wiring_of_type(ty: ComponentType, id: ExprId, post: Post) -> ElemWiring {
    let mut wiring = ElemWiring::of(ty);
    wiring.set_planned(Planned {
        expr: Source::Flow(Flow::MathHandle(id, post)).into(),
        value: Source::Flow(Flow::MathValue(id)).into(),
    });
    wiring
}

/// What a math does to its expression, from its `expand` and `simplify`.
pub(crate) fn post_of(expand: bool, simplify: bool) -> Post {
    if expand {
        Post::Expand
    } else if simplify {
        Post::Simplify
    } else {
        Post::None
    }
}

/// The type a `<math>` is, from its text alone: a math, holding its
/// entries where it is written as a tuple of three or more
/// ([`holds_entries`]); a tuple of two, `(a, b)`, a point until the math
/// entries plan's step 4, unless it has a free symbol (`(x, 1)`): a
/// point's coordinates are numbers, and `x` lowered to one would be a
/// silent NaN. Each `$ref` is one token.
pub(crate) fn settled_type(toks: &[Token]) -> ComponentType {
    match tuple_entries(toks).map(|entries| entries.len()) {
        // A tuple a math holds as its entries (ADR 0064 §1).
        Some(n) if holds_entries(n) => ComponentType::Math,
        // A pair, until it is one too (the math entries plan, step 4): a
        // point, unless it has a free symbol, as a point's coordinates are
        // numbers (`(x, 1)`).
        Some(2) => {
            let free_symbol = toks.iter().enumerate().any(|(i, tok)| {
                matches!(tok, Token::Ident(_)) && !matches!(toks.get(i + 1), Some(Token::LParen))
            });
            if free_symbol {
                ComponentType::Math
            } else {
                ComponentType::Point
            }
        }
        _ => ComponentType::Math,
    }
}

#[cfg(feature = "testing")]
thread_local! {
    static WITH_ENTRIES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether a `<math>` written as a tuple is a math holding its entries
/// (ADR 0076 step 8, the storage half), not a point or a tuple: on only
/// inside [`math_with_entries`], until it is the only way.
pub(crate) fn with_entries() -> bool {
    #[cfg(feature = "testing")]
    {
        WITH_ENTRIES.with(std::cell::Cell::get)
    }
    #[cfg(not(feature = "testing"))]
    {
        false
    }
}

/// Whether a `<math>` written as a tuple of `n` entries holds them in
/// cells of its own (ADR 0064 §1): one of three or more always (the math
/// entries plan, step 3), a pair where [`with_entries`] says.
pub(crate) fn holds_entries(n: usize) -> bool {
    n >= 3 || (n == 2 && with_entries())
}

/// `f`, with every `<math>` written as a tuple loaded as a math holding
/// its entries ([`with_entries`]), on this thread.
#[cfg(feature = "testing")]
pub(crate) fn math_with_entries<T>(f: impl FnOnce() -> T) -> T {
    let was = WITH_ENTRIES.with(|w| w.replace(true));
    let out = f();
    WITH_ENTRIES.with(|w| w.set(was));
    out
}

/// A math written as a tuple (ADR 0064 §1): one cell per entry, each what
/// its text plans to (a number chain where it is numeric, which a request
/// writes, a math cell where it is symbolic), and its expression the tuple
/// of them, whose inverse writes each entry it changes.
fn with_entry_cells(ctx: &mut PlanCtx<'_, '_>, entries: Vec<ExprId>) -> Result<ElemWiring> {
    let n = entries.len();
    let Ok(n8) = u8::try_from(n) else {
        return Err(Error::Unsupported(format!("a tuple of {n} entries")));
    };
    // A literal or a reference as itself; any other entry lowered where
    // numeric, else a math cell.
    let cells: Vec<Wire> = entries
        .into_iter()
        .map(|id| match ctx.plan_expr(id) {
            Source::Flow(Flow::Math(id)) => Source::Flow(Flow::MathEntry(id)).into(),
            planned => planned.into(),
        })
        .collect();
    let mut wiring = ElemWiring::with_list(ComponentType::Math, n);
    wiring.set_sequence("entries", cells);
    let ports = wiring.sequence_ports("entries");
    let at = Props::PORTS;
    wiring.set_planned(Planned {
        expr: Wire::computed(OpSpec::Sym(SymKind::Tuple { n: n8, kinds: 0 }), ports),
        value: Source::value_of(at.expr, at.expr).into(),
    });
    Ok(wiring)
}

/// Plans a `<math>` as the type its text makes it: a point's or a tuple's
/// entries, or a math cell, simplified or expanded as its attributes say.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    Ok(match ctx.parsed_math()? {
        ParsedMath::Entries(entries) if ctx.component_type() == ComponentType::Point => {
            let [x, y] = entries[..] else {
                unreachable!("a point is a tuple of two")
            };
            let (x, y) = (ctx.plan_expr(x), ctx.plan_expr(y));
            super::super::geometry::point::wiring_of(x, y)
        }
        ParsedMath::Entries(entries) if ctx.component_type() == ComponentType::Math => {
            with_entry_cells(ctx, entries)?
        }
        ParsedMath::Entries(entries) => {
            if entries.len() > super::MAX_TUPLE {
                return Err(Error::Unsupported(format!(
                    "a tuple of {} entries (at most {})",
                    entries.len(),
                    super::MAX_TUPLE
                )));
            }
            let entries = entries.into_iter().map(|id| ctx.plan_expr(id)).collect();
            super::tuple::wiring_of(entries)
        }
        ParsedMath::Expr(id) => {
            let attrs = Attrs::of(ctx.record());
            // Tuples made vectors and pairs made intervals before the rest
            // (ADR 0041, decision 8).
            let post = post_of(attrs.expand, attrs.simplify)
                .with_shapes(attrs.createVectors, attrs.createIntervals);
            wiring_of(id, post)
        }
    })
}
