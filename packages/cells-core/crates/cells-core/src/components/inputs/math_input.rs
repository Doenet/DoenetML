//! `<mathInput>`: its definition and its planner.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::Role;
use crate::components::define::*;
use crate::document::{ActionView, NO_EDIT};
use crate::error::{Error, Result};
use crate::program::{Post, SymKind, VecOp};
use crate::tick::Request;

component! {
    /// `<mathInput>`: bound to another cell by a child reference or
    /// `bindValueTo`, it is a numeric input (`expr` NaN). Unbound, its `expr`
    /// is an essential math cell (typing writes a parsed handle) and `value`
    /// evaluates it; a request on `value` writes a constant expression.
    /// `immediateValue` is the expression being typed
    /// (`updateImmediateValue`, which the bridge sends for the renderer's
    /// `updateRawValue`) while `expr` is still the one it was typed over,
    /// else `expr`; `updateValue` enters it, as a text input's does
    /// (SAVING-2.4).
    tags: ["mathInput"],
    flags: [copyable, worked],
    reads_as: Math,
    roles: [ImplicitInput],
    response: Math(expr),
    text: Math(expr, value),
    needs: Label,
    extend_value: Scalar(value),
    default_prop: value,
    props {
        // Shown or not, a display setting (ADR 0071).
        hide: display,
        // A mathInput's value is bound by a child reference or `bindValueTo`,
        // else it is the `prefill` (the builder reads it). `plan` sets `expr`
        // from what `value` turned out to be.
        // Typing requests `expr`, or `value` when the input is bound to a
        // number.
        value: children {
            attribute: prefill, bind: bindValueTo, interactive, rendered, infinite, expr_of: expr
        },
        expr: by_planner { interactive, rendered, expr_of: expr },
        // What it follows until the reader enters a value (ADR 0012,
        // amended): its prefill where that names a value, or where
        // `$mi.prefill` is read, else not planned (#2996, #3602).
        prefill: by_planner { expr_of: prefill },
        // How many entries its value holds (ADR 0041, inside the handle).
        numDimensions: computed(OpSpec::Sym(SymKind::Count), [expr]),
        // The expression being typed, the expression it was typed over,
        // and what it shows while typed (#3277).
        immediateValue: by_planner { expr_of: immediateValue, rendered },
        immediateEdit: by_planner { private, written_by_action, expr_of: immediateEdit },
        immediateBase: by_planner { private, written_by_action, infinite },
        // The LaTeX the student typed, as their field held it, with the
        // edit it was parsed to (`immediateEdit`): saved, so a reload
        // shows the field as typed while the value is still that edit
        // (CORE-REQUESTS row 92). Empty until something is typed.
        typedLatex: by_planner { private, text, written_by_action },
        // The LaTeX its box holds (mathInput.box, CORE-REQUESTS row 132):
        // what was typed while it is being typed over the value, or while
        // the value is still the edit it was typed as; else its value's
        // `latex`, empty for a blank value. Planned only where read.
        rawRendererValue: by_planner { text, derived },
        // Whether a student entered a value, and whether they typed
        // (ADR 0094).
        valueChanged: by_planner { interactive, boolean },
        immediateValueChanged: by_planner { interactive, boolean },
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::INPUT_LABEL_POSITIONS) { rendered },
        // Its value's entries, as a math's (#2996): a tuple's first,
        // second and third, a value that is no tuple its first, the
        // blank past them (ADR 0041); its value as a vector; and how many
        // items a list input holds, none when empty.
        x: by_planner { expr_of: x },
        y: by_planner { expr_of: y },
        z: by_planner { expr_of: z },
        vector: by_planner { expr_of: vector },
        numItems: by_planner,
        // How its value shows in its text and LaTeX (ADR 0058), and those,
        // rounded and written as these ask, as a math's (#2996).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        displayBlanks: display,
        // Its `text` writes scripts as they are typed (`x^2`); a text of
        // the input itself shows them raised (`x²`), as of any math.
        text: computed(
            OpSpec::Sym(SymKind::MathText { latex: false, number: false, rounded: false, plain: true }),
            [expr, value, displayDigits, displayDecimals, displaySmallAsZero, padZeros,
                avoidScientificNotation, displayBlanks]
        ) { text, derived },
        shownText: computed(
            OpSpec::Sym(SymKind::MathText { latex: false, number: false, rounded: false, plain: false }),
            [expr, value, displayDigits, displayDecimals, displaySmallAsZero, padZeros,
                avoidScientificNotation, displayBlanks]
        ) { private, text, derived },
        latex: computed(
            OpSpec::Sym(SymKind::MathText { latex: true, number: false, rounded: false, plain: true }),
            [expr, value, displayDigits, displayDecimals, displaySmallAsZero, padZeros,
                avoidScientificNotation, displayBlanks]
        ) { text, derived },
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        // Whether the reader's focus is in it: written by its
        // `focusChanged`, never saved (`Document::save_state`).
        focused: by_planner { written_by_action, boolean },
        format: echo_choice(&["text", "latex"]),
        splitSymbols: echo("true"),
        parseScientificNotation: echo("false"),
        unionFromU: echo("false"),
        hideNaN: echo("true"),
        // Whether its renderer shows the expression typed as it is typed;
        // one not written takes its parent's written flag, an answer's
        // (CORE-REQUESTS row 36; the view, `math_input_props`).
        showPreview: echo("false"),
        // The least width of its box, a size in its normal form (`50px`
        // where none is written; mathInput.min-width).
        minWidth: by_planner { text, rendered },
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        // Where it sits in a graph, as a text's (#2996, #4153).
        ..anchor
    }
    combined_props {
        anchor: [anchorX, anchorY],
    }
    attributes {
        prefill: Content,
        bindValueTo: Ref,
        // Its value a list of maths, decided at load (LISTS-1.7).
        list: LiteralFlag,
        // `false` keeps the multi-letter symbols a student types whole: a
        // literal, read when what is typed is parsed (ADR 0098); one
        // written with a reference is an error at it (doenet-e0090).
        splitSymbols: Bool(true),
        // How what is typed, the prefill and `prefillLatex` are read
        // (#2996), each a literal, read where the LaTeX typed is parsed
        // (`Document::parse_math_latex_for`): the function symbols,
        // numbers in scientific notation, a `U` standing apart as a union,
        // and the strings taken out first.
        functionSymbols: Text,
        parseScientificNotation: Bool(false),
        unionFromU: Bool(false),
        removeStrings: Text,
        // LaTeX it starts as, shown as written until a student enters a
        // value, and read as an entry.
        // Literal LaTeX, or a reference to an element whose content is
        // literal LaTeX (`<m>`, `<math format="latex">`), read as written
        // (#2996).
        prefillLatex: Link,
        // `latex`: the prefill read as LaTeX (CORE-REQUESTS row 149).
        format: Text,
        // Whether a NaN value shows as an empty box (the default) or as
        // `NaN`; read by the view.
        hideNaN: Bool(true),
        // Read by the view, as `showPreview` says.
        showPreview: Bool(false),
        // How narrow its box may be, in pixels (50 when not written); read
        // by the view.
        minWidth: Content,
        // The names the editor shows as functions: they change only how
        // the box draws them, not how an entry is read; one that is no
        // name is a warning at its attribute (doenet-w0082).
        additionalFunctionNames: Text,
        removedFunctionNames: Text,
        resetFunctionNames: Text,
    }
    actions {
        updateImmediateValue: update_immediate_value [Edit],
        updateValue: update_value,
        focusChanged: crate::components::inputs::focus_changed [Edit],
    }
    params { VALUE_CHANGED, IMMEDIATE_VALUE_CHANGED, IMMEDIATE_EDIT, IMMEDIATE_BASE, TYPED_LATEX, ENTERED, FOCUSED }
    children: Value,
    planner: Plan(plan),
}

/// A plain input bound to a list, by `bindValueTo` or by its content of
/// one reference (`<mathInput>$l</mathInput>`), holds one math, which a
/// list is not (LISTS-1.7): it is bound to a blank instead, an input of its
/// own, with a warning that suggests `list` (doenet-w0203, as the current
/// core's `mathInputBoundToList`). So is any input bound to nothing or to a
/// component in error, the error told at its cause (DIAGNOSTICS-2.5).
fn unbind(ctx: &mut PlanCtx<'_, '_>, attrs: &mut Attrs) -> bool {
    let bound = attrs.bindValueTo.or(match attrs.children.value {
        ChildValue::Reference(p) => Some(p),
        _ => None,
    });
    let Some(p) = bound else {
        return false;
    };
    let in_error = ctx.names_error(p);
    if !in_error && matches!(attrs.list, Some(Some(true))) {
        return false;
    }
    // A list of one, as a select of one is, is that one value; a property
    // of several (`$f.maxima`) is a list whatever its count.
    let several = !in_error
        && ctx.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::List)
        && ctx.static_entries(p) != Some(1);
    let points = ctx
        .ref_prop_name(p)
        .is_some_and(|name| crate::components::types::POINTS_AS_MATH.contains(&&*name))
        && ctx.list_as_one_value(p).is_some();
    if several || points {
        let source = ctx.ref_shown(p);
        let message = format!(
            "A `<mathInput>` holds one math, and `{source}` is a list, so it is bound to a blank. To edit a list, write `<mathInput list>{source}</mathInput>`."
        );
        ctx.type_mix(Some(p), &message);
    } else if !in_error {
        return false;
    }
    if attrs.bindValueTo == Some(p) {
        attrs.bindValueTo = None;
    } else {
        attrs.children.value = ChildValue::Blank;
        attrs.children.references = 0;
    }
    true
}

/// The items of the repeat, the sequence of values or the list of a live
/// length `p` names whole, as one math: their list, run backward a value of as many items written item by
/// item. None for anything else.
fn collection_items(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: RefId,
) -> Result<Option<Source>> {
    // Its count is a byte.
    let cap = ctx.live_cap().min(255);
    let (count, items) = match ctx.collect_items_shown(p, cap, false) {
        Some((count, items, _)) => (wiring.hidden(Source::reference(count)), items),
        // A list whose length a value gives (`<list>1 $r</list>`).
        None => match ctx.names_capped(p).and_then(|_| ctx.capped_items(p, cap)) {
            Some((count, items)) => (count.port(wiring), items),
            None => return Ok(None),
        },
    };
    let entries: Vec<ListEntry> = items.into_iter().map(ListEntry::Ref).collect();
    if entries.len() > 255 {
        return Err(Error::Unsupported(
            "a list input bound to more than 255 items".into(),
        ));
    }
    wiring.caps(count, entries.len(), 255);
    let mut ports = vec![count];
    for entry in &entries {
        // An item that is a math may be lowered to a number in one iteration.
        let port = match ctx.entry_kind(entry) {
            Some(ValueKind::Math) => {
                let id = ctx.entry_math(entry).expect("a reference is math");
                wiring.hidden(Source::sym_expr(id, Post::None))
            }
            _ => crate::components::values::list::entry_ports(
                ctx,
                wiring,
                std::slice::from_ref(entry),
            )?[0],
        };
        ports.push(port);
    }
    Ok(Some(Source::computed(
        OpSpec::Sym(SymKind::LiveList {
            n: crate::limits::two_bytes(entries.len()),
            width: 1,
            bracket: crate::sym::Bracketed::LIST,
            kinds: 0,
        }),
        ports,
    )))
}

/// The math of a list input bound to what `p` names: the list of its
/// entries, which typing writes as a whole (INTERACTION-1.7), entry by entry
/// where the counts agree, and not at all where they don't. Bound to one
/// value, it sees a list of one entry. Bound to a list over a value (its own
/// pieces, another list input): that value, a list, which typing writes
/// whole, any count (ACTIONS-1.4).
fn list_binding(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, p: RefId) -> Result<Wire> {
    // One bound to a wrapper of one (a group of one, or a list whose only
    // content is one list, `<list><list>1 2</list></list>`) is bound to what
    // it holds (LISTS-2.4, #4106).
    let p = ctx
        .through_one(p)
        // A list of one sequence or collect: a binding that can never write
        // (INTERACTION-1.7, #3178). So a list of one repeat, whose iterations
        // take an entry each.
        .or_else(|| {
            ctx.through_one_list(p, |ty| {
                matches!(
                    ty,
                    ComponentType::Sequence
                        | ComponentType::StructuralSequence
                        | ComponentType::RepeatFor
                ) || ty.repeats_sequence()
                    || ty.gathers()
            })
        })
        .unwrap_or(p);
    // Another list input: its value, a list, written whole (#4324). Read
    // off what is written, as a type read is recorded.
    let over_list = |ctx: &mut PlanCtx<'_, '_>, p: RefId| {
        ctx.names_list_input(p)
            || ctx
                .reference_type(p)
                .ok()
                .flatten()
                // A `<collect>`: the list of what it gathers, a value no
                // write reaches, so typing snaps back with a warning (#3178).
                .is_some_and(|ty| {
                    crate::components::values::over_value::is_over_value(ty) || ty.gathers()
                })
    };
    // A list of texts written whole: the list of the expressions its texts
    // write, an entry its items as texts (REFERENCES-2.2, ACTIONS-1.4). One
    // of booleans holds no numbers: the blank, with a warning (VALUES-1.4).
    if let Ok(Some(ty)) = ctx.reference_type(p)
        && (ty.plays(Role::WrittenTexts) || ty.plays(Role::WrittenBooleans))
    {
        return Ok(if ty.plays(Role::WrittenTexts) {
            let text = wiring.hidden(Source::reference(p));
            Source::computed(OpSpec::Sym(SymKind::TextListAsMath), vec![text]).into()
        } else {
            let message = ctx.boolean_as_number(p);
            ctx.type_mix(Some(p), &message).into()
        });
    }
    // A select of one is the list it picks, written whole where that is one
    // written whole (CHOICES-1.8, ACTIONS-1.4).
    let picked = ctx.one_pick_whole(p);
    let p = picked.unwrap_or(p);
    // So is the list of the places chosen in a choice input that selects
    // several, `$ci.selectedIndices` (#3695); of one that selects one, it
    // is bound to that place, a list of one entry.
    let places = match ctx.ref_prop_name(p).as_deref() {
        Some("selectedIndices") => ctx.names_capped(p),
        _ => None,
    };
    let several = places.as_ref().is_some_and(|c| c.several);
    let p = match places {
        Some(places) if !places.several => ctx
            .capped_items(p, places.entries.unwrap_or(1))
            .and_then(|(_, items)| items.first().copied())
            .unwrap_or(p),
        _ => p,
    };
    if picked.is_some() || several || over_list(ctx, p) {
        let bound = Source::reference(p);
        let expr = ctx.operand_expr(&bound).map_or_else(Wire::absent, |id| {
            Source::Flow(Flow::MathHandle(id, Post::None)).into()
        });
        // With none chosen, a list of no places, as of no values.
        if several {
            let listed = wiring.hidden_wire(expr);
            let empty = OpSpec::Sym(SymKind::EmptyIfMissing { text: false });
            return Ok(Wire::computed(empty, vec![listed]));
        }
        return Ok(expr);
    }
    // A repeat of values, or a sequence of a live length: the list of its
    // items, each of which an entry of as many as there are writes
    // (INTERACTION-1.7).
    if ctx.reference_entries(p).is_none()
        && let Some(items) = collection_items(ctx, wiring, p)?
    {
        return Ok(items.into());
    }
    // A point's `xs`: its coordinates, the entries (#3610).
    let entries = ctx
        .reference_entries(p)
        .or_else(|| {
            ctx.list_part_refs(p)
                .map(|v| v.into_iter().map(ListEntry::Ref).collect())
        })
        .unwrap_or_else(|| vec![ListEntry::Ref(p)]);
    // A `<sequence>` takes no entries from a list input bound to it
    // whole, though each entry takes a write where `fixed="false"`:
    // typing snaps back, with a warning at the binding, which can
    // never write (INTERACTION-1.7, #3178).
    let sequence = ctx.reference_type(p).ok().flatten() == Some(ComponentType::Sequence);
    // A repeat of points: the list of them, as math reads it.
    let whole = match entries[..] {
        [ListEntry::Ref(q)]
            if q == p
                && (ctx.reads_as_list(p)
                    || ctx.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Point)) =>
        {
            ctx.operand_expr(&Source::reference(p))
        }
        _ => None,
    };
    use crate::components::values::list::{Joined, joined_op};
    if let Some(whole) = whole {
        let whole = Source::Flow(Flow::MathHandle(whole, Post::None));
        joined_op(ctx, wiring, vec![Joined::Value(whole)], false)
    } else if sequence {
        let parts = entries.into_iter().map(Joined::Entry).collect();
        joined_op(ctx, wiring, parts, false)
    } else {
        crate::components::values::list::entries_joined_op(ctx, wiring, &entries)
    }
}

/// The position of `expr`: the entered expression, a math cell; NaN when bound.
pub const EXPR: usize = Props::AT.expr;

/// The least width of its box where none is written (mathInput.min-width).
const DEFAULT_WIDTH: &str = "50px";

/// [`plan_input`], the `minWidth` it writes, and the `prefill` of one that does not start as it,
/// where a document reads it.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut at_times = None;
    let mut wiring = plan_input(ctx, &mut at_times)?;
    // Its own while the conditional it is bound to shows no case, else the
    // math of what that shows (INTERACTION-1.1, #5970).
    if let Some((cases, p)) = at_times {
        let bound = match Attrs::of(ctx.record()).list {
            Some(Some(true)) => list_binding(ctx, &mut wiring, p)?,
            _ => bound_math(ctx, &mut wiring, p),
        };
        super::bind_at_times(ctx, &mut wiring, Props::PORTS.expr, cases, bound);
    }
    // One of its own, or one an answer makes, which has no width written.
    if let Some(written) = Attrs::of(ctx.record()).minWidth {
        let width =
            super::least_width(ctx, &mut wiring, "minWidth", Some(&written), DEFAULT_WIDTH)?;
        wiring.set_prop(Props::PORTS.minWidth, width);
    }
    // Bound to a `<matrixInput>` that keeps its size: what a reader enters
    // of another size changes nothing, an info at load, there for good
    // (#5179, ACTIONS-1.4).
    {
        let attrs = Attrs::of(ctx.record());
        if matches!(attrs.children.value, ChildValue::Blank)
            && let Some(p) = attrs.bindValueTo
            && ctx.ref_is_fixed_size_matrix(p)
        {
            ctx.info_at_attribute(
                None,
                "cells-matrix-size-from-a-reader",
                &format!(
                    "This `<mathInput>` is bound to `{}`, which keeps its size: what a reader enters of another size changes nothing.",
                    ctx.ref_written(p)
                ),
                &[("reference", ctx.ref_written(p))],
            );
        }
    }
    if !crate::compile::name_read("prefill") {
        return Ok(wiring);
    }
    let attrs = Attrs::of(ctx.record());
    let bound = attrs.bindValueTo.is_some() || !matches!(attrs.children.value, ChildValue::Blank);
    if let Some(prefill) = attrs
        .prefill
        .as_ref()
        .filter(|_| bound && at_times.is_none())
    {
        let id = ctx.math_read_with(&prefill.nodes, reading(&attrs, latex_format(&attrs)))?;
        wiring.set_planned([(
            Props::PORTS.prefill,
            Source::sym_expr(id, Post::None).into(),
        )]);
    }
    Ok(wiring)
}

/// A mathInput bound to a cell (a reference child or `bindValueTo`)
/// stays a numeric input. Unbound, its `expr` is an essential math cell
/// holding the prefill (or its children's text) and `value` evaluates it.
/// A `prefill="$n"` is not a binding: the expression starts as `$n`'s
/// value when the input is first built. One bound to a conditional that at
/// times shows nothing is planned as unbound, that conditional in `at_times`.
fn plan_input(
    ctx: &mut PlanCtx<'_, '_>,
    at_times: &mut Option<(RefId, RefId)>,
) -> Result<ElemWiring> {
    if let Some(error) = ctx.input_as_content() {
        return Err(error);
    }
    let defaults = super::Defaults::of(ctx);
    let at = Props::PORTS;
    let mut attrs = Attrs::of(ctx.record());
    // How it reads math, where it writes none, is as the answer it is
    // written in says (#3740).
    let is_false = |s: &str| s.trim().eq_ignore_ascii_case("false");
    if ctx.written_attr_nodes("splitSymbols").is_none()
        && let Some(split) = ctx.answer_setting("splitSymbols")
    {
        attrs.splitSymbols = !is_false(&split);
    }
    if ctx.written_attr_nodes("parseScientificNotation").is_none()
        && let Some(scientific) = ctx.answer_setting("parseScientificNotation")
    {
        attrs.parseScientificNotation = !is_false(&scientific);
    }
    let is_list = matches!(attrs.list, Some(Some(true)));
    // A case of what a math input can't hold is told of below.
    let named = match attrs.children.value {
        ChildValue::Reference(p) => Some(p),
        _ => attrs.bindValueTo,
    };
    if is_list {
        // Bound to the list of what a conditional shows.
        if let (Some(p), Some(cases)) = (named, ctx.bound_to_cases())
            && ctx.case_may_be_none(cases) == Some(true)
        {
            attrs.bindValueTo = None;
            (attrs.children.value, attrs.children.references) = (ChildValue::Blank, 0);
            *at_times = Some((cases, p));
        }
    } else if named.is_some_and(|p| {
        !ctx.names_booleans(p) && ctx.entry_kind(&ListEntry::Ref(p)) != Some(ValueKind::List)
    }) {
        *at_times =
            super::bound_at_times(ctx, &mut attrs.children, &mut attrs.bindValueTo).map(|p| (p, p));
    }
    // Its content comes before `bindValueTo` (INTERACTION-1.1, #3607).
    let has_content = !matches!(attrs.children.value, ChildValue::Blank);
    if has_content {
        attrs.bindValueTo = None;
    }
    // What it is bound to, its content or its `prefill` is what it starts
    // as, not its `prefillLatex`, as in the current core.
    if has_content || attrs.bindValueTo.is_some() || attrs.prefill.is_some() {
        attrs.prefillLatex = None;
    }
    // A line it starts as is its equation, as a math reads it
    // (REFERENCES-2.2, `prefill="$l"`).
    if let Some(ChildValue::Reference(p)) = attrs.prefill.as_ref().map(|v| &v.value) {
        ctx.read_as_its_equation(*p);
    }
    // A `<latex>` takes an entry as a text does (latex.change, #5506).
    if let Some(p) = &mut attrs.bindValueTo
        && let Some(q) = crate::components::containers::layout::text_of_latex(ctx, *p)
    {
        *p = q;
    }
    let unbound = unbind(ctx, &mut attrs);
    let blank = matches!(attrs.children.value, ChildValue::Blank);
    function_names(ctx, &attrs);
    // Its prefillLatex, as written or as the element it names writes it,
    // and where that is read from at load.
    let (latex_written, latex_nodes) = match &attrs.prefillLatex {
        Some(LinkAttr::Text(text)) => (Some(text.clone()), None),
        Some(LinkAttr::Component(p)) => match ctx.ref_written_content(*p) {
            Some((text, nodes)) => (Some(text), Some(nodes)),
            None => (None, None),
        },
        None => (None, None),
    };
    let prefill_latex = latex_written
        .as_deref()
        .map(|l| PrefillLatex::Written(ctx.intern(l)));
    let mut min_width = Texts {
        min_width: ctx.intern(DEFAULT_WIDTH),
        empty: ctx.intern(""),
        prefill_latex,
    };
    let mut wiring = ElemWiring::of(ComponentType::MathInput);
    // `value` as a table prop of `children { attribute: prefill, bind:
    // bindValueTo }` is planned.
    //
    // A prefill naming a text is the math that text is read as, as one of
    // text and references is.
    let text_prefill = attrs.bindValueTo.is_none()
        && blank
        && matches!(attrs.prefill.as_ref().map(|v| &v.value), Some(ChildValue::Reference(p))
            if ctx.entry_kind(&ListEntry::Ref(*p)) == Some(ValueKind::Text));
    let value = match (attrs.bindValueTo, &attrs.prefill) {
        (Some(p), _) => Source::reference(p),
        (None, _) if !blank => ctx.value_of(&attrs.children)?,
        (None, Some(_)) if text_prefill => {
            Source::given(ComponentType::MathInput.prop_defs()[Props::AT.value].default)
        }
        // A literal prefill is read as the expression below, with the
        // input's options (`format`, `splitSymbols`), not as a value here.
        (None, Some(prefill)) if prefill.references > 0 => ctx.value_of(prefill)?,
        (None, Some(_)) => {
            Source::given(ComponentType::MathInput.prop_defs()[Props::AT.value].default)
        }
        (None, None) => {
            Source::given(ComponentType::MathInput.prop_defs()[Props::AT.value].default)
        }
    };
    // Bound to a point of one coordinate, fixed at the load: that
    // coordinate, as `$P.x` is, which typing writes (#4857).
    let value = match value {
        Source::Flow(Flow::Alias(Arg::Ref(p, _)))
            if ctx.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Point)
                && ctx.referent_dims(p, ComponentType::Point) == Some(1) =>
        {
            Source::reference(ctx.with_prop(p, "x")?)
        }
        value => value,
    };
    let evaluated = || Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![at.expr]);
    // Bound to an expression (`bindValueTo="$a+$b"`): that math, its
    // expression the input's, which typing writes through to the values it
    // reads, a sum's one changeable term taking the entry (INTERACTION-1.3,
    // CORE-REQUESTS row 168).
    if attrs.bindValueTo.is_none()
        && !unbound
        && !has_content
        && let Some(nodes) = ctx.written_attr_nodes("bindValueTo")
        // One reference alone is a binding the record read (a list's is
        // none), not an expression.
        && !matches!(ctx.math_tokens(&nodes).ok(), Some((toks, _)) if matches!(toks[..], [Token::Cell(_)]))
        && let Some(id) = ctx.nodes_math(&nodes)
    {
        let (value, expr) = formula(ctx, &mut wiring, id, &nodes);
        planned(&mut wiring, min_width, value, expr, defaults);
        return Ok(wiring);
    }
    // A list input bound to a list: the list of its entries, which typing
    // writes as a whole (INTERACTION-1.7), entry by entry where the counts
    // agree, and not at all where they don't.
    // Bound to one value, it sees a list of one entry (INTERACTION-1.7).
    // Bound to a list over a value (its own pieces, another list input):
    // that value, a list, which typing writes whole, any count (ACTIONS-1.4).
    // Bound by its content, one reference (`<mathInput list>$m</mathInput>`),
    // as by `bindValueTo` (INTERACTION-1.7).
    let bound_by = attrs.bindValueTo.or(match attrs.children.value {
        ChildValue::Reference(p) => Some(p),
        _ => None,
    });
    if is_list && let Some(p) = bound_by {
        let expr = list_binding(ctx, &mut wiring, p)?;
        planned(&mut wiring, min_width, evaluated().into(), expr, defaults);
        return Ok(wiring);
    }
    // Its content math with references in it (`$x, $y`): the list of its
    // entries, each written through what it reads (INTERACTION-1.7, #3610).
    if is_list
        && attrs.bindValueTo.is_none()
        && attrs.children.references > 0
        && matches!(attrs.children.value, ChildValue::Math)
    {
        let nodes = attrs.children.nodes.to_vec();
        let pieces = ctx.list_pieces(&nodes)?;
        let entries = ctx.list_entries(pieces, f64::INFINITY)?;
        let expr = crate::components::values::list::entries_op(ctx, &mut wiring, &entries, true)?;
        planned(&mut wiring, min_width, evaluated().into(), expr, defaults);
        return Ok(wiring);
    }
    let latex_format = latex_format(&attrs);
    let opts = reading(&attrs, latex_format);
    let entry = Entry {
        remove: words(&attrs.removeStrings),
        union_from_u: attrs.unionFromU,
        split: attrs.splitSymbols,
    };
    // A boolean, which it is bound to or starts as, is no number: a blank,
    // with a warning, and an entry is the input's own, the boolean left as
    // it is (VALUES-1.4, INTERACTION-1.1, #4317).
    let from_prefill = match attrs.prefill.as_ref().map(|v| &v.value) {
        Some(ChildValue::Reference(p)) => Some(*p),
        _ => None,
    };
    if let Some(p) = bound_by.or(from_prefill)
        && ctx.names_booleans(p)
        && ctx.list_as_one_value(p).is_none()
    {
        let message = if bound_by.is_some() {
            let shown = ctx.ref_written(p);
            format!(
                "A `<mathInput>` can't edit `{shown}`, which is true or false, not a number, so it is bound to a blank. To edit it, write `<booleanInput>{shown}</booleanInput>`"
            )
        } else {
            ctx.boolean_as_number(p)
        };
        let _ = ctx.type_mix(Some(p), &message);
        let expr = Wire::given_math(GivenId::Children(0), None);
        planned(&mut wiring, min_width, evaluated().into(), expr, defaults);
        return Ok(wiring);
    }
    // Bound to a text: the math the text is, as its content reads it, and an
    // entry is written to it as text (REFERENCES-2.2, INTERACTION-1.1).
    if let Some(p) = bound_by
        && ctx.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Text)
    {
        let text = wiring.hidden(Source::reference(p));
        let read = ctx.read_text_as_written(p);
        let expr = Source::computed(OpSpec::Sym(read), vec![text]);
        planned(
            &mut wiring,
            min_width,
            evaluated().into(),
            expr.into(),
            defaults,
        );
        return Ok(wiring);
    }
    // A point it names whole is what a math of it reads: its tuple; so are a
    // math a component holds (`$P.x`) or a group or a conditional shows; and
    // a `<latex>`, its math.
    let read_as_math = from_prefill.is_some_and(|p| {
        ctx.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Point)
            || (ctx.ref_prop_name(p)).is_some_and(|name| name != "equation")
                && matches!(
                    ctx.entry_kind(&ListEntry::Ref(p)),
                    Some(ValueKind::Math | ValueKind::Number)
                )
            || ctx.stand_in(p).is_some()
            || ctx.ref_elem_type(p) == Some(ComponentType::Latex)
    });
    // A prefill naming a value is followed until a value is written to the
    // input (ADR 0012, amended; #3602): the value's expression, a number's
    // as math, is the input's until the reader enters one, and an entry is
    // the input's own. Where the prefill names a value no write reaches, a
    // seed of it at load was all there was.
    if attrs.bindValueTo.is_none()
        && blank
        && !text_prefill
        && !read_as_math
        && let Some(ChildValue::Reference(p)) = attrs.prefill.as_ref().map(|v| &v.value)
    {
        let p = *p;
        // The value planned from the prefill, an alias of what it names:
        // its expression, or where it has none (a number, a `<math>`
        // lowered to one) its number as math.
        let number = Source::op(
            OpSpec::Sym(SymKind::NumberAsMath {
                writes: false,
                symbolic: false,
            }),
            vec![match ctx.with_prop(p, "value") {
                Ok(v) => Arg::Ref(v, crate::compile::ir::Sel::Whole),
                Err(_) => Arg::Ref(p, crate::compile::ir::Sel::Whole),
            }],
        );
        let source: Wire = match ctx.operand_expr(&value) {
            Some(id) => {
                let expr = wiring.hidden(Source::Flow(Flow::MathHandle(id, Post::None)));
                let number = wiring.hidden(number);
                Source::computed(OpSpec::NanTo, vec![expr, number]).into()
            }
            None => number.into(),
        };
        let expr = following(ctx, &mut wiring, &entry, &opts, &mut min_width);
        planned(&mut wiring, min_width, evaluated().into(), expr, defaults);
        wiring.set_planned([(at.prefill, source)]);
        return Ok(wiring);
    }
    // A prefill written as math with references in it (`$m+x`): that math,
    // read with the input's options and followed the same way, never
    // written through (#3649).
    if attrs.bindValueTo.is_none()
        && blank
        && let Some(prefill) = &attrs.prefill
        && prefill.references > 0
        && (text_prefill || read_as_math || matches!(prefill.value, ChildValue::Math))
    {
        let nodes = prefill.nodes.to_vec();
        let id = ctx.math_read_with(&nodes, opts.clone())?;
        let source: Wire = Source::sym_expr(id, Post::None).into();
        let expr = following(ctx, &mut wiring, &entry, &opts, &mut min_width);
        planned(&mut wiring, min_width, evaluated().into(), expr, defaults);
        wiring.set_planned([(at.prefill, source)]);
        return Ok(wiring);
    }
    // Bound to a point (or a vector's tail, head or displacement), a
    // value of two cells: the tuple of them, inside math (ADR 0089), its
    // expression; typing a tuple writes each coordinate.
    if let Source::Flow(Flow::Alias(Arg::Ref(p, _))) = value
        && ctx.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Point)
        && let Some(id) = ctx.operand_expr(&value)
    {
        planned(
            &mut wiring,
            min_width,
            evaluated().into(),
            Source::Flow(Flow::MathHandle(id, Post::None)).into(),
            defaults,
        );
        return Ok(wiring);
    }
    // LaTeX that a value gives (`prefillLatex="$ti"`): followed until a
    // value is entered, as a prefill that names one is (ADR 0012, amended;
    // INTERACTION-1.2). A text's is read as an entry is, and a math is the
    // math it is.
    if attrs.bindValueTo.is_none()
        && blank
        && attrs.prefill.is_none()
        && latex_written.is_none()
        && let Some(LinkAttr::Component(p)) = attrs.prefillLatex
    {
        let source = Source::reference(p);
        let followed = match ctx.entry_kind(&ListEntry::Ref(p)) {
            Some(ValueKind::Text) => {
                let latex = wiring.hidden(source);
                latex_followed(ctx, &mut wiring, &entry, &opts, &mut min_width, latex)
            }
            Some(ValueKind::Math | ValueKind::Number)
                if let Some(id) = ctx.operand_expr(&source) =>
            {
                wiring.hidden(Source::Flow(Flow::MathHandle(id, Post::None)))
            }
            _ => {
                let named = ctx.ref_shown(p);
                return Err(Error::Unsupported(format!(
                    "a <mathInput> prefillLatex that names what is no text or math, `{named}`"
                )));
            }
        };
        let expr = until_entered(&mut wiring, followed);
        planned(&mut wiring, min_width, evaluated().into(), expr, defaults);
        return Ok(wiring);
    }
    // LaTeX written with references in it (`\frac{$a}{$b}`): the text they
    // make, followed the same way.
    if attrs.bindValueTo.is_none()
        && blank
        && attrs.prefill.is_none()
        && attrs.prefillLatex.is_none()
        && ctx.written_attr_text("prefillLatex").is_none()
        && let Some(nodes) = ctx.written_attr_nodes("prefillLatex")
    {
        let children = crate::compile::api::ValueChildren {
            references: 1,
            nodes: nodes.into(),
            value: ChildValue::Math,
            element: None,
        };
        let text_of = crate::components::values::text::text_of;
        if let Some(latex) = ctx.content_joined(&children, &mut wiring, text_of)? {
            let latex = wiring.hidden(latex);
            let read = latex_followed(ctx, &mut wiring, &entry, &opts, &mut min_width, latex);
            let expr = until_entered(&mut wiring, read);
            planned(&mut wiring, min_width, evaluated().into(), expr, defaults);
            return Ok(wiring);
        }
    }
    // LaTeX it starts as, read as an entry is: the blank when it reads as
    // none (#2996).
    if blank
        && attrs.prefill.is_none()
        && let Some(latex) = &latex_written
    {
        let removed = crate::sym::latex_input::remove_strings(latex, &words(&attrs.removeStrings));
        let normalized = crate::sym::latex_input::normalize(&removed, attrs.unionFromU);
        let wrapped =
            crate::sym::latex_input::wrap_words(&normalized, attrs.splitSymbols, opts.scientific);
        let latex_opts = crate::sym::ParseOpts {
            latex: true,
            // Read at load too as an entry is (`y_{_{3}}` is `y_{3}`).
            input_latex: Some(crate::sym::InputLatex {
                remove_strings: words(&attrs.removeStrings),
                union_from_u: attrs.unionFromU,
            }),
            ..opts.clone()
        };
        let given = GivenId::Attr(attr::prefillLatex, 0);
        let expr = match crate::sym::Engine::new().parse_tree_as(&wrapped, Some(&latex_opts)) {
            Ok(tree) => Wire::given_math(given, Some(tree)),
            // LaTeX the build's parse can't hold (`a\mid b`, `12\%`):
            // read when the document loads, as a `<math format="latex">`
            // reads it (CORE-REQUESTS row 137).
            Err(_) => match latex_nodes {
                // An element's LaTeX, read from where it is written.
                Some(nodes) => read_nodes_at_load(ctx, &mut wiring, &nodes, latex_opts, given),
                None => read_at_load(ctx, &mut wiring, "prefillLatex", latex_opts, given),
            }
            .unwrap_or_else(|| Wire::given_math(given, None)),
        };
        planned(&mut wiring, min_width, evaluated().into(), expr, defaults);
        return Ok(wiring);
    }
    // What gives the expression, which a copy then shares, and a copy
    // with state seeds (ADR 0056).
    let given = if attrs.prefill.is_some() {
        GivenId::Attr(attr::prefill, 0)
    } else {
        GivenId::Children(0)
    };
    // Its content a formula, text and references mixed
    // (`<mathInput>2$m+1</mathInput>`): that math, its expression the
    // input's, which typing writes back through (mathInput.child-formula,
    // INTERACTION-1.3, #3601).
    if attrs.bindValueTo.is_none()
        && attrs.prefill.is_none()
        && attrs.children.references > 0
        && matches!(attrs.children.value, ChildValue::Math)
    {
        let nodes = attrs.children.nodes.to_vec();
        let id = ctx.math_read_with(&nodes, opts)?;
        let (value, expr) = formula(ctx, &mut wiring, id, &nodes);
        planned(&mut wiring, min_width, value, expr, defaults);
        return Ok(wiring);
    }
    let text_of = attrs.prefill.unwrap_or(attrs.children);
    let bound = matches!(value, Source::Flow(Flow::Alias(_))) || text_of.references > 0;
    if bound {
        // Bound to one reference, its expression is what the reference
        // stands for when that is an expression (a symbolic math's, an
        // input's, an entry of a math list's; ADR 0041): one math leaf,
        // the referent's math cell itself, so typing writes an expression
        // there. Bound to a number, it has none and stays numeric.
        let expr = bound_expr(ctx, &mut wiring, &value);
        planned(&mut wiring, min_width, value.into(), expr, defaults);
        return Ok(wiring);
    }
    let text = match &text_of.value {
        ChildValue::Text { text, .. } => text.trim(),
        _ => "",
    };
    // A literal prefill a document reads (`$mi.prefill`) is one it may
    // write: followed until the reader enters a value (ADR 0012, amended).
    let followed = matches!(given, GivenId::Attr(..)) && crate::compile::name_read("prefill");
    let tree = if text.is_empty() && is_list {
        // Nothing entered in a list input: a list of no items, as an entry
        // of nothing is (mathInput.list, #3250), not one blank.
        Some(crate::sym::Tree::Shape(crate::sym::Shape::List, Vec::new()))
    } else if text.is_empty() {
        None
    } else {
        // Build-time only, so a throwaway engine parses it, as the input
        // reads an entry (#2996).
        let mut engine = crate::sym::Engine::new();
        let parsed = if opts.is_default() {
            engine.parse_given(text)
        } else {
            engine.parse_tree_as(text, Some(&opts))
        };
        match parsed {
            // A prefill whose LaTeX, as the box shows it, holds a string
            // `removeStrings` takes out starts as that LaTeX read as an
            // entry is (mathInput.remove-strings, #2996).
            // Its `rawRendererValue` is that LaTeX until it is touched,
            // as a `prefillLatex` is.
            // One followed is read so as the document runs.
            Ok(tree) if matches!(given, GivenId::Attr(..)) && !followed => {
                match prefill_read_as_entry(&mut engine, &tree, &entry, &opts) {
                    Some((read, shown)) => {
                        min_width.prefill_latex = Some(PrefillLatex::Written(ctx.intern(&shown)));
                        Some(read)
                    }
                    None => Some(tree),
                }
            }
            Ok(tree) => Some(tree),
            Err(reason) => {
                // What the build's parse can't hold (LaTeX, `&#36;x`):
                // read when the document loads, as a `<math>`'s own text
                // is read with the input's options (CORE-REQUESTS rows
                // 149, 150).
                let name = if matches!(given, GivenId::Attr(..)) {
                    "prefill"
                } else {
                    ""
                };
                if let Some(expr) = (!name.is_empty())
                    .then(|| read_at_load(ctx, &mut wiring, name, opts.clone(), given))
                    .flatten()
                {
                    planned(&mut wiring, min_width, evaluated().into(), expr, defaults);
                    return Ok(wiring);
                }
                let error = Error::BadMath {
                    text: text.into(),
                    reason,
                };
                if name.is_empty() {
                    return Err(error);
                }
                // Of a list input, a list of none (`mathInput.list`).
                let none =
                    is_list.then(|| crate::sym::Tree::Shape(crate::sym::Shape::List, Vec::new()));
                super::blank_on_bad_math(ctx, name, &opts, Err(error), none)?
            }
        }
    };
    if followed {
        let expr = following(ctx, &mut wiring, &entry, &opts, &mut min_width);
        planned(&mut wiring, min_width, evaluated().into(), expr, defaults);
        wiring.set_planned([(at.prefill, Wire::given_math(given, tree))]);
        return Ok(wiring);
    }
    planned(
        &mut wiring,
        min_width,
        evaluated().into(),
        Wire::given_math(given, tree),
        defaults,
    );
    Ok(wiring)
}

/// The math of what reference `p` names, which an entry is written through:
/// a text's as its content reads it, and a number's as math.
pub(super) fn bound_math(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, p: RefId) -> Wire {
    let named = Source::reference(p);
    if ctx.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Text) {
        let text = wiring.hidden(named);
        let read = ctx.read_text_as_written(p);
        return Source::computed(OpSpec::Sym(read), vec![text]).into();
    }
    let expr = bound_expr(ctx, wiring, &named);
    let expr = wiring.hidden(expr.source);
    // A math takes any math, one that holds a number too.
    let symbolic = ctx.ref_kind(p) == Some(ValueKind::Math);
    let number = wiring.hidden(Source::op(
        OpSpec::Sym(SymKind::NumberAsMath {
            writes: true,
            symbolic,
        }),
        vec![Arg::Ref(p, crate::compile::ir::Sel::Whole)],
    ));
    Source::held_by(expr, expr, number).into()
}

/// The expression of what `value`, one reference, names, which a request
/// writes: what an entry in an input bound to it sets, and an
/// `<updateValue>` of it (ACTIONS-1.3, #4147). Absent where it has none.
pub(super) fn bound_expr(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    value: &Source,
) -> Wire {
    match value {
        // A point's coordinate is a math, so it takes an entry that
        // is no number as that math, a symbolic number (ADR 0139,
        // INTERACTION-1.1, #3441): the coordinate as math.
        Source::Flow(Flow::Alias(arg)) if point_coordinate(ctx, arg) => Source::op(
            OpSpec::Sym(SymKind::NumberAsMath {
                writes: true,
                symbolic: true,
            }),
            vec![*arg],
        )
        .into(),
        Source::Flow(Flow::Alias(arg)) => match ctx.operand_expr(value) {
            // A `<math simplify>` lowered to numbers (ADR 0005), whose
            // expression is its number: that number as math, which an
            // entry writes as its number, an exact one kept beside it
            // (ADR 0141, INTERACTION-1.3). One not simplified shows its
            // formula and writes through its leaves (row 77).
            Some(id)
                if ctx.expr_is_numeric(id)
                    && matches!(*arg, Arg::Ref(p, _)
                        // Read off what is written: a type read is recorded, and
                        // would make the input an error where the math is one.
                        if ctx.ref_written_tag(p) == Some("math")
                            && ctx.ref_written_text(p, "simplify").is_some_and(|t| !t.eq_ignore_ascii_case("false") && !t.eq_ignore_ascii_case("none"))
                            // One number, not a tuple of them or a math of
                            // symbols.
                            && ctx.ref_content_one_number(p, crate::compile::api::Numbers::Exact)) =>
            {
                // What a reference in it names may be symbolic
                // (`<math simplify>$k+1</math>`, `$k` being `3x`), which
                // the type pass tells: its expression then.
                // Shown as the math is, simplified (`5/2`).
                let shown = match arg {
                    Arg::Ref(p, _) => ctx.lowered_math(*p),
                    _ => None,
                };
                let number = wiring.hidden(shown.unwrap_or_else(|| {
                    Source::op(
                        OpSpec::Sym(SymKind::NumberAsMath {
                            writes: true,
                            symbolic: true,
                        }),
                        vec![*arg],
                    )
                }));
                let expr = wiring.hidden(Source::Flow(Flow::MathHandle(id, Post::None)));
                Source::held_of(expr, number).into()
            }
            // A math the build lowers, a number written or a chain of
            // them (`2$n`, `$n/2`): as written, taking an entry that
            // runs back through the chain's scalar inverses to its one
            // changeable number (`2$n` set to 50 gives `n` 25), as the
            // current core does.
            Some(id) => {
                let handle = Source::Flow(Flow::MathHandle(id, Post::None));
                match arg {
                    Arg::Ref(p, _) => match ctx.lowered_math(*p) {
                        Some(lowered) => lowered,
                        // A math no path of names leads to (one picked, one
                        // of a repeat), or a coordinate of one: its
                        // expression, or its number, which takes a math that is no number
                        // as one named does (ADR 0139). The document keeps
                        // that only where a math holds it.
                        None if ctx.expr_is_numeric(id)
                            && ctx.ref_kind(*p) == Some(ValueKind::Math)
                            && held_by_a_math(ctx, *p) =>
                        {
                            let number = wiring.hidden(Source::op(
                                OpSpec::Sym(SymKind::NumberAsMath {
                                    writes: true,
                                    symbolic: true,
                                }),
                                vec![*arg],
                            ));
                            let expr = wiring.hidden(handle);
                            Source::held_of(expr, number)
                        }
                        None => handle,
                    },
                    _ => handle,
                }
                .into()
            }
            None => Wire::absent(),
        },
        _ => Wire::absent(),
    }
}

/// The `value` and `expr` of an input whose value is the formula `id`,
/// written as `nodes` (`2$m+1`), which an entry is written back through.
/// Of numbers alone (`2$n+1` of a `<number>`), its expression is the formula
/// over its number, whose request solves it for its one changeable number. Where a
/// reference in it may be symbolic, its value is the numbers' and its
/// expression the formula, made while that is missing. Each is as of an
/// input bound to a `<math>` of the formula.
fn formula(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    id: ExprId,
    nodes: &[crate::dast::NodeId],
) -> (Wire, Wire) {
    let at = Props::PORTS;
    let handle = Source::Flow(Flow::MathHandle(id, Post::None)).into();
    if !ctx.expr_is_numeric(id) {
        let value = Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![at.expr]);
        return (value.into(), handle);
    }
    let value = ctx.plan_expr(id).into();
    if !ctx.own_one_number(nodes, crate::compile::api::Numbers::Lowered) {
        return (value, handle);
    }
    // It shows the formula (mathInput.child-formula), `$n+1` as `3 + 1`.
    let as_math = OpSpec::Sym(SymKind::NumberAsWritten { symbolic: false });
    let written = wiring.hidden(Source::sym_expr(id, Post::None));
    let inputs = vec![at.value, written, written];
    (value, Source::computed(as_math, inputs).into())
}

/// The input's expression given by attribute `name`, read as a `<math>`'s
/// own text is read with `opts` when the document loads: a hidden math of
/// it, which the expression starts as (a student's typing writes it).
/// None where it is not read so either.
fn read_at_load(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    name: &str,
    opts: crate::sym::ParseOpts,
    given: GivenId,
) -> Option<Wire> {
    let nodes = ctx.written_attr_nodes(name)?;
    read_nodes_at_load(ctx, wiring, &nodes, opts, given)
}

/// [`read_at_load`] of `nodes`, written anywhere: the content of an
/// element a `prefillLatex` names (#2996).
fn read_nodes_at_load(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    nodes: &[crate::dast::NodeId],
    opts: crate::sym::ParseOpts,
    given: GivenId,
) -> Option<Wire> {
    let id = ctx.math_read_with(nodes, opts).ok()?;
    if !ctx.math_parses(id) {
        return None;
    }
    let port = wiring.hidden(Source::Flow(Flow::MathHandle(id, Post::None)));
    Some(Wire::seeded(given, Arg::Own(port)))
}

/// Whether the input is written in LaTeX (`format="latex"`).
fn latex_format(attrs: &Attrs) -> bool {
    (attrs.format.as_deref()).is_some_and(|f| f.trim().eq_ignore_ascii_case("latex"))
}

/// How the input reads text (#2996): its literal `functionSymbols` and
/// `parseScientificNotation`.
fn reading(attrs: &Attrs, latex: bool) -> crate::sym::ParseOpts {
    crate::sym::ParseOpts {
        latex,
        no_split: !attrs.splitSymbols,
        scientific: attrs.parseScientificNotation,
        function_symbols: attrs.functionSymbols.as_deref().map(words_of),
        ..Default::default()
    }
}

/// Whether an element of type `ty` whose `list` attribute is on holds a
/// list as its value, which a math, one value, reads as the blank
/// (LISTS-1.7): a `<mathInput list>`.
pub(crate) fn list_attr_makes_a_list(ty: ComponentType) -> bool {
    ty == ComponentType::MathInput
}

/// Whether an element of type `ty` extending a `referent` whose `list`
/// attribute is on is the blank: a `<math>` of a `<mathInput list>`, a
/// list where one value is read (LISTS-1.7).
pub(crate) fn a_math_of_a_list_is_blank(ty: ComponentType, referent: ComponentType) -> bool {
    ty == ComponentType::Math && list_attr_makes_a_list(referent)
}

/// The words of a literal list attribute, separated by spaces or commas.
fn words_of(text: &str) -> Vec<String> {
    text.split(|c: char| c.is_whitespace() || c == ',')
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// How an entry is read before it is parsed: the strings taken out, and
/// whether `U` is a union and symbols split.
struct Entry {
    remove: Vec<String>,
    union_from_u: bool,
    split: bool,
}

/// A literal prefill `tree` read again as an entry is, and the LaTeX the
/// box shows for it, where that LaTeX holds a string `removeStrings` takes
/// out: `prefill="$10" removeStrings="$"` is `10`, shown `\$ 10`. None
/// where it holds none, or where that LaTeX, so read, does not parse
/// (mathInput.remove-strings, #2996).
fn prefill_read_as_entry<L: crate::sym::Leaf>(
    engine: &mut crate::sym::Engine,
    tree: &crate::sym::Tree<L>,
    entry: &Entry,
    opts: &crate::sym::ParseOpts,
) -> Option<(crate::sym::Tree<L>, String)> {
    let remove = entry.remove.clone();
    if remove.is_empty() {
        return None;
    }
    let h = engine.import(tree);
    let shown = engine.latex(h);
    let removed = crate::sym::latex_input::remove_strings(&shown, &remove);
    if removed == shown {
        return None;
    }
    let normalized = crate::sym::latex_input::normalize(&removed, entry.union_from_u);
    let wrapped = crate::sym::latex_input::wrap_words(&normalized, entry.split, opts.scientific);
    let latex_opts = crate::sym::ParseOpts {
        latex: true,
        input_latex: Some(crate::sym::InputLatex {
            remove_strings: remove,
            union_from_u: entry.union_from_u,
        }),
        ..opts.clone()
    };
    let read = engine.parse_tree_as(&wrapped, Some(&latex_opts)).ok()?;
    Some((read, shown))
}

/// The words of a literal attribute separated by spaces: `removeStrings`.
fn words(text: &Option<String>) -> Vec<String> {
    text.as_deref()
        .map(|t| t.split_whitespace().map(str::to_string).collect())
        .unwrap_or_default()
}

/// The names of `additionalFunctionNames` and `resetFunctionNames` that
/// are no function name, each attribute's in one error at it, left out
/// (doenet-w0082, ATTRIBUTES-1.1, #5115), as the current core's `isValidMathQuillFunctionName`
/// reads a name: letters and dashes, at least two before an optional
/// `|` and what a screen reader says. `resetFunctionNames` replaces the
/// others, so `additionalFunctionNames` beside it is not read.
fn function_names(ctx: &mut PlanCtx<'_, '_>, attrs: &Attrs) {
    let valid = valid_function_name;
    let read = if attrs.resetFunctionNames.is_some() {
        [("resetFunctionNames", &attrs.resetFunctionNames)]
    } else {
        [("additionalFunctionNames", &attrs.additionalFunctionNames)]
    };
    for (attribute, text) in read {
        let invalid: Vec<String> = text
            .as_deref()
            .map(names_of)
            .unwrap_or_default()
            .into_iter()
            .filter(|n| !valid(n))
            .map(str::to_string)
            .collect();
        if invalid.is_empty() {
            continue;
        }
        let quoted: Vec<String> = invalid.iter().map(|n| format!("'{n}'")).collect();
        let names = quoted.join(", ");
        ctx.error_at_attribute(
            attribute,
            "doenet-w0082",
            &format!(
                "<mathInput>: ignored invalid function name(s) in {attribute}: {names}. Each name's display segment must be at least 2 characters (letters or dashes); an optional `|<mathspeak alternative>` suffix may follow."
            ),
            &[("attribute", attribute.to_string()), ("names", names)],
        );
    }
}

/// The names of a literal list of function names, as the current core
/// reads a text list: separated by commas when there are any, else by
/// spaces.
fn names_of(text: &str) -> Vec<&str> {
    if text.contains(',') {
        text.split(',')
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .collect()
    } else {
        text.split_whitespace().collect()
    }
}

/// Whether a name may be a function name of the editor, as the current
/// core's `isValidMathQuillFunctionName` reads one.
fn valid_function_name(name: &str) -> bool {
    let parts: Vec<&str> = name.split('|').collect();
    name.chars()
        .all(|c| c.is_ascii_alphabetic() || c == '|' || c == '-')
        && parts.len() <= 2
        && parts[0].chars().count() >= 2
}

/// The names the editor shows as functions by default: the current core's
/// `DEFAULT_MATH_INPUT_FUNCTION_NAMES` (`@doenet/utils`) without `Pr`,
/// `deg`, `dim`, `hom`, `ker`, `lg` and `lim`, which no math reads as a
/// function (mathInput.function-names, #5945).
const DEFAULT_FUNCTION_NAMES: &[&str] = &[
    "arg", "det", "exp", "gcd", "ln", "log", "max", "min", "cos", "cosh", "acos", "acosh",
    "arccos", "arccosh", "cot", "coth", "acot", "acoth", "arccot", "arccoth", "csc", "csch",
    "acsc", "acsch", "arccsc", "arccsch", "sec", "sech", "asec", "asech", "arcsec", "arcsech",
    "sin", "sinh", "asin", "asinh", "arcsin", "arcsinh", "tan", "tanh", "atan", "atanh", "arctan",
    "arctanh", "nPr", "nCr",
];

/// The names the editor shows as functions, from the literal
/// `additionalFunctionNames`, `removedFunctionNames` and
/// `resetFunctionNames`, as the current core's `effectiveFunctionNames`
/// (`buildEffectiveMathInputFunctionNames`): `reset`'s valid names when
/// written, else the defaults without `removed`, then `additional`'s
/// valid names not removed. CORE-REQUESTS row 38.
pub(crate) fn effective_function_names(
    additional: Option<&str>,
    removed: Option<&str>,
    reset: Option<&str>,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let push = |name: &str, out: &mut Vec<String>| {
        if !out.iter().any(|n| n == name) {
            out.push(name.to_string());
        }
    };
    if let Some(reset) = reset {
        for name in names_of(reset)
            .into_iter()
            .filter(|n| valid_function_name(n))
        {
            push(name, &mut out);
        }
        return out;
    }
    let removed: Vec<&str> = removed.map(names_of).unwrap_or_default();
    let additional = additional.map(|a| names_of(a).into_iter().filter(|n| valid_function_name(n)));
    for name in DEFAULT_FUNCTION_NAMES
        .iter()
        .copied()
        .chain(additional.into_iter().flatten())
    {
        if !removed.contains(&name) {
            push(name, &mut out);
        }
    }
    out
}

#[cfg(all(test, feature = "testing"))]
#[path = "math_input.spec.rs"]
mod spec;

/// A math input's wiring from its `value` and `expr`, with the edit
/// being typed beside them ([`planned`]): the implicit input of an
/// answer is planned with it (ADR 0067).
/// The texts a math input's planner gives it: its least width, the
/// empty text its typed LaTeX starts as, and its `prefillLatex` as
/// written, which its box shows until it is touched.
#[derive(Clone, Copy)]
pub(crate) struct Texts {
    pub(crate) min_width: crate::dast::StrId,
    pub(crate) empty: crate::dast::StrId,
    pub(crate) prefill_latex: Option<PrefillLatex>,
}

/// The LaTeX a math input's box shows of its prefill until it is touched.
#[derive(Clone, Copy)]
pub(crate) enum PrefillLatex {
    /// Its `prefillLatex`, or a literal prefill's, as written.
    Written(crate::dast::StrId),
    /// That of a followed prefill, text port `latex`, while the input
    /// holds `read`, the prefill read again as an entry, and that is not
    /// the prefill's own math (mathInput.remove-strings).
    Followed {
        /// The prefill's LaTeX.
        latex: Port,
        /// The prefill read again ([`SymKind::EntryAsMath`]).
        read: Port,
    },
}

pub(crate) fn wiring_of(min_width: Texts, value: Wire, expr: Wire) -> ElemWiring {
    let mut wiring = ElemWiring::of(ComponentType::MathInput);
    let defaults = super::Defaults::ALL;
    planned(&mut wiring, min_width, value, expr, defaults);
    wiring
}

/// Sets the props a planner chose, `value` and `expr`, with the edit
/// being typed beside them: `immediateValue` chooses the edit while
/// `immediateBase` is `expr` (#3277).
/// With `defaults`, its text and LaTeX, and what a reference to its
/// value shows, round to 10 digits, as the current core's math input,
/// where it writes no `displayDigits` or `displayDecimals` (#2996,
/// #3630), and show no small number as zero where it writes no
/// `displaySmallAsZero`.
/// Whether `arg` reads a coordinate of a `<point>` (`$P.x`, `$P.y`,
/// `$P.z`), or of a point a shape has.
fn point_coordinate(ctx: &mut PlanCtx<'_, '_>, arg: &Arg) -> bool {
    let Arg::Ref(p, _) = *arg else {
        return false;
    };
    let coordinate = ctx
        .ref_prop_name(p)
        .is_some_and(|n| matches!(&*n, "x" | "y" | "z"));
    coordinate
        && ctx
            .ref_of_elem(p)
            .and_then(|q| ctx.reference_type(q).ok().flatten())
            .is_some_and(|ty| ty == ComponentType::Point)
        || shape_coordinate(ctx, p)
}

/// Whether reference `p` names a coordinate of a point a shape has, which
/// its table holds (`$l.midpoint.x` is a segment's `mx`,
/// `$l.endpoints[1].x` its `x1`): a number that may be symbolic where the
/// point is, as a point's coordinate may.
fn shape_coordinate(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> bool {
    let Some(name) = ctx.ref_prop_name(p) else {
        return false;
    };
    // An entry of a list of vectors (`$vl[1].head[1]`): its row's (#5313).
    let Some(ty) = ctx
        .ref_of_elem(p)
        .and_then(|q| ctx.reference_type(q).ok().flatten())
        .or_else(|| ctx.entry_row_type(p))
    else {
        return false;
    };
    ty.combined_names()
        .filter_map(|n| ty.combined_prop(n))
        .any(|parts| parts.contains(&&*name))
        || ty
            .table_points()
            .is_some_and(|points| points.iter().any(|pt| pt.contains(&&*name)))
}

/// Whether what reference `p` names, if a number, may be one a math holds:
/// what no path of names leads to (`$s.q` of a choice's option, `$r[1].q`,
/// a list's entry), a `<math>` that shows one (`<math>$s.q</math>`), a
/// repeat's value (no tag of its own), or a coordinate of a `<math>`'s
/// tuple; not an operator's or a shape's number.
fn held_by_a_math(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> bool {
    match ctx.ref_prop_name(p) {
        None => {
            ctx.ref_of_elem(p).is_none() || matches!(ctx.ref_written_tag(p), None | Some("math"))
        }
        // `$m.x`, `$m.y`: a tuple's entries, a private sequence.
        Some(name) => name == "entries",
    }
}

fn planned(
    wiring: &mut ElemWiring,
    texts: Texts,
    value: Wire,
    expr: Wire,
    defaults: super::Defaults,
) {
    let at = Props::PORTS;
    // What a reference to its value shows too (#3630).
    defaults.plan(wiring, at.displayDigits, at.displaySmallAsZero);
    // 2 (the edit) while it was typed over the current expression, else 1:
    // a blank expression is NaN, the base an edit typed into it NaN too
    // (CORE-REQUESTS row 39).
    // Bound to a number, which has no expression, it is over that number.
    let over = wiring.hidden(Source::held_by(at.expr, at.expr, at.value));
    let current = wiring.hidden(Source::computed(OpSpec::Same, vec![at.immediateBase, over]));
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, current, 1.0));
    // Its coordinates, of a tuple or a vector alone (LISTS-1.3, #3241).
    let coordinate = OpSpec::Sym(SymKind::EntryInside { coordinate: true });
    let entry = |k: f64| Wire::from(Source::computed_k(coordinate, at.expr, k));
    let (x, y, z) = (entry(1.0), entry(2.0), entry(3.0));
    // A list's items, none when it is blank.
    let count = wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::ListCount),
        vec![at.expr],
    ));
    let blank = wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::IsBlank { matrix: false }),
        vec![at.expr],
    ));
    let blank_count = wiring.hidden(Source::computed(OpSpec::Mul, vec![count, blank]));
    let raw = raw_renderer_value(wiring, &texts, current, blank);
    // What it shows while nothing is typed, where the document reads
    // `immediateValue`: its expression, or bound to a number, which has
    // none, that number as math.
    let shown = if crate::compile::name_read("immediateValue") {
        let number = wiring.hidden(Source::computed(
            OpSpec::Sym(SymKind::NumberAsMath {
                writes: true,
                symbolic: false,
            }),
            vec![at.value],
        ));
        // One of the two by type, never both: a request on it has one way
        // back.
        wiring.hidden(Source::held_by(at.expr, at.expr, number))
    } else {
        at.expr
    };
    wiring.set_planned(Planned {
        x,
        y,
        z,
        vector: Wire::own(at.expr),
        numItems: Wire::computed(OpSpec::Sub, vec![count, blank_count]),
        valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
        focused: Wire::param(param::FOCUSED, 0.0),
        value,
        expr,
        immediateValue: Source::vector(VecOp::Choose { n: 2 }, vec![pick, shown, at.immediateEdit])
            .into(),
        immediateEdit: Wire::given_math(GivenId::Param(param::IMMEDIATE_EDIT), None),
        // No expression: no edit yet.
        immediateBase: Wire::param(param::IMMEDIATE_BASE, NO_EDIT),
        immediateValueChanged: Wire::param(param::IMMEDIATE_VALUE_CHANGED, 0.0),
        minWidth: Source::Leaf(Leaf::GivenText(Some(texts.min_width))).into(),
        typedLatex: Wire::given_text(GivenId::Param(param::TYPED_LATEX), texts.empty),
        rawRendererValue: raw,
        // Not written: blank.
        prefill: Wire::missing(),
    });
}

/// The position of `prefillLatex` among its attributes: the element a
/// reference there names, which the view reads (`Document::linked`).
pub(crate) const PREFILL_LATEX: u16 = attr::prefillLatex.index() as u16;

/// The math of `latex`, a text a value gives, read as an entry is, which the
/// input starts as (`prefillLatex`).
fn latex_followed(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    entry: &Entry,
    opts: &crate::sym::ParseOpts,
    texts: &mut Texts,
    latex: Port,
) -> Port {
    let none = Arg::Const(crate::program::MISSING);
    let read = read_entry(ctx, wiring, entry, opts, none, latex);
    texts.prefill_latex = Some(PrefillLatex::Followed { latex, read });
    read
}

/// The expression of an input that follows its `prefill` until a value is
/// written to it (ADR 0012, amended): the prefill until then, else what
/// was written, a given math of its own; both it and whether one was
/// written (`ENTERED`, not `valueChanged`: an entry equal to the value
/// ends the following and changes nothing, INTERACTION-1.8) are saved.
/// Any write, the reader's entry or another's, lands there and sets the
/// flag (`VecOp::Follow`); the prefill, planned by the caller after
/// [`planned`], is never written through it. With `removeStrings`, the
/// prefill read again as an entry is (mathInput.remove-strings, #3602),
/// its LaTeX the box's until then, set in `texts`.
fn following(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    entry: &Entry,
    opts: &crate::sym::ParseOpts,
    texts: &mut Texts,
) -> Wire {
    let at = Props::PORTS;
    let mut prefill = at.prefill;
    if !entry.remove.is_empty() {
        let latex = wiring.hidden(crate::compile::api::math_latex(at.prefill));
        let read = read_entry(ctx, wiring, entry, opts, Arg::Own(at.prefill), latex);
        texts.prefill_latex = Some(PrefillLatex::Followed { latex, read });
        prefill = read;
    }
    until_entered(wiring, prefill)
}

/// The math `followed` until a value is written to the input, then what
/// was written ([`following`]).
fn until_entered(wiring: &mut ElemWiring, followed: Port) -> Wire {
    let entered = wiring.hidden_wire(Wire::param(param::ENTERED, 0.0));
    let held = wiring.hidden_wire(Wire::given_math(GivenId::Children(0), None));
    Source::vector(VecOp::Follow, vec![entered, followed, held]).into()
}

/// The LaTeX of text port `latex` read as the input reads an entry
/// ([`SymKind::EntryAsMath`]): of math `math`, or, with none, any.
fn read_entry(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    entry: &Entry,
    opts: &crate::sym::ParseOpts,
    math: Arg,
    latex: Port,
) -> Port {
    let mut text = |words: &str| {
        let id = ctx.intern(words);
        wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id))))
    };
    let remove = text(&entry.remove.join(" "));
    let functions = opts.function_symbols.as_ref().map(|f| text(&f.join(" ")));
    let functions = functions.map_or(Arg::Const(crate::program::MISSING), Arg::Own);
    wiring.hidden(Source::op(
        OpSpec::Sym(SymKind::EntryAsMath {
            split: entry.split,
            scientific: opts.scientific,
            union_from_u: entry.union_from_u,
            any: matches!(math, Arg::Const(_)),
        }),
        vec![math, Arg::Own(latex), Arg::Own(remove), functions],
    ))
}

/// `rawRendererValue`, where the document reads it (CORE-REQUESTS row
/// 132): the LaTeX typed, while it is the box's (some was typed, and the
/// edit is typed over the value, `current`, or is the value), as the
/// view's (`math_input_props`); else the value's LaTeX as its `latex`, empty
/// for a blank value (`blank`). A `prefillLatex` is that LaTeX as written
/// until the input is touched (no value entered or edit typed), as its box
/// shows it (CORE-REQUESTS row 162).
fn raw_renderer_value(wiring: &mut ElemWiring, texts: &Texts, current: Port, blank: Port) -> Wire {
    if !crate::compile::name_read("rawRendererValue") {
        return Wire::absent();
    }
    let at = Props::PORTS;
    let entered = wiring.hidden(Source::computed(
        OpSpec::Same,
        vec![at.immediateEdit, at.expr],
    ));
    let held = wiring.hidden(Source::computed(OpSpec::Add, vec![current, entered]));
    let held = wiring.hidden(Source::op(
        OpSpec::Lt,
        vec![Arg::Const(0.0), Arg::Own(held)],
    ));
    let typed = wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::TextLength),
        vec![at.typedLatex],
    ));
    let typed = wiring.hidden(Source::op(
        OpSpec::Lt,
        vec![Arg::Const(0.0), Arg::Own(typed)],
    ));
    let shows_typed = wiring.hidden(Source::computed(OpSpec::Mul, vec![held, typed]));
    let raw_pick = wiring.hidden(Source::computed_k(OpSpec::Add, shows_typed, 1.0));
    let latex = wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::MathText {
            latex: true,
            number: false,
            rounded: false,
            plain: true,
        }),
        vec![
            at.expr,
            at.value,
            at.displayDigits,
            at.displayDecimals,
            at.displaySmallAsZero,
            at.padZeros,
            at.avoidScientificNotation,
            at.displayBlanks,
        ],
    ));
    let empty = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(texts.empty))));
    let blank_pick = wiring.hidden(Source::computed_k(OpSpec::Add, blank, 1.0));
    let shown = wiring.hidden(Source::computed(
        OpSpec::Vec(VecOp::Choose { n: 2 }),
        vec![blank_pick, latex, empty],
    ));
    let Some(prefill_latex) = texts.prefill_latex else {
        return Source::computed(
            OpSpec::Vec(VecOp::Choose { n: 2 }),
            vec![raw_pick, shown, at.typedLatex],
        )
        .into();
    };
    let raw = wiring.hidden(Source::computed(
        OpSpec::Vec(VecOp::Choose { n: 2 }),
        vec![raw_pick, shown, at.typedLatex],
    ));
    // 1 while untouched, else 2.
    let touched = wiring.hidden(Source::computed(
        OpSpec::Add,
        vec![at.valueChanged, at.immediateValueChanged],
    ));
    // A followed prefill's only while the input holds what it is read as,
    // and that is not its math as it is.
    let touched = match prefill_latex {
        PrefillLatex::Written(_) => touched,
        PrefillLatex::Followed { read, .. } => {
            let as_it_is = wiring.hidden(Source::computed(OpSpec::Same, vec![read, at.prefill]));
            let held = wiring.hidden(Source::computed(OpSpec::Same, vec![read, at.expr]));
            let other = wiring.hidden(Source::op(
                OpSpec::Lt,
                vec![Arg::Own(held), Arg::Const(1.0)],
            ));
            let not_shown = wiring.hidden(Source::computed(OpSpec::Add, vec![as_it_is, other]));
            wiring.hidden(Source::computed(OpSpec::Add, vec![touched, not_shown]))
        }
    };
    let touched = wiring.hidden(Source::op(
        OpSpec::Lt,
        vec![Arg::Const(0.0), Arg::Own(touched)],
    ));
    let touched_pick = wiring.hidden(Source::computed_k(OpSpec::Add, touched, 1.0));
    let written = match prefill_latex {
        PrefillLatex::Written(id) => wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id)))),
        PrefillLatex::Followed { latex, .. } => latex,
    };
    Source::computed(
        OpSpec::Vec(VecOp::Choose { n: 2 }),
        vec![touched_pick, written, raw],
    )
    .into()
}

/// `updateImmediateValue(expr, latex?)`: the expression being typed, a
/// handle the bridge parsed (`parse_math_for`), typed over the current
/// expression; and the LaTeX the field holds, a string id, when the
/// bridge sends it (CORE-REQUESTS row 92), else none.
fn update_immediate_value(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    let Some(&expr) = args.first() else {
        return Vec::new();
    };
    let over = typed_over(view);
    let base = view.value(over);
    let mut out = vec![
        view.request(at.immediateEdit, expr),
        view.request(at.immediateBase, base),
    ];
    // What is typed that reads as the box already does, a space in an empty
    // one, is no change (mathInput.changed).
    let editing = view.value(at.immediateBase).to_bits() == base.to_bits();
    let same = match editing {
        true => view.same_math(view.value(at.immediateEdit), expr),
        // A number it is bound to is no expression to compare.
        false => (over == at.expr || base.is_nan()) && view.same_math(base, expr),
    };
    if !same {
        out.push(view.request(at.immediateValueChanged, 1.0));
    }
    // Without the LaTeX, what was typed before is no longer the edit's:
    // none is kept (a missing text).
    let latex = args.get(1).copied().unwrap_or(crate::compile::ir::NO_VALUE);
    out.push(view.request(at.typedLatex, latex));
    out
}

/// The prop an edit is typed over: the expression, or the number the input
/// is bound to.
fn typed_over(view: &ActionView<'_>) -> usize {
    let at = Props::AT;
    if view.holds_math(at.expr) {
        at.expr
    } else {
        at.value
    }
}

/// `updateValue`: the expression being typed entered, `expr` set to it,
/// when it was typed over the current expression and differs from it.
/// Read from the edit and its base, which are state: `immediateValue` may
/// not be computed (a pruned load).
fn update_value(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    if typed_over(view) == at.value {
        // The number typed, or a blank; anything else is refused, and the
        // input shows its number again.
        let (base, over) = (view.value(at.immediateBase), view.value(at.value));
        if base != over && !(base.is_nan() && over.is_nan()) {
            return Vec::new();
        }
        let mut out = vec![view.request(at.immediateBase, NO_EDIT)];
        let typed = view
            .math(at.immediateEdit)
            .filter(|e| **e != math_expressions::Expr::Blank);
        let number = typed.map_or(crate::program::MISSING, crate::sym::engine::real_number);
        if typed.is_none() || !number.is_nan() {
            out.push(view.request(at.value, number));
        }
        // The number it shows, entered again, triggers nothing
        // (ACTIONS-1.1); one refused is an entry, as in any math input.
        if number == over {
            out.truncate(1);
        } else {
            out.push(view.request(at.valueChanged, 1.0));
        }
        return out;
    }
    let (edit, expr) = (view.value(at.immediateEdit), view.value(at.expr));
    if view.value(at.immediateBase).to_bits() != expr.to_bits() {
        return Vec::new();
    }
    // An entry equal to the value changes nothing, but is an entry: an
    // input following its prefill (one whose `prefill` is planned) follows
    // it no more (INTERACTION-1.8), as the write lands in what it holds
    // (`VecOp::Follow`). Any other's edit is done with, and triggers nothing.
    let same = edit.to_bits() == expr.to_bits();
    // A blank over no value is the same too, and the box keeps what was
    // typed (`a@`, which reads as none, mathInput.box).
    if !same && view.same_math(edit, expr) {
        return Vec::new();
    }
    if same {
        let mut out = vec![view.request(at.immediateBase, NO_EDIT)];
        if !view.value(at.prefill).is_nan() {
            out.push(view.request(at.expr, edit));
        }
        return out;
    }
    // The edit is done with: its base is `NO_EDIT`, which no value is (as at
    // load), so `immediateValue` is `expr` again: the edit where the
    // request lands, what was there where it is refused (a value that
    // does not run backward snaps back, as on the current core).
    vec![
        view.request(at.expr, edit),
        view.request(at.immediateBase, NO_EDIT),
        view.request(at.valueChanged, 1.0),
        view.request(at.immediateValueChanged, 1.0),
    ]
}
