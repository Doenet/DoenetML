//! `<math>`: its definition and its planner.

use crate::compile::api::*;
use crate::components::define::*;
use crate::components::{ComponentType, OrRef, Settle};
use crate::error::{Error, Result};
use crate::program::{Post, SymKind};

/// What a math's `simplify` takes (ADR 0095), as the current core shows
/// it: `full` written bare or `true`, `none` written `false`.
pub(crate) const SIMPLIFY: &[&str] = &[
    "none",
    "full",
    "numbers",
    "numberspreserveorder=numbersPreserveOrder",
    "normalizeorder=normalizeOrder",
    "true=full",
    "false=none",
    "=full",
];

component! {
    /// A math, and a `<coords>`, a math whose tuples are vectors.
    tags {
        /// `<math>`: lowered to a numeric chain in `value` when its
        /// expression is all numbers and numeric cells (`expr` is then NaN).
        /// Otherwise a math cell: `expr` holds an engine handle,
        /// instantiated from the template whenever a leaf changes (then
        /// simplified or expanded if the attribute says so), and `value`
        /// evaluates it (NaN with free symbols).
        "math" => MathKind::Math,
        /// `<coords>`: a `<math>` with `createVectors` always on, the
        /// coordinates of a point as the current core's `Coords.js` holds
        /// them, which outlining settles as itself whatever its text
        /// (`<coords extend="$P.coords"/>`, `<coords>(1, 2)</coords>`).
        "coords" => MathKind::Coords => .settle(Settle::FromMathText(coords_settled)),
        // inputs-ode group
        /// `<rightHandSide>`: a `<math>` that is an equation of the
        /// `<odeSystem>` it sits in (ADR 0118).
        "rightHandSide" => MathKind::Math => .roles(&[crate::components::Role::RightHandSide])
            .settle(Settle::FromMathText(right_hand_side_settled)),
    }
    flags: [copyable, warns_at_dangling_operator, shows_evaluations, shown_extend_is_bare],
    text: Math(expr, value),
    settle: FromMathText(settled_type),
    extend_value: Expr(extended),
    default_prop: value,
    // A math written as a tuple keeps one cell per entry, `expr` the
    // tuple of them (ADR 0064 §1); any other has none.
    sequence: [entries],
    props {
        // Both of a math's props are set by the builder from its children.
        expr: children { rendered, expr_of: expr },
        value: children { rendered, expr_of: expr },
        // What it shows where it is lowered to numbers: its text as
        // written, `$n + 1` as `3 + 1` (#3471); NaN where `expr` is the
        // math it shows.
        written: by_planner { private, rendered },
        // How many entries its value holds (ADR 0041, inside the handle).
        numDimensions: computed(OpSpec::Sym(SymKind::Count), [expr]),
        // How its value shows (ADR 0058).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        displayBlanks: display,
        // Its text and its LaTeX, rounded and written as its display
        // settings ask (#2987).
        text: computed(
            OpSpec::Sym(SymKind::MathText { latex: false, number: false, rounded: false, plain: false }),
            [expr, value, displayDigits, displayDecimals, displaySmallAsZero, padZeros,
                avoidScientificNotation, displayBlanks, written]
        ) { text, derived },
        latex: computed(
            OpSpec::Sym(SymKind::MathText { latex: true, number: false, rounded: false, plain: false }),
            [expr, value, displayDigits, displayDecimals, displaySmallAsZero, padZeros,
                avoidScientificNotation, displayBlanks, written]
        ) { text, derived },
        // What a comparison as written reads of it (#3471): planned only
        // where a document compares as written (`compile::read_names`).
        asWritten: computed(OpSpec::Sym(SymKind::AsWritten), [written, expr, value]) {
            private, derived
        },
        // Its value as a number, as math, and whether it is a number as it
        // stands or evaluates to a real one: derived (#3646, ADR 0127).
        number: computed(OpSpec::Sym(SymKind::MathNumber), [expr, value]) {
            derived, expr_of: number
        },
        isNumber: computed(OpSpec::Sym(SymKind::MathIs { numeric: false }), [expr, value, written]) {
            boolean, derived
        },
        isNumeric: computed(OpSpec::Sym(SymKind::MathIs { numeric: true }), [expr, value, written]) {
            boolean, derived
        },
        // Shown neither drawn nor in its parent's text; planned as a
        // display setting is (ADR 0071).
        hide: display,
        // 1 when it is written `unordered`, or holds one reference to a
        // math that is (planned as a display setting is: a sole child's,
        // ADR 0104); not given (NaN) otherwise.
        unordered: display { boolean },
        // Its attributes, read back as the current core shows them (ADR
        // 0124): a flag on or off, a keyword among its values.
        expand: echo("false"),
        createVectors: echo("false"),
        createIntervals: echo("false"),
        splitSymbols: echo("true"),
        parseScientificNotation: echo("false"),
        simplify: echo_choice(crate::components::values::math::SIMPLIFY),
        // How its text is read, which no write changes (#5337).
        format: echo_choice(&["text", "latex"]) { takes_no_change },
        renderMode: echo_choice(&["inline", "display"]),
        // What a full simplify assumes, its `assumptions` as written,
        // else the blank; the symbols its text reads as functions, as
        // written, else `f, g` (the current core's). Made only where read
        // (ADR 0127).
        assumptions: by_planner { derived, expr_of: assumptions },
        functionSymbols: by_planner { text, derived },
        ..anchor
    }
    combined_props {
        // Where it is drawn in a graph (#2987).
        anchor: [anchorX, anchorY],
    }
    attributes {
        // Its first value, read once when it is made and then its own
        // (COPIES-1.7, #3244): parsed as its content would be.
        initialValue: Written,
        expand: Flag(false),
        // `full` (bare, `true`), `none` (`false`), or a level short of
        // full (`numbers`, ADR 0095); one reference, followed as the
        // document runs (ATTRIBUTES-1.2, #3010).
        simplify: TextOrRef,
        createVectors: On,
        createIntervals: On,
        // Read where it is compared (ADR 0041, decision 7): a comparison
        // with this math alone on a side matches entries in any order.
        unordered: Flag(false),
        // How its text is read (ADR 0083), as written: read while
        // outlining (`Outline::math_read`), refused with a reference.
        format: Text,
        splitSymbols: Bool(true),
        functionSymbols: Text,
        // Numbers in scientific notation (`1E-15`), read while outlining
        // as `format` is (ADR 0104).
        parseScientificNotation: Bool(false),
        // What a full simplify may assume (`x > 0`, `x elementof R`; ADR
        // 0102): a relation, an `and` of them, or a list of either.
        assumptions: Math,
        // Its value when it would be `＿` (VALUES-2.5).
        valueOnBlank: Math,
        // How it is typeset, `inline` or `display` (#2986): the renderer
        // reads it, and its echo shows it.
        renderMode: TextOrRef,
    }
    // Parsed as the type outlining settled (`compile/stages/parse.rs`), not here.
    // A click or a focus: what waits on it acts (ADR 0092, LISTS-2.6).
    actions {
        mathClicked: crate::components::geometry::point::nothing [Click],
        mathFocused: crate::components::geometry::point::nothing [Focus],
    }
    children: Math,
    planner: Plan(plan),
}

/// Whether `ty` is a `<math>`.
pub(crate) fn is_math(ty: ComponentType) -> bool {
    ty == ComponentType::Math
}

/// Whether a `ty` made from a math holds its tuple whole, of any number of
/// entries, not its entries as a point does: a `<coords>` (#5010).
pub(crate) fn reads_whole_tuple(ty: ComponentType) -> bool {
    ty == ComponentType::Coords
}

/// Whether reading prop `sel` of a `ty` reads its value: a math read as
/// its expression, as one a point follows is (`expr`, #4957).
pub(crate) fn reads_its_value(ty: ComponentType, sel: crate::components::decl::PropSel) -> bool {
    is_math(ty) && ty.resolve_prop("expr") == Some(sel)
}

/// A math's props: its expression, with `post` applied, and its value.
pub(crate) fn props_of(id: ExprId, post: Post) -> Vec<Source> {
    wiring_of(id, post).finish().0
}

/// A math that `extend="$x.prop"`, or an extend of another type, makes
/// of the value: expression `id`, a leaf of it, with `post`, what the
/// math's own `simplify` and `expand` ask (`<math extend="$product"
/// simplify/>` is simplified, CORE-REQUESTS row 116).
pub(crate) fn extended(id: ExprId, post: Post) -> Vec<Source> {
    props_of(id, post)
}

/// A math's wiring: its expression, with `post` applied, and its value.
fn wiring_of(id: ExprId, post: Post) -> ElemWiring {
    wiring_of_type(ComponentType::Math, id, post)
}

/// What a math's planner is handed by its tag: a `<math>`, or a
/// `<coords>`, whose tuples are always vectors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MathKind {
    /// A `<math>`.
    Math,
    /// A `<coords>`: `createVectors` always on.
    Coords,
}

// inputs-ode group
/// A right-hand side is one whatever its text.
fn right_hand_side_settled(_: &[Token]) -> ComponentType {
    ComponentType::RightHandSide
}

/// A coords is a coords whatever its text.
fn coords_settled(_: &[Token]) -> ComponentType {
    ComponentType::Coords
}

/// Whether a lowered math of type `ty`, whose text is `id`, keeps its
/// expression made from its leaves whatever its value (VALUES-1.1, #3471):
/// a `<math>` shows what is written, `$n + 1` as `3 + 1`, not the number
/// its value is. A lone reference shows its referent's text
/// ([`WrittenForm::Of`]), else its value, and so does text an
/// evaluation was inlined into (`$$f(1)` shows `11`, as an `<evaluate>`
/// would); any other type with a math's props (an `<interval>`), only
/// while its value is missing (ADR 0046).
pub(crate) fn shows_written(
    ty: ComponentType,
    plans: &crate::compile::ir::Plans,
    id: ExprId,
) -> bool {
    use crate::compile::ir::expr::Expr;
    fn inlines(plans: &crate::compile::ir::Plans, id: ExprId) -> bool {
        match plans.arena.get(id) {
            Expr::Cell(p) => plans.inlined_refs.contains(p),
            Expr::Num(_) | Expr::Sym(_) => false,
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => inlines(plans, *a) || inlines(plans, *b),
            Expr::Neg(a) => inlines(plans, *a),
            Expr::Call(_, args)
            | Expr::Operator(args)
            | Expr::Shape(args)
            | Expr::Written(args) => args.iter().any(|&a| inlines(plans, a)),
        }
    }
    matches!(
        ty,
        ComponentType::Math | ComponentType::Coords | ComponentType::RightHandSide
    ) && !matches!(plans.arena.get(id), Expr::Cell(_))
        && (plans.inlined_refs.is_empty() || !inlines(plans, id))
}

/// Where the text as written of a component of type `ty`, planned as
/// `plan`, comes from, for math that reads it (math.content): a lowered
/// math's own, one reference's referent (`<math>$q</math>`), or none (its
/// expression, or its number, is all it has).
pub(crate) enum WrittenForm {
    Own,
    Of(crate::compile::api::RefId),
    None,
}

/// How many references to a math of one reference a [`WrittenForm`] is
/// looked for through.
pub(crate) const MAX_FORMS: u32 = 32;

/// The `value`, `written` and `expr` ports of a type that has a text as
/// written.
pub(crate) fn form_ports(ty: ComponentType) -> Option<[usize; 3]> {
    Some([
        ty.prop_index("value")?,
        ty.prop_index("written")?,
        ty.prop_index("expr")?,
    ])
}

/// The [`WrittenForm`] of a component of type `ty` planned as `props`.
pub(crate) fn written_form(
    ty: ComponentType,
    plans: &crate::compile::ir::Plans,
    props: &[Source],
) -> WrittenForm {
    use crate::compile::ir::expr::Expr;
    let Some(source) = ty.prop_index("written").and_then(|pi| props.get(pi)) else {
        return WrittenForm::None;
    };
    match source {
        Source::Flow(Flow::MathWritten(id, _)) => match plans.arena.get(*id) {
            Expr::Cell(p) if !plans.leaf_shapes.contains_key(p) => WrittenForm::Of(*p),
            _ if shows_written(ty, plans, *id) && plans.arena.any_cell(*id, &|_| true) => {
                WrittenForm::Own
            }
            _ => WrittenForm::None,
        },
        // An extend's, or a copy's, is its referent's.
        Source::Flow(Flow::Alias(Arg::Ref(
            p,
            crate::compile::ir::Sel::Whole | crate::compile::ir::Sel::Port(_),
        ))) => WrittenForm::Of(*p),
        _ => WrittenForm::None,
    }
}

/// The wiring of a type whose props are a math's (`expr`, `value`), as a
/// math's: an `<interval>`'s.
pub(crate) fn wiring_of_type(ty: ComponentType, id: ExprId, post: Post) -> ElemWiring {
    wiring_of_entries(ty, id, post, 0)
}

/// Wiring with ports for `n` entries.
fn wiring_with(ty: ComponentType, n: usize) -> ElemWiring {
    match n {
        0 => ElemWiring::of(ty),
        n => ElemWiring::with_list(ty, n),
    }
}

/// [`wiring_of_type`] with ports for `n` entries.
fn wiring_of_entries(ty: ComponentType, id: ExprId, post: Post, n: usize) -> ElemWiring {
    let mut wiring = wiring_with(ty, n);
    let at = Props::PORTS;
    let mut planned = vec![
        (
            at.expr,
            Wire::from(Source::Flow(Flow::MathHandle(id, post))),
        ),
        (at.value, Wire::from(Source::Flow(Flow::MathValue(id)))),
    ];
    // Another type's props are a math's `expr` and `value` alone.
    if matches!(
        ty,
        ComponentType::Math | ComponentType::Coords | ComponentType::RightHandSide
    ) {
        planned.push((
            at.written,
            Wire::from(Source::Flow(Flow::MathWritten(id, post))),
        ));
        // Planned where read, by `plan` (ADR 0127); a math made for
        // another's part has neither.
        planned.push((at.assumptions, Wire::absent()));
        planned.push((at.functionSymbols, Wire::absent()));
    }
    wiring.set_planned(planned);
    wiring
}

/// `wiring` with its expression that of `valueOnBlank` where it would be
/// `＿` (VALUES-2.5): a math holding a blank part
/// keeps it (item 8).
fn on_blank(
    ctx: &mut PlanCtx<'_, '_>,
    mut wiring: ElemWiring,
    id: ExprId,
    nodes: &[crate::dast::NodeId],
) -> Result<ElemWiring> {
    let fallback = crate::components::operators::over_math::attr_math(ctx, nodes)?;
    let (number, math_ref) = ctx.math_shape(id);
    // A number as written is never blank.
    if number {
        return Ok(wiring);
    }
    // Its value reads its own `expr` (`Flow::MathValue`), so follows.
    let expr = Props::PORTS.expr;
    let own_expr = wiring.take(expr);
    let held_expr = wiring.hidden(own_expr);
    let fallback_expr = wiring.hidden(Source::sym_expr(fallback, Post::None));
    let nan_blank = wiring.hidden(Source::constant(f64::from(u8::from(math_ref))));
    wiring.replace(
        expr,
        Source::computed(
            OpSpec::Sym(SymKind::MathOnBlank),
            vec![held_expr, fallback_expr, nan_blank],
        ),
    );
    Ok(wiring)
}

/// A math simplified under its `assumptions` (ADR 0104): its expression,
/// its tuples and pairs made vectors and intervals as `shapes` asks, then
/// [`SymKind::SimplifyAssuming`] of it and the assumptions, which may
/// follow a value.
fn assuming(
    ctx: &mut PlanCtx<'_, '_>,
    ty: ComponentType,
    id: ExprId,
    nodes: &[crate::dast::NodeId],
    expand: bool,
    shapes: (bool, bool),
    n: usize,
) -> Result<ElemWiring> {
    let mut wiring = wiring_with(ty, n);
    let assumed = crate::components::operators::over_math::attr_math(ctx, nodes)?;
    let assumed = wiring.hidden(Source::sym_expr(assumed, Post::None));
    // One that reads nothing is held as state, which a write sets.
    let post = Post::None.with_shapes(shapes.0, shapes.1);
    let held = match ctx.expr_reads_nothing(id) {
        true => {
            let made = Source::math_handle(id, post);
            wiring.hidden_wire(Wire::given_as(GivenId::Children(0), made))
        }
        false => wiring.hidden(Source::sym_expr(id, written_through(ctx, id, post))),
    };
    wiring.set_planned(Planned {
        assumptions: Wire::absent(),
        functionSymbols: Wire::absent(),
        expr: Wire::computed(
            OpSpec::Sym(SymKind::SimplifyAssuming { expand }),
            vec![held, assumed],
        ),
        value: Source::Flow(Flow::MathValue(id)).into(),
        // Symbolic: it shows its `expr`.
        written: Wire::absent(),
    });
    Ok(wiring)
}

/// A math's `simplify` as written, none where a reference gives it.
fn written_simplify(attrs: &Attrs) -> Option<&str> {
    match &attrs.simplify {
        Some(OrRef::Literal(text)) => Some(text),
        _ => None,
    }
}

/// A `true` or `false` setting (`expand`) as written, false where a
/// reference gives it.
pub(crate) fn written_flag(flag: &Source) -> bool {
    matches!(flag, Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) if *v != 0.0 && !v.is_nan())
}

/// A `true` or `false` setting that a reference gives, none where it is
/// written, or names a value of another type, which is an error at it, read
/// as not written. It is false while the conditional it names shows nothing.
pub(crate) fn live_flag(ctx: &mut PlanCtx<'_, '_>, flag: &Source) -> Option<Source> {
    match flag {
        Source::Flow(Flow::Alias(Arg::Ref(p, _)))
            if matches!(ctx.ref_kind(*p), Some(ValueKind::Boolean) | None) =>
        {
            ctx.or_default(Some(flag.clone()), Arg::Const(0.0))
        }
        _ => None,
    }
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

/// What a math does to its expression, from its `simplify` as written
/// (none when not written; a level short of full, ADR 0095) and its
/// `expand`; a `simplify` the current core does not name is refused.
pub(crate) fn level_post(simplify: Option<&str>, expand: bool) -> Result<Post> {
    use crate::program::Simplify;
    let level = match simplify {
        None => Simplify::None,
        Some(text) => crate::program::simplify_level(text).ok_or_else(|| Error::BadKeyword {
            attr: "simplify".into(),
            text: text.trim().into(),
            allowed: "none, full, numbers, numbersPreserveOrder, normalizeOrder".into(),
        })?,
    };
    Ok(match level {
        // Expanded rather than simplified when both are asked, as before.
        Simplify::Full => post_of(expand, true),
        level => Post::of_level(level, expand),
    })
}

/// An error at a `simplify` written as a keyword it does not take
/// (DIAGNOSTICS-2.8), for a type whose value it does not change.
pub(crate) fn told_simplify(ctx: &mut PlanCtx<'_, '_>, simplify: Option<&str>) {
    if let Err(error) = level_post(simplify, false) {
        ctx.error_not_boxing(&error);
    }
}

/// The word that setting `attr` of words `choices`, written as reference
/// `p`, stands for (ATTRIBUTES-1.4, #5711, #5713, #5714): a text compared
/// with the words, in any case (`true` and `false` none of them); a
/// boolean the word `true` or `false` stands for in it. A text that can't
/// change and is none is a warning at the attribute, any other type an
/// error at the reference; each read as not written, its first word.
pub(crate) fn word_of(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    attr: &str,
    p: RefId,
    choices: &'static [&'static str],
) -> Source {
    let default = match choices[0].split_once('=') {
        Some((_, v)) => v,
        None => choices[0],
    };
    let p = ctx.word_shown(p);
    match ctx.ref_kind(p) {
        Some(ValueKind::Text) => {
            if let Some(fixed) = ctx.attr_fixed_text(attr)
                && !is_setting_word(&fixed, choices)
            {
                let (message, args) = text_not_a_word(attr, &fixed, choices);
                ctx.warn_at_attribute(attr, "doenet-w0279", &message, &args);
                return Source::Leaf(Leaf::GivenText(Some(ctx.intern(default))));
            }
            ctx.word_of_text(wiring, p, choices)
        }
        Some(ValueKind::Boolean) => match ctx.word_of_boolean(wiring, p, choices) {
            Some(word) => word,
            None => mixed(ctx, attr, p, default),
        },
        _ => mixed(ctx, attr, p, default),
    }
}

/// What [`word_of`] reports of setting `attr`, one whose word changes
/// nothing its element computes.
pub(crate) fn told_word(
    ctx: &mut PlanCtx<'_, '_>,
    attr: &str,
    p: RefId,
    choices: &'static [&'static str],
) {
    let mut unused = ElemWiring::of(ctx.component_type());
    word_of(ctx, &mut unused, attr, p, choices);
}

/// Math `expr` simplified as `level`, the reference its element's
/// `simplify` is written as, says as the document runs (ATTRIBUTES-1.2,
/// #5710, #5362), under its `assumptions` while that is fully.
pub(crate) fn simplified_by(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    expr: Wire,
    level: RefId,
    expand: bool,
    assumptions: Option<&[crate::dast::NodeId]>,
) -> Result<Wire> {
    let level = word_of(ctx, wiring, "simplify", level, SIMPLIFY);
    let (expr, level) = (wiring.hidden_wire(expr), wiring.hidden(level));
    let assumed = match assumptions {
        Some(nodes) => Some(assumed(ctx, wiring, nodes)?),
        None => None,
    };
    Ok(leveled(ctx, wiring, expr, level, expand, assumed).into())
}

/// What an `assumptions` written as `nodes` says, as a port.
fn assumed(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    nodes: &[crate::dast::NodeId],
) -> Result<Port> {
    let id = crate::components::operators::over_math::attr_math(ctx, nodes)?;
    Ok(wiring.hidden(Source::sym_expr(id, Post::None)))
}

/// Math `made` simplified as the text `level` says as the document runs,
/// expanded too if `expand`; under what `assumed` holds while it says to
/// simplify fully, the only level that assumes (ADR 0102).
fn leveled(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    made: Port,
    level: Port,
    expand: bool,
    assumed: Option<Port>,
) -> Source {
    let to = crate::program::NormalizeFor::Math;
    let by = OpSpec::Sym(SymKind::NormalizeBy { expand, to });
    let plain = Source::computed(by, vec![made, level]);
    let Some(assumed) = assumed else {
        return plain;
    };
    let full = ctx.intern("full");
    let full = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(full))));
    let is_full = OpSpec::Sym(SymKind::TextPlace { n: 1 });
    let is_full = wiring.hidden(Source::computed(is_full, vec![level, full]));
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, is_full, 1.0));
    let assuming = OpSpec::Sym(SymKind::SimplifyAssuming { expand });
    let assuming = Source::computed(assuming, vec![made, assumed]);
    let sides = [plain, assuming].map(|side| wiring.hidden(side));
    let choose = OpSpec::Vec(crate::program::VecOp::Choose { n: 2 });
    Source::computed(choose, vec![pick, sides[0], sides[1]])
}

/// A value of another type in setting `attr` of words: an error at the
/// reference, the attribute read as not written (VALUES-1.4).
fn mixed(ctx: &mut PlanCtx<'_, '_>, attr: &str, p: RefId, default: &str) -> Source {
    let message = format!(
        "`{}` isn't a text, so it is none of the words `{attr}` takes, and `{attr}` is read as not written. Write one of the words, or name a text that holds one.",
        ctx.ref_written(p)
    );
    let _ = ctx.type_mix(Some(p), &message);
    Source::Leaf(Leaf::GivenText(Some(ctx.intern(default))))
}

/// The type a `<math>` is, from its text: always a math (ADR 0064 §1),
/// one written as a tuple holding its entries ([`holds_entries`]).
pub(crate) fn settled_type(toks: &[Token]) -> ComponentType {
    let _ = toks;
    ComponentType::Math
}

/// Whether a `<math>` written as a tuple of `n` entries holds them in
/// cells of its own (ADR 0064 §1): every tuple, of two entries or more.
pub(crate) fn holds_entries(n: usize) -> bool {
    n >= 2
}

/// An entry of a tuple whose text `id` reads what may be symbolic: its
/// expression with `post` where the type pass types it math, else its
/// number.
fn entry_as(wiring: &mut ElemWiring, id: ExprId, post: Post) -> Wire {
    let entry = Source::Flow(Flow::MathEntry(id));
    if post == Post::None {
        return entry.into();
    }
    let expr = wiring.hidden(Source::Flow(Flow::MathHandle(id, post)));
    let number = wiring.hidden(entry);
    Source::held_of(expr, number).into()
}

/// A number read as the math it is, one-way.
pub(crate) const NUMBER_AS_MATH: OpSpec = OpSpec::Sym(SymKind::NumberAsMath {
    writes: false,
    symbolic: true,
});

/// The number one of `ty` holds as the math it is, where another of what is
/// chosen among holds math: what is written to it goes to the number, a math
/// that is no number only to a `<math>`'s (ADR 0139).
pub(crate) fn chosen_as_math(ty: Option<ComponentType>) -> OpSpec {
    OpSpec::Sym(SymKind::NumberAsMath {
        writes: true,
        symbolic: ty == Some(ComponentType::Math),
    })
}

/// The number in `port` as math with `post` applied, for one that may be
/// written a math that is no number (ADR 0139): what is written to it goes to
/// the number as it is, and shows with `post`.
fn normalized_number(wiring: &mut ElemWiring, port: Port, post: Post) -> Port {
    let as_math = OpSpec::Sym(SymKind::NumberAsMath {
        writes: true,
        symbolic: true,
    });
    let number = wiring.hidden(Source::computed(as_math, vec![port]));
    wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::Normalize { post }),
        vec![number],
    ))
}

/// A math written as a tuple (ADR 0064 §1): one cell per entry, each what
/// its text plans to (a number chain where it is numeric, which a request
/// writes, a math cell where it is symbolic), and its expression the tuple
/// of them, whose inverse writes each entry it changes.
fn with_entry_cells(
    ctx: &mut PlanCtx<'_, '_>,
    ty: ComponentType,
    entries: Vec<ExprId>,
    post: Post,
) -> Result<ElemWiring> {
    let n = entries.len();
    let Ok(n8) = u8::try_from(n) else {
        return Err(Error::Unsupported(format!("a tuple of {n} entries")));
    };
    // A literal or a reference as itself; any other entry lowered where
    // numeric, else a math cell. Simplified or expanded, a symbolic entry
    // is simplified as the math says, as any expression is (math.simplify,
    // `x + x` is `2 x`); a numeric one is still lowered, which folds its
    // numbers and which a request writes, but under `normalizeOrder`, which
    // keeps numbers as written, a constant is kept as written (`1 + 1`).
    let keeps_numbers = matches!(
        post,
        Post::Level {
            level: crate::program::SimplifyLevel::NormalizeOrder,
            expand: false
        }
    );
    let mut wiring = ElemWiring::with_list(ty, n);
    let mut cells: Vec<Wire> = Vec::with_capacity(n);
    // The entries lowered to numbers that the tuple holds as written
    // (math.content), `($a^2, $b)` as `(2^2, 3)`: a chain's own text, a
    // lowered math's. Simplified, each is its number.
    let mut forms: Vec<Option<Source>> = vec![None; n];
    // The numbers written in a tuple simplified or expanded: each is held as
    // its number, and one written a math that is none (ADR 0139) is that
    // simplified in the tuple.
    let mut reread = vec![false; n];
    for (k, id) in entries.into_iter().enumerate() {
        if post == Post::None {
            forms[k] = match ctx.plan_expr(id) {
                Source::Flow(Flow::Alias(Arg::Ref(p, _))) => ctx.lowered_math(p),
                Source::Flow(Flow::Math(id)) if ctx.expr_is_numeric(id) => {
                    Some(Source::sym_expr(id, Post::None))
                }
                // Text that is no number as written (`6/2`): the entry is
                // still its number, which a vector or a polygon reads and
                // a drag writes.
                Source::Leaf(_)
                    if !ctx.source_text(&Source::math(id)).is_some_and(|t| {
                        crate::compile::ir::expr::number_as_math(t.trim()).is_some()
                    }) =>
                {
                    Some(Source::sym_expr(id, Post::None))
                }
                _ => None,
            };
        }
        reread[k] = post != Post::None
            && !keeps_numbers
            && matches!(ctx.plan_expr(id), Source::Leaf(_))
            && ctx.expr_reads_nothing(id);
        cells.push(match ctx.plan_expr(id) {
            // One reference: the expression where the type pass types it
            // symbolic, with the math's `simplify` and `expand`, else the
            // number it names (which a request writes). The value of a
            // symbolic math alone is no number, and a text's is its place
            // among the texts.
            Source::Flow(Flow::Alias(_)) => entry_as(&mut wiring, id, post),
            Source::Leaf(_)
                if keeps_numbers
                    && !ctx
                        .source_text(&Source::math(id))
                        .is_some_and(|t| t.trim().parse::<f64>().is_ok()) =>
            {
                Source::Flow(Flow::MathHandle(id, post)).into()
            }
            // Text alone holds what is written to it, shown simplified,
            // as a simplified math of text alone does (#4325).
            Source::Flow(Flow::Math(id))
                if post != Post::None && !ctx.expr_is_numeric(id) && ctx.expr_reads_nothing(id) =>
            {
                // Saved and shared by the entry's place (#4325).
                let held = wiring.hidden_wire(Wire::given_as(
                    GivenId::Children(k as u32),
                    Source::Flow(Flow::MathHandle(id, Post::None)),
                ));
                Wire::computed(OpSpec::Sym(SymKind::Normalize { post }), vec![held])
            }
            Source::Flow(Flow::Math(id)) if post != Post::None && !ctx.expr_is_numeric(id) => {
                Source::Flow(Flow::MathHandle(id, post)).into()
            }
            Source::Flow(Flow::Math(id)) => entry_as(&mut wiring, id, post),
            // A constant written as more than a number, `6/4`, is the math
            // it writes (math.content), which holds what is written to it.
            Source::Leaf(_)
                if post == Post::None
                    && !ctx.source_text(&Source::math(id)).is_some_and(|t| {
                        t.trim().parse::<f64>().is_ok()
                            || crate::compile::ir::expr::number_as_math(t.trim()).is_some()
                    }) =>
            {
                Wire::given_as(
                    GivenId::Children(k as u32),
                    Source::Flow(Flow::WrittenEntry(id)),
                )
            }
            planned => ctx.exact_entry(planned, id).into(),
        });
    }
    wiring.set_sequence("entries", cells);
    let mut ports = wiring.sequence_ports("entries");
    for ((port, form), reread) in ports.iter_mut().zip(forms).zip(reread) {
        if reread {
            *port = normalized_number(&mut wiring, *port, post);
        }
        let Some(form) = form else { continue };
        // A chain's text beside its entry; a named math's says both.
        let form = match form {
            Source::Flow(Flow::SymExpr(..)) => {
                let written = wiring.hidden(form);
                let as_written = OpSpec::Sym(SymKind::NumberAsWritten { symbolic: false });
                Source::computed(as_written, vec![*port, written, written])
            }
            named => named,
        };
        *port = wiring.hidden(form);
    }
    let at = Props::PORTS;
    wiring.set_planned(Planned {
        assumptions: Wire::absent(),
        functionSymbols: Wire::absent(),
        expr: Wire::computed(OpSpec::Sym(SymKind::Tuple { n: n8, kinds: 0 }), ports),
        value: Source::value_of(at.expr, at.expr).into(),
        // It shows its `expr`, the tuple.
        written: Wire::absent(),
    });
    Ok(wiring)
}

/// A math of lists and values in brackets, `($l, x)` (LISTS-2.9): a list
/// whose entries the DoenetML fixes is each of them, any other the list its
/// value is, whose items join there; a value written there is held as its
/// own, so what is entered in its place stays as the lists change
/// (INTERACTION-1.3). What the brackets make of them
/// ([`SymKind::Bracketed`]) writes each where it stands.
fn with_bracket_parts(
    ctx: &mut PlanCtx<'_, '_>,
    ty: ComponentType,
    brackets: crate::sym::Brackets,
    parts: Vec<BracketPart>,
    post: Post,
) -> Result<ElemWiring> {
    /// The inputs one operator takes: a bit of `lists` each.
    const MOST: usize = 64;
    let mut wiring = ElemWiring::with_list(ty, 0);
    let mut cells = Vec::with_capacity(parts.len());
    let mut lists = 0u64;
    let count = parts.len();
    for (k, part) in parts.into_iter().enumerate() {
        let left = count - k - 1;
        match part {
            BracketPart::Value(id) => {
                let wire = match ctx.plan_expr(id) {
                    // A value named: its number, or its expression where it
                    // is symbolic.
                    Source::Flow(Flow::Alias(_)) => Source::Flow(Flow::MathEntry(id)).into(),
                    Source::Flow(Flow::Math(id)) if ctx.expr_reads_nothing(id) => Wire::given_as(
                        GivenId::Children(k as u32),
                        Source::Flow(Flow::MathHandle(id, Post::None)),
                    ),
                    Source::Flow(Flow::Math(id)) => Source::Flow(Flow::MathEntry(id)).into(),
                    planned => planned.into(),
                };
                cells.push(wiring.hidden_wire(wire));
            }
            BracketPart::List(p, id) => {
                // A list too long to take entry by entry: its value.
                let entries = ctx
                    .reference_entries(p)
                    .filter(|entries| cells.len() + entries.len() + left <= MOST);
                match entries {
                    Some(entries) => {
                        cells.extend(super::list::entry_ports(ctx, &mut wiring, &entries)?)
                    }
                    None => {
                        if cells.len() >= MOST {
                            return Err(Error::Unsupported(
                                "a list past the 64th entry of a math in brackets".into(),
                            ));
                        }
                        lists |= 1 << cells.len();
                        cells.push(wiring.hidden(Source::Flow(Flow::MathHandle(id, Post::None))));
                    }
                }
            }
        }
    }
    if cells.len() > MOST {
        return Err(Error::Unsupported(
            "a math in brackets of more than 64 entries".into(),
        ));
    }
    let n = cells.len() as u8;
    let made = Wire::computed(
        OpSpec::Sym(SymKind::Bracketed {
            n,
            lists,
            kinds: 0,
            brackets,
        }),
        cells,
    );
    let expr = if post == Post::None {
        made
    } else {
        let made = wiring.hidden_wire(made);
        Wire::computed(OpSpec::Sym(SymKind::Normalize { post }), vec![made])
    };
    let at = Props::PORTS;
    wiring.set_planned(Planned {
        assumptions: Wire::absent(),
        functionSymbols: Wire::absent(),
        expr,
        value: Source::value_of(at.expr, at.expr).into(),
        written: Wire::absent(),
    });
    Ok(wiring)
}

/// Plans a `<math>`: a tuple holding its entries ([`with_entry_cells`]),
/// or a math cell, simplified or expanded as its attributes say.
/// A `<coords>` ([`MathKind::Coords`]) is planned as a math whose tuples
/// are vectors.
fn plan(ctx: &mut PlanCtx<'_, '_>, &kind: &MathKind) -> Result<ElemWiring> {
    let ty = ctx.component_type();
    let coords = kind == MathKind::Coords;
    // A renderMode that is no mode is an error at it, and the math is
    // typeset as if it were not written (math.render-mode,
    // DIAGNOSTICS-2.8).
    let attrs = Attrs::of(ctx.record());
    let expand = written_flag(&attrs.expand);
    // Read as the document runs where a write may change it
    // (`target="$m.expand"`, #4554): what it holds, as written to start.
    let live_expand = live_flag(ctx, &attrs.expand).or_else(|| {
        (!coords && ctx.writes_prop("expand")).then(|| Source::own(Props::PORTS.expand))
    });
    if let Some(OrRef::Ref(p)) = attrs.renderMode {
        told_word(ctx, "renderMode", p, &["inline", "display"]);
    }
    if let Some(OrRef::Literal(mode)) = &attrs.renderMode
        && !matches!(
            mode.trim().to_ascii_lowercase().as_str(),
            "inline" | "display"
        )
    {
        ctx.error_not_boxing(&Error::BadKeyword {
            attr: "renderMode".into(),
            text: mode.trim().into(),
            allowed: "inline, display".into(),
        });
    }
    // A keyword simplify does not take is an error at it, and the math is
    // made as if simplify were not written (DIAGNOSTICS-2.8).
    let simplify = match level_post(written_simplify(&attrs), expand) {
        Ok(_) => written_simplify(&attrs),
        Err(error) => {
            ctx.error_not_boxing(&error);
            None
        }
    };
    // With `expand` read from a value, both are done below, as it says.
    let post = match live_expand {
        Some(_) => Post::None,
        None => level_post(simplify, expand)?,
    };
    let mut wiring = planned_math(ctx, ty, coords, &attrs, post)?;
    // Held as state, which a write may set, as `simplify`'s text is. One
    // made from another with none written has what that one says.
    if matches!(&live_expand, Some(Source::Flow(Flow::Alias(Arg::Own(_)))))
        && (ctx.written_attr_source("expand").is_some() || ctx.extended_value().is_none())
    {
        let held = Source::given(f64::from(u8::from(expand)));
        wiring.replace(Props::PORTS.expand, held);
    }
    // A `simplify` that is a reference: the expression as written,
    // simplified as the text it names says as the document runs.
    // A copy of a math's value with content of its own and no simplify
    // written: its content simplified as the math's is, its simplify's
    // referent kept (COPIES-1.6).
    let copied_level = if attrs.simplify.is_none()
        && attrs.children.as_ref().is_some_and(|c| !c.is_empty())
        && ctx.extended_value().is_some_and(|(_, _, of)| of == ty)
        && ctx.extend_attr_written("simplify")
    {
        // Written as a literal there, read here; else what it names.
        match ctx.extend_attr_text("simplify") {
            Some(text) => Some(Source::Leaf(Leaf::GivenText(Some(ctx.intern(&text))))),
            None => ctx.extend_prop("simplify").map(Source::reference),
        }
    } else {
        None
    };
    let level_of = match (&attrs.simplify, copied_level) {
        (Some(OrRef::Ref(p)), _) => Some(Err(*p)),
        (_, Some(level)) => Some(Ok(level)),
        // A write may change it too, as `expand`.
        _ if !coords && ctx.writes_prop("simplify") => Some(Ok(Source::own(Props::PORTS.simplify))),
        _ if live_expand.is_some() => {
            let level = ctx.intern(simplify.unwrap_or("none"));
            Some(Ok(Source::Leaf(Leaf::GivenText(Some(level)))))
        }
        _ => None,
    };
    if let Some(level_of) = level_of {
        let at = Props::PORTS;
        // One number holds itself, and only what it shows is made by the
        // level.
        let mut port = at.expr;
        let mut made = wiring.take(at.expr);
        if let Source::Flow(Flow::MathHandle(id, _)) = made
            && is_literal(ctx, id)
        {
            port = at.written;
            wiring.replace(at.expr, made);
            made = Source::own(literal_held(&mut wiring));
        }
        let made = match made {
            // An expression even where it computes a number: how far it is
            // simplified shows (`$k+1`, #5710).
            Source::Flow(Flow::MathHandle(id, post)) => {
                // One that reads nothing is the author's value, held as
                // state.
                let made = match ctx.expr_reads_nothing(id) {
                    true => Source::math_handle(id, post),
                    false => Source::sym_expr(id, written_through(ctx, id, post)),
                };
                wiring.hidden_wire(Wire::given_as(GivenId::Children(0), made))
            }
            made => wiring.hidden(made),
        };
        let own_level =
            matches!(&level_of, Ok(Source::Flow(Flow::Alias(Arg::Own(p)))) if *p == at.simplify);
        let level = match level_of {
            // One that names nothing is the missing text, a text as the
            // level is (#5398's screening found it held as a number).
            Err(p) if ctx.is_nothing(p) => Source::Leaf(Leaf::missing_text()),
            Err(p) => word_of(ctx, &mut wiring, "simplify", p, SIMPLIFY),
            Ok(level) => level,
        };
        let level = wiring.hidden(level);
        // Read back as the text it names, unless it is what it holds.
        if !own_level {
            wiring.replace(at.simplify, Source::own(level));
        }
        let assumed = match &attrs.assumptions {
            Some(nodes) => Some(assumed(ctx, &mut wiring, nodes)?),
            None => None,
        };
        let expr = match live_expand {
            // Expanded while the value `expand` names is true (#5710).
            Some(on) => {
                let on = wiring.hidden(on);
                let pick = wiring.hidden(Source::computed_k(OpSpec::Add, on, 1.0));
                let sides = [false, true].map(|expand| {
                    let side = leveled(ctx, &mut wiring, made, level, expand, assumed);
                    wiring.hidden(side)
                });
                let choose = OpSpec::Vec(crate::program::VecOp::Choose { n: 2 });
                Source::computed(choose, vec![pick, sides[0], sides[1]])
            }
            None => leveled(ctx, &mut wiring, made, level, expand, assumed),
        };
        wiring.replace(port, expr);
    }
    if ctx.reads_prop("assumptions") {
        let assumed = match &attrs.assumptions {
            Some(nodes) => Source::sym_expr(
                crate::components::operators::over_math::attr_math(ctx, nodes)?,
                Post::None,
            ),
            None => Source::constant(crate::program::MISSING),
        };
        wiring.set_planned([(Props::PORTS.assumptions, Wire::from(assumed))]);
    }
    if ctx.reads_prop("functionSymbols") {
        let written = ctx
            .written_attr_text("functionSymbols")
            .map(|s| crate::components::derived::words_shown(&s));
        let id = ctx.intern(written.as_deref().unwrap_or("f, g"));
        wiring.set_planned([(
            Props::PORTS.functionSymbols,
            Wire::from(Source::Leaf(Leaf::GivenText(Some(id)))),
        )]);
    }
    Ok(wiring)
}

/// Its expression and value, as written and as `simplify`, `expand`,
/// `createVectors`, `createIntervals`, `assumptions` and `valueOnBlank`
/// make them.
fn planned_math(
    ctx: &mut PlanCtx<'_, '_>,
    ty: ComponentType,
    coords: bool,
    attrs: &Attrs,
    post: Post,
) -> Result<ElemWiring> {
    Ok(match ctx.parsed_math()? {
        ParsedMath::Entries(entries) => with_entry_cells(ctx, ty, entries, post)?,
        ParsedMath::Held(id, entries) => {
            let mut wiring = one_expression(ctx, ty, coords, attrs, post, id, entries.len())?;
            read_entries(ctx, &mut wiring, &entries);
            wiring
        }
        ParsedMath::Bracketed(brackets, parts) => {
            with_bracket_parts(ctx, ty, brackets, parts, post)?
        }
        ParsedMath::Expr(id) => one_expression(ctx, ty, coords, attrs, post, id, 0)?,
    })
}

/// Read in `wiring`, a math's of one expression written as a tuple of
/// `entries`, each of them: a number where it is one, else a math. What is
/// written to an entry is written in the expression, which may be given any
/// value (#3480).
fn read_entries(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, entries: &[ExprId]) {
    let cells = (entries.iter().enumerate())
        .map(|(i, &id)| {
            let k = wiring.hidden(Source::constant(i as f64 + 1.0));
            let entry = Source::computed(OpSpec::Sym(SymKind::Entry), vec![Props::PORTS.expr, k]);
            match ctx.plan_expr(id) {
                Source::Flow(Flow::Math(id)) if !ctx.expr_is_numeric(id) => entry.into(),
                _ => {
                    let entry = wiring.hidden(entry);
                    Wire::computed(OpSpec::Sym(SymKind::EntryNumber), vec![entry])
                }
            }
        })
        .collect();
    wiring.set_sequence("entries", cells);
}

/// [`planned_math`] of a math that is one expression, `id`, with ports for
/// `n` entries.
fn one_expression(
    ctx: &mut PlanCtx<'_, '_>,
    ty: ComponentType,
    coords: bool,
    attrs: &Attrs,
    post: Post,
    id: ExprId,
    n: usize,
) -> Result<ElemWiring> {
    ctx.blank_valueless_leaf(id);
    // Tuples made vectors and pairs made intervals before the rest
    // (ADR 0041, decision 8).
    let shapes = (attrs.createVectors || coords, attrs.createIntervals);
    let full = matches!(
        written_simplify(attrs).and_then(crate::program::simplify_level),
        Some(crate::program::Simplify::Full)
    );
    let literal = is_literal(ctx, id);
    let mut wiring = match &attrs.assumptions {
        Some(nodes) if full && !literal => {
            assuming(ctx, ty, id, nodes, written_flag(&attrs.expand), shapes, n)?
        }
        _ => wiring_of_entries(ty, id, post.with_shapes(shapes.0, shapes.1), n),
    };
    // Text alone that is no number as written (`2+3`, ADR 0043),
    // simplified or expanded: its state holds
    // what is written to it, and its expression is that simplified,
    // so a value written (`x + x` by an `<updateValue>`) shows
    // simplified, `2 x`, as the current core's (#4325).
    let whole = post.with_shapes(shapes.0, shapes.1);
    let reread = whole != Post::None
        && !(coords && post == Post::None && !attrs.createIntervals)
        && (attrs.assumptions.is_none() || literal)
        && ctx.expr_reads_nothing(id);
    // One number, simplified or expanded: its state is the number,
    // which may be written a math that is none (ADR 0139), and what
    // it shows is that simplified.
    if reread && literal {
        let shown = literal_held(&mut wiring);
        let made = match &attrs.assumptions {
            Some(nodes) if full => {
                let expand = written_flag(&attrs.expand);
                let given = vec![shown, assumed(ctx, &mut wiring, nodes)?];
                Source::computed(OpSpec::Sym(SymKind::SimplifyAssuming { expand }), given)
            }
            _ => Source::computed(OpSpec::Sym(SymKind::Normalize { post: whole }), vec![shown]),
        };
        wiring.replace(Props::PORTS.written, made);
    }
    if reread && !literal {
        // Saved and shared as what the children give (#4325).
        let held = wiring.hidden_wire(Wire::given_as(
            GivenId::Children(0),
            Source::Flow(Flow::MathHandle(id, Post::None)),
        ));
        wiring.set_planned([(
            Props::PORTS.expr,
            Wire::computed(OpSpec::Sym(SymKind::Normalize { post: whole }), vec![held]),
        )]);
    }
    // A literal number is one as it stands, though the build lowers
    // it to a number with no expression (#3646).
    if ctx
        .source_text(&Source::math(id))
        .is_some_and(|t| t.trim().parse::<f64>().is_ok())
    {
        wiring.set_planned([(Props::PORTS.isNumber, Wire::constant(1.0))]);
    }
    match &attrs.valueOnBlank {
        Some(nodes) => on_blank(ctx, wiring, id, nodes),
        None => Ok(wiring),
    }
}

/// `post`, of math `id` held under what simplifies it: what is written to
/// one value's reference goes through to the value, as it does under a
/// `simplify` of its own ([`Post::writes_through`]).
fn written_through(ctx: &PlanCtx<'_, '_>, id: ExprId, post: Post) -> Post {
    match post {
        Post::None if ctx.is_one_value(id) => Post::Shapes {
            vectors: false,
            intervals: false,
            simplify: false,
            expand: false,
        },
        post => post,
    }
}

/// Whether math text `id` is one number as written, whose math has no
/// expression: its state is the number (#3646).
fn is_literal(ctx: &PlanCtx<'_, '_>, id: ExprId) -> bool {
    ctx.source_text(&Source::math(id)).is_some_and(|t| {
        crate::compile::ir::expr::number_as_math(t.trim()).is_some_and(f64::is_finite)
    })
}

/// What a math written as one number holds, as a math: the number, or the
/// math written in its place (ADR 0139). What it shows, `written`, is to
/// be made of it.
fn literal_held(wiring: &mut ElemWiring) -> Port {
    let form = wiring.take(Props::PORTS.written);
    let form = wiring.hidden(form);
    wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::NumberAsWritten { symbolic: true }),
        vec![Props::PORTS.value, form, form],
    ))
}

/// Whether a `<number>`, node `n` of `d`, leaves out its child `c`: a
/// point or a vector, which is several numbers and none of what it takes
/// (DIAGNOSTICS-2.1, #3163). A copy of a number, a text or a point leaves
/// out the same way what it doesn't take, where an extend is an error
/// (COPIES-1.10, #4968): a circle or a label in a number, a label in a
/// text, a circle in a point.
pub(crate) fn left_out_of_number(
    d: &crate::dast::Dast,
    n: crate::dast::NodeId,
    c: crate::dast::NodeId,
) -> bool {
    use crate::dast::NodeKind::Element;
    if d.kind(n) != Element {
        return false;
    }
    let copied = d.copy_kind(n).is_some_and(|k| k.unlinked());
    // A reference to a label, by reference as written (`$lab`): in a copy
    // of a text likewise.
    if d.is_macro(c) {
        return copied && d.str(n) == "text" && left_out_tag(d, c) == Some("label");
    }
    if d.kind(c) != Element {
        return false;
    }
    match (d.str(n), d.str(c)) {
        ("number", "point" | "vector") => true,
        ("number", "circle" | "label") | ("text", "label") | ("point", "circle") => copied,
        _ => false,
    }
}

#[cfg(all(test, feature = "testing"))]
#[path = "math.spec.rs"]
mod spec;

#[cfg(test)]
#[path = "coords.spec.rs"]
mod coords_spec;

/// The tag of what child `c` of `d` stands for, where a copy leaves it out
/// ([`left_out_of_number`]): an element's own; a reference's, of a name
/// alone that one element has, a `<label>`.
pub(crate) fn left_out_tag(d: &crate::dast::Dast, c: crate::dast::NodeId) -> Option<&str> {
    use crate::dast::{NodeId, NodeKind};
    if !d.is_macro(c) {
        return (d.kind(c) == NodeKind::Element).then(|| d.str(c));
    }
    let &[name] = d.macro_path(c) else {
        return None;
    };
    if d.macro_has_index(c) {
        return None;
    }
    let name = d.strings.get(name);
    let named = |s: NodeId| {
        d.kind(s) == NodeKind::Element
            && d.attr_peek(s, "name").is_some_and(|a| {
                matches!(d.attr_children(a), &[t]
                    if d.kind(t) == NodeKind::Text && d.str(t).trim() == name)
            })
    };
    let mut found = NodeId::below(d.len()).filter(|&s| named(s));
    match (found.next(), found.next()) {
        (Some(s), None) if d.str(s) == "label" && d.copy_kind(s).is_none() => Some("label"),
        _ => None,
    }
}
