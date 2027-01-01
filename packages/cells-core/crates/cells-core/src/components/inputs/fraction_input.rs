//! `<fractionInput>`: a numerator and a denominator, each a math input the
//! fraction input owns (ADR 0045), and the fraction they make.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::dast::StrId;
use crate::document::NO_EDIT;
use crate::error::{Error, Result};
use crate::program::{Post, SymKind, VecOp};

component! {
    /// `<fractionInput>`: two owned math inputs, the numerator and the
    /// denominator, which a student types into; `numerator` and
    /// `denominator` are their expressions, and `expr` the fraction
    /// `numerator / denominator` they make, a math cell, which `value`
    /// evaluates. `prefillNumerator` and `prefillDenominator` are each
    /// box's first expression. It is an answer's input (its `expr`) and
    /// reads as a `<math>` of its fraction, blank while both boxes are.
    /// Bound to a value (a `$ref` child, else `bindValueTo`), each box is
    /// that value's numerator or denominator, which typing writes back,
    /// and `expr` the value as a fraction. A value that is a number (a
    /// numeric `<math>`) shows over 1, and typing into a box makes it a
    /// fraction, `6/1` (#5246).
    tags: ["fractionInput"],
    flags: [copyable, worked],
    reads_as: Math,
    response: Math(expr),
    text: Math(expr, value),
    needs: Label,
    default_prop: value,
    props {
        // Shown or not, a display setting (ADR 0071).
        hide: display,
        value: by_planner { expr_of: expr },
        expr: by_planner { expr_of: expr },
        numerator: by_planner { expr_of: numerator },
        denominator: by_planner { expr_of: denominator },
        // Each box's prefill, as written (`$fi.prefillNumerator`): planned
        // where a document reads it, else not (as `<mathInput>`'s prefill).
        prefillNumerator: by_planner { expr_of: prefillNumerator, derived },
        prefillDenominator: by_planner { expr_of: prefillDenominator, derived },
        // Whether a student changed it: the bridge writes 1 with a
        // student's write (ADR 0094).
        valueChanged: by_planner { interactive, boolean },
        // Whether a student changed or typed in it (INTERACTION-1.8,
        // #5820); `boxTyped`, whether they typed in a box.
        immediateValueChanged: by_planner { boolean },
        boxTyped: by_planner { private, written_by_action, boolean },
        immediateValue: by_planner { expr_of: immediateValue },
        // The least width of each box, a size
        // (`super::min_component_width`).
        minComponentWidth: by_planner { text, rendered },
        // Attributes read back as the current core shows them (ADR 0124).
        labelPosition: choice(crate::components::INPUT_LABEL_POSITIONS) { rendered },
        // Its label as text (INHERITANCE-1.9; `plan_label`).
        label: display { text },
        labelIsName: echo("false"),
        // Whether the reader's focus is in it: written by its
        // `focusChanged`, never saved (`Document::save_state`).
        focused: by_planner { written_by_action, boolean },
        format: echo_choice(&["text", "latex"]),
        splitSymbols: echo("true"),
        parseScientificNotation: echo("false"),
        unionFromU: echo("false"),
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        // Its value as text, its numbers shown as its display settings
        // say, as a math input's (`text`).
        text: computed(
            OpSpec::Sym(SymKind::MathText { latex: false, number: false, rounded: false, plain: false }),
            [expr, value, displayDigits, displayDecimals, displaySmallAsZero, padZeros,
                avoidScientificNotation]
        ) { text, derived },
    }
    alternate_names {
    }
    attributes {
        prefillNumerator: Content,
        prefillDenominator: Content,
        bindValueTo: Ref,
        minComponentWidth: Content,
        // A `U` standing apart in what is typed into a box read as a
        // union, as a math input reads it (`Document::parse_math_latex_for`).
        unionFromU: Bool(false),
        // How its boxes and its prefills read math (`boxes_reading`).
        format: Text,
        splitSymbols: Bool(true),
        functionSymbols: Text,
        parseScientificNotation: Bool(false),
    }
    actions { focusChanged: crate::components::inputs::focus_changed [Edit] }
    params { VALUE_CHANGED, BOX_TYPED, FOCUSED }
    inner {
        numerator: FractionInputPart,
        denominator: FractionInputPart,
    }
    children: Value,
    planner: Plan(plan),
}

/// `_fractionInputComponent`: one box of a fraction input, which the
/// parser's normalizer writes as the fraction input's child (`part` names
/// which). An unbound math input its fraction input plans: `expr` is an
/// essential math cell a student types into, `value` evaluates it.
pub(crate) mod part {
    use crate::components::define::*;

    component! {
        /// A box of a `<fractionInput>`, its numerator or its denominator:
        /// a math input, planned with its fraction input.
        tags: ["_fractionInputComponent"],
        flags: [owned, worked, seeded_with_owner],
        props {
            value: by_planner { interactive, rendered, expr_of: expr },
            expr: by_planner { interactive, rendered, expr_of: expr },
            // What is typed in it and not entered, as a math input's
            // (`super::super::update_box_edit`, #5820): the value being
            // typed, and, state of the reader's, the expression typed,
            // what it was typed over and its LaTeX as typed.
            immediateValue: by_planner { rendered, expr_of: immediateValue },
            immediateEdit: by_planner { private, written_by_action, expr_of: immediateEdit },
            immediateBase: by_planner { private, written_by_action },
            typedLatex: by_planner { private, text, written_by_action },
        }
        actions {
            updateImmediateValue: crate::components::inputs::update_box_edit [Edit],
            updateValue: crate::components::inputs::enter_box_edit,
        }
        params { ENTERED, IMMEDIATE_EDIT, IMMEDIATE_BASE, TYPED_LATEX }
        owner: FractionInput,
    }
}

/// Each owned box an unbound math input holding its prefill, and the
/// fraction input's props read from theirs. Bound (a `$ref` child, else
/// `bindValueTo`) to a value, each box is that value's numerator or
/// denominator ([`bound_box`]), and its fraction the value as a fraction.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let bound = match (&attrs.children.value, attrs.bindValueTo.as_ref()) {
        _ if attrs.children.element.is_some() => None,
        (ChildValue::Reference(p), _) | (ChildValue::Blank, Some(p)) => Some(*p),
        (ChildValue::Blank, None) => None,
        _ => None,
    };
    if bound.is_none() && !matches!(attrs.children.value, ChildValue::Blank) {
        return Err(Error::Unsupported(
            "a <fractionInput> whose content is other than one reference".into(),
        ));
    }
    let opts = super::boxes_reading(
        attrs.format.as_deref(),
        attrs.splitSymbols,
        attrs.functionSymbols.as_deref(),
        attrs.parseScientificNotation,
    );
    let (num_prefill, den_prefill) = (
        box_prefill(
            ctx,
            "prefillNumerator",
            attrs.prefillNumerator.as_ref(),
            &opts,
        )?,
        box_prefill(
            ctx,
            "prefillDenominator",
            attrs.prefillDenominator.as_ref(),
            &opts,
        )?,
    );
    // A prefill a document reads, as written; none read, none planned.
    let read_prefill = |name: &str, a, prefill: &Prefill| {
        if !crate::compile::name_read(name) {
            return Wire::absent();
        }
        match prefill {
            Prefill::Written(tree) => Wire::given_math(GivenId::Attr(a, 0), tree.clone()),
            Prefill::Followed(id) => Source::sym_expr(*id, Post::None).into(),
        }
    };
    let prefill_numerator = read_prefill("prefillNumerator", attr::prefillNumerator, &num_prefill);
    let prefill_denominator =
        read_prefill("prefillDenominator", attr::prefillDenominator, &den_prefill);
    let at = part::Props::PORTS;
    let (num, den) = (ctx.inner(0)?, ctx.inner(1)?);
    let empty = ctx.intern("");
    let ports = Props::PORTS;
    let mut wiring = ElemWiring::of(ComponentType::FractionInput);
    // An extend's boxes are its source's (REFERENCES-1.3): what is entered
    // in one, and what is being typed in it, is in the other's.
    let shared = match bound {
        Some(p) => ctx.boxes_extended(p, at.typedLatex.index() + 1),
        None => None,
    };
    let expr = match bound {
        Some(_) if let Some([n, d]) = shared.as_deref() => {
            ctx.plan_inner(num, shared_box(n))?;
            ctx.plan_inner(den, shared_box(d))?;
            fraction_of(&mut wiring, num, den, at.expr)
        }
        // A `<math>` lowered to numbers (`<math>5</math>`): read as math,
        // which a box's change writes as a fraction, `6/1` (ADR 0139,
        // fractionInput.bound, #5246); the fraction its boxes'.
        Some(p) if let Some(math) = ctx.lowered_math(p) => {
            ctx.plan_inner(num, bound_box(math.clone(), false, false, empty))?;
            ctx.plan_inner(den, bound_box(math, false, true, empty))?;
            fraction_of(&mut wiring, num, den, at.expr)
        }
        // A number (`<number>5</number>`): read as math, which a box's
        // change writes as the number the fraction is, `6` or `2.5`, as
        // on the JavaScript core; one that is no number is dropped.
        Some(p) if ctx.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Number) => {
            ctx.plan_inner(num, bound_box(Source::reference(p), true, false, empty))?;
            ctx.plan_inner(den, bound_box(Source::reference(p), true, true, empty))?;
            fraction_of(&mut wiring, num, den, at.expr)
        }
        Some(p) => {
            let id = ctx
                .operand_expr(&Source::reference(p))
                .expect("a reference has an expression");
            ctx.plan_inner(
                num,
                bound_box(Source::sym_expr(id, Post::None), false, false, empty),
            )?;
            ctx.plan_inner(
                den,
                bound_box(Source::sym_expr(id, Post::None), false, true, empty),
            )?;
            fraction_of(&mut wiring, num, den, at.expr)
        }
        None => {
            ctx.plan_inner(num, owned_box(num_prefill, empty)?)?;
            ctx.plan_inner(den, owned_box(den_prefill, empty)?)?;
            fraction_of(&mut wiring, num, den, at.expr)
        }
    };
    let min_width = super::min_component_width(ctx, &mut wiring, attrs.minComponentWidth.as_ref())?;
    super::Defaults::of(ctx).plan(&mut wiring, ports.displayDigits, ports.displaySmallAsZero);
    // The fraction with what is being typed in a box (#5820).
    let immediate = fraction_of(&mut wiring, num, den, at.immediateValue);
    let touched = super::changed_or_typed(&mut wiring, ports.valueChanged, ports.boxTyped);
    // So is whether a reader changed it, or typed in it.
    let state = |of: Port, own| match bound {
        Some(p) if shared.is_some() => Source::port_of(p, of.index()).into(),
        _ => Wire::param(own, 0.0),
    };
    wiring.set_planned(Planned {
        valueChanged: state(ports.valueChanged, param::VALUE_CHANGED),
        immediateValueChanged: touched,
        boxTyped: state(ports.boxTyped, param::BOX_TYPED),
        immediateValue: immediate.into(),
        focused: Wire::param(param::FOCUSED, 0.0),
        value: Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![ports.expr]).into(),
        expr: expr.into(),
        numerator: num.port(at.expr).into(),
        denominator: den.port(at.expr).into(),
        prefillNumerator: prefill_numerator,
        prefillDenominator: prefill_denominator,
        minComponentWidth: min_width,
    });
    Ok(wiring)
}

/// The fraction a fraction input's boxes `num` and `den` make, whose
/// change writes each (`SymKind::FractionOf`, #4905): port `of` of each.
fn fraction_of(wiring: &mut ElemWiring, num: Inner, den: Inner, of: Port) -> Source {
    let (n, d) = (
        wiring.hidden_wire(num.port(of).into()),
        wiring.hidden_wire(den.port(of).into()),
    );
    Source::computed(OpSpec::Sym(SymKind::FractionOf), vec![n, d])
}

/// A box of a bound fraction input: the numerator (or, with `den`, the
/// denominator) of the math `bound` reads, as the current core splits it
/// (`SymKind::FractionPart`); typing into it writes the value with that
/// part replaced. With `number`, `bound` is a number, read as math whose
/// change writes the number it evaluates to.
fn bound_box(bound: Source, number: bool, den: bool, empty: StrId) -> ElemWiring {
    let at = part::Props::PORTS;
    let mut wiring = ElemWiring::of(ComponentType::FractionInputPart);
    let mut bound = wiring.hidden(bound);
    if number {
        bound = wiring.hidden(Source::computed(
            OpSpec::Sym(SymKind::NumberAsMath {
                writes: true,
                symbolic: false,
            }),
            vec![bound],
        ));
    }
    let immediate = box_immediate(&mut wiring);
    wiring.set_public(part::Props {
        value: Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![at.expr]).into(),
        expr: Source::computed(OpSpec::Sym(SymKind::FractionPart { den }), vec![bound]).into(),
        immediateValue: immediate,
        immediateEdit: Wire::given_math(GivenId::Param(part::param::IMMEDIATE_EDIT), None),
        immediateBase: Wire::param(part::param::IMMEDIATE_BASE, NO_EDIT),
        typedLatex: Wire::given_text(GivenId::Param(part::param::TYPED_LATEX), empty),
    });
    wiring
}

/// A box of an extend: every port of it its source's box's, `ports`.
fn shared_box(ports: &[Source]) -> ElemWiring {
    let mut wiring = ElemWiring::of(ComponentType::FractionInputPart);
    wiring.set_public_sources(ports.iter().cloned());
    wiring
}

/// What a box starts as.
enum Prefill {
    /// Literal math, parsed: None where none is written or it is blank.
    Written(Option<crate::sym::Tree<RefId>>),
    /// Math with references in it, followed until the reader enters a
    /// value in the box (ADR 0012, amended; INTERACTION-1.2, #3649).
    Followed(ExprId),
}

/// A box's prefill, the attribute `name`, read as `opts` say.
fn box_prefill(
    ctx: &mut PlanCtx<'_, '_>,
    name: &str,
    prefill: Option<&ValueChildren>,
    opts: &crate::sym::ParseOpts,
) -> Result<Prefill> {
    let text = match prefill {
        None => "",
        Some(v) => match &v.value {
            ChildValue::Blank => "",
            ChildValue::Text { text, .. } => text.trim(),
            ChildValue::Reference(p) => {
                return Ok(Prefill::Followed(
                    ctx.operand_expr(&Source::reference(*p))
                        .expect("a reference has an expression"),
                ));
            }
            ChildValue::Math => {
                return ctx
                    .math_read_with(&v.nodes, opts.clone())
                    .map(Prefill::Followed);
            }
        },
    };
    if text.is_empty() {
        return Ok(Prefill::Written(None));
    }
    let read = super::literal_math(text, opts)
        .map(Some)
        .map_err(|reason| Error::BadMath {
            text: text.into(),
            reason,
        });
    super::blank_on_bad_math(ctx, name, opts, read, None).map(Prefill::Written)
}

/// An owned box: an unbound math input whose expression starts as its
/// prefill, or follows it until an entry, and whose value evaluates it.
fn owned_box(prefill: Prefill, empty: StrId) -> Result<ElemWiring> {
    let at = part::Props::PORTS;
    let mut wiring = ElemWiring::of(ComponentType::FractionInputPart);
    let expr = match prefill {
        Prefill::Written(tree) => Source::Leaf(Leaf::given_math(tree)),
        Prefill::Followed(id) => {
            let entered = wiring.param(part::param::ENTERED, 0.0);
            let prefill = wiring.hidden(Source::sym_expr(id, Post::None));
            let held = wiring.hidden_wire(Wire::given_math(GivenId::Children(0), None));
            Source::vector(VecOp::Follow, vec![entered, prefill, held])
        }
    };
    let immediate = box_immediate(&mut wiring);
    wiring.set_public(part::Props {
        value: Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![at.expr]).into(),
        expr: expr.into(),
        immediateValue: immediate,
        immediateEdit: Wire::given_math(GivenId::Param(part::param::IMMEDIATE_EDIT), None),
        immediateBase: Wire::param(part::param::IMMEDIATE_BASE, NO_EDIT),
        typedLatex: Wire::given_text(GivenId::Param(part::param::TYPED_LATEX), empty),
    });
    Ok(wiring)
}

/// What is being typed in a box, while it is typed over its expression,
/// else that expression (#5820).
fn box_immediate(wiring: &mut ElemWiring) -> Wire {
    let at = part::Props::PORTS;
    let over = wiring.hidden(Source::computed(
        OpSpec::Same,
        vec![at.immediateBase, at.expr],
    ));
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, over, 1.0));
    Source::vector(
        VecOp::Choose { n: 2 },
        vec![pick, at.expr, at.immediateEdit],
    )
    .into()
}

#[cfg(all(test, feature = "testing"))]
#[path = "fraction_input.spec.rs"]
mod spec;
