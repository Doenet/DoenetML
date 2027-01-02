//! `<text>`: its definition and its planner.

use crate::compile::api::LiveCount;
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::program::text_ops::SplitBy;
use crate::program::{Post, SymKind, VecOp};

component! {
    /// `<text>` with literal content: `value` is a given value holding the
    /// string id of its text. A text value never reaches a numeric one.
    tags: ["text"],
    flags: [copyable, joins_elements],
    roles: [TextValue],
    value: Text,
    props {
        value: children { text, rendered },
        // Shown neither drawn nor in its parent's text; planned as a
        // display setting is (ADR 0071).
        hide: display,
        // How many characters a reader sees, words and list items it has
        // (text.characters, text.words, text.list; #2988).
        numCharacters: by_planner,
        numWords: by_planner,
        numListItems: by_planner,
        // The math its text is, read as LaTeX with `isLatex`, and that
        // math's number (text.properties, #2988).
        math: by_planner { expr_of: math },
        number: by_planner,
        isLatex: by_planner { boolean },
        // Attributes read back as the current core shows them (ADR 0124).
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        ..anchor
    }
    combined_props {
        // Where it sits in a graph, as an image's and a label's
        // (CORE-REQUESTS row 67).
        anchor: [anchorX, anchorY],
    }
    alternate_names {
        // `$t.text` is its value (text.properties).
        text: value,
    }
    attributes {
        // Its value when it would be `＿` or empty (VALUES-2.5, VALUES-2.4).
        valueOnBlank: Text,
        // Whether its `math` reads it as LaTeX (VALUES-2.7).
        isLatex: Bool(false),
        // Its first value, read once when it is made and then its own
        // (COPIES-1.7, #3244): parsed as its content would be.
        initialValue: Written,
    }
    // A click or a focus: what waits on it acts (ADR 0092).
    actions {
        textClicked: crate::components::geometry::point::nothing [Click],
        textFocused: crate::components::geometry::point::nothing [Focus],
    }
    children: Value,
    planner: Plan(plan),
}

/// Literal text (or nothing) is a given value holding its string id; a
/// lone reference aliases another text's value; text, references and
/// elements are joined in the tick, each element built as a component of
/// the text and read as it shows in text (ADR 0053, amended).
/// Whether a `ty` extending a `referent` reads the referent's text as a
/// number: a `<number>` of a `<text>` or a `<textInput>` (REFERENCES-2.2,
/// #5014).
pub(crate) fn a_number_of_text(ty: ComponentType, referent: ComponentType) -> bool {
    ty == ComponentType::Number
        && matches!(referent, ComponentType::Text | ComponentType::TextInput)
}

/// Whether a `ty` extending a `referent` reads the text it holds as math: a
/// `<math>` or an `<angle>` of a `<text>` (REFERENCES-2.2, #4336).
pub(crate) fn a_math_of_text(ty: ComponentType, referent: ComponentType) -> bool {
    matches!(ty, ComponentType::Math | ComponentType::Angle) && referent == ComponentType::Text
}

/// Whether a `ty` extending a `referent` reads what the referent holds as
/// LaTeX, for a number: a `<number>` or an `<integer>` of a `<latex>`
/// (VALUES-2.7, #4516).
pub(crate) fn a_number_of_latex(ty: ComponentType, referent: ComponentType) -> bool {
    matches!(ty, ComponentType::Number | ComponentType::Integer) && holds_latex(referent)
}

/// Whether a `ty`'s value is a text known to be LaTeX (VALUES-2.7).
pub(crate) fn holds_latex(ty: ComponentType) -> bool {
    ty == ComponentType::Latex
}

/// The elements written in the `<text>` `n` of `d` that it leaves out
/// (DIAGNOSTICS-2.1): a block, what holds or reveals one, a link, a button
/// or an answer. A text is the characters, the values and the inline markup
/// written in it (text.content, text.markup).
pub(crate) fn left_out(
    d: &crate::dast::Dast,
    n: crate::dast::NodeId,
) -> impl Iterator<Item = crate::dast::NodeId> {
    use crate::components::ComponentType as T;
    written_in_text(d, n).filter(|&c| {
        no_inline_content(d, c)
            || matches!(
                T::from_tag(d.str(c)),
                Some(T::P | T::Title | T::Caption | T::Footnote | T::Ref | T::Br)
            )
    })
}

/// Whether element `c` of `d` is no inline content: a block, what holds or
/// reveals one, a button or an answer. No part of the text of what holds
/// inline content, a `<choice>` (choiceInput.choice-content).
pub(crate) fn no_inline_content(d: &crate::dast::Dast, c: crate::dast::NodeId) -> bool {
    use crate::components::ComponentType as T;
    // A conditional's other name, which shows its content or nothing.
    d.str(c) == "feedback"
        || matches!(
            T::from_tag(d.str(c)),
            Some(
                T::Div
                    | T::Span
                    | T::Pre
                    | T::BlockQuote
                    | T::Section
                    | T::Introduction
                    | T::Conclusion
                    | T::Statement
                    | T::Aside
                    | T::Proof
                    | T::Hint
                    | T::Solution
                    | T::GivenAnswer
                    | T::List
                    | T::Ol
                    | T::ListItem
                    | T::SideBySide
                    | T::SbsGroup
                    | T::Stack
                    | T::Table
                    | T::Tabular
                    | T::Spreadsheet
                    | T::Figure
                    | T::Graph
                    | T::Image
                    | T::Video
                    | T::Hr
                    | T::Answer
                    | T::UpdateValue
                    | T::CallAction
                    | T::TriggerSet,
            )
        )
}

/// The inputs written in the `<text>` `n` of `d` among other content, which
/// stand for no value there: an error at each, left out of the text
/// (REFERENCES-1.11). One alone is the text's own error.
pub(crate) fn inputs_in_text(
    d: &crate::dast::Dast,
    n: crate::dast::NodeId,
) -> impl Iterator<Item = crate::dast::NodeId> {
    use crate::components::ComponentType;
    written_in_text(d, n)
        .filter(move |_| d.children(n).len() > 1)
        .filter(|&c| ComponentType::from_tag(d.str(c)).is_some_and(ComponentType::is_input))
}

/// The elements written directly in `n` of `d`, a `<text>`; of any other
/// node, none.
fn written_in_text(
    d: &crate::dast::Dast,
    n: crate::dast::NodeId,
) -> impl Iterator<Item = crate::dast::NodeId> {
    use crate::dast::NodeKind::Element;
    let children = match d.kind(n) == Element && d.str(n) == "text" {
        true => d.children(n),
        false => &[],
    };
    (children.iter().copied()).filter(|&c| d.kind(c) == Element)
}

pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let (on_blank, is_latex) = (attrs.valueOnBlank, attrs.isLatex);
    let (mut wiring, value) = plan_value(ctx)?;
    let value = match on_blank {
        // `valueOnBlank` (VALUES-2.5, VALUES-2.4): its text when the value
        // would be `＿` or empty.
        Some(text) => {
            let id = ctx.intern(&text);
            let held = wiring.hidden_wire(value);
            let fallback = wiring.hidden(Source::constant(id.to_value()));
            Wire::computed(OpSpec::Sym(SymKind::TextOnBlank), vec![held, fallback])
        }
        None => value,
    };
    let mut planned = planned(value, is_latex);
    // Its math's number, NaN where it has none (text.properties).
    let number = wiring.hidden(Source::op(
        OpSpec::Sym(SymKind::Evaluate),
        vec![Arg::Own(Props::PORTS.math)],
    ));
    planned.number = Source::computed_k(OpSpec::BlankTo, number, NO_VALUE).into();
    wiring.set_planned(planned);
    Ok(wiring)
}

/// A text operator's `math` and `number`, from its value at `value` (a
/// `<pluralize>`'s, an `<extractMathOperator>`'s, a `<latex>`'s), as a
/// `<text>`'s: its text read as math, as LaTeX when `is_latex`, and that
/// math's number, NaN where it has none. Each made only where read (ADR
/// 0127).
pub(crate) fn math_of_text(
    ctx: &PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    value: Port,
    is_latex: bool,
) -> (Wire, Wire) {
    let read = if is_latex {
        SymKind::LatexAsMath
    } else {
        SymKind::TextAsMath
    };
    let as_math = || Source::computed(OpSpec::Sym(read), vec![value]);
    let math = match ctx.reads_prop("math") {
        true => as_math().into(),
        false => Wire::absent(),
    };
    let number = match ctx.reads_prop("number") {
        true => {
            let math = wiring.hidden(as_math());
            let number =
                wiring.hidden(Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![math]));
            Source::computed_k(OpSpec::BlankTo, number, NO_VALUE).into()
        }
        false => Wire::absent(),
    };
    (math, number)
}

/// A text's props from its value (a `<text>`'s, or an item made as one):
/// what it reads as, from the value (#2988), its `math` read as LaTeX
/// when `is_latex`.
pub(crate) fn planned(value: Wire, is_latex: bool) -> Planned {
    let at = Props::PORTS;
    let count =
        |by: SplitBy| Wire::computed(OpSpec::Sym(SymKind::SplitCount { by }), vec![at.value]);
    let read = if is_latex {
        SymKind::LatexAsMath
    } else {
        SymKind::TextAsMath
    };
    Planned {
        value,
        // As a reader sees it: each run of spaces and line breaks one
        // space, at its ends too (VALUES-2.10).
        numCharacters: Wire::computed(OpSpec::Sym(SymKind::TextLength), vec![at.value]),
        numWords: count(SplitBy::TextWord),
        numListItems: count(SplitBy::ListItem),
        math: Wire::computed(OpSpec::Sym(read), vec![at.value]),
        number: Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![at.math]),
        isLatex: Wire::constant(if is_latex { 1.0 } else { 0.0 }),
    }
}

/// The wiring of a text and its value, before `valueOnBlank`.
fn plan_value(ctx: &mut PlanCtx<'_, '_>) -> Result<(ElemWiring, Wire)> {
    let children = Attrs::of(ctx.record()).children;
    let mut wiring = ElemWiring::of(ComponentType::Text);
    if let Some(text) = ctx.case_text(&mut wiring)? {
        return Ok((wiring, text));
    }
    // Only spaces written: one space (VALUES-2.10), where nothing is the
    // empty text (VALUES-2.4).
    if matches!(children.value, ChildValue::Blank) && ctx.writes_only_spaces() {
        let space = ctx.intern(" ");
        return Ok((wiring, Wire::given_text(GivenId::Children(0), space)));
    }
    // Nothing but an input, whose error is at it (REFERENCES-1.11).
    if ctx.input_as_content().is_some() {
        let empty = ctx.intern("");
        return Ok((wiring, Source::constant(empty.to_value()).into()));
    }
    let value = text_of_children(ctx, &mut wiring, &children, Some(GivenId::Children(0)))?;
    Ok((wiring, value))
}

/// What `nodes`, given to an attribute that takes one size or number as
/// text, compute where they write arithmetic over numbers (`$n+1`, `2$n`,
/// ATTRIBUTES-1.3), as text. None for anything else, such as a number and
/// its unit (`$w%`).
pub(crate) fn number_computed(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    nodes: &[crate::dast::NodeId],
) -> Result<Option<Source>> {
    use crate::compile::ir::expr::Token;
    // A reference alone is what it names, whose text the size is.
    if nodes.len() < 2 {
        return Ok(None);
    }
    let Ok((toks, _)) = ctx.math_tokens(nodes) else {
        return Ok(None);
    };
    // A `%` is the unit of a size.
    let computes = toks.len() > 1
        && toks.iter().all(|tok| match tok {
            Token::Op(op) => matches!(op, '+' | '-' | '*' | '/' | '^'),
            Token::Num(_) | Token::LParen | Token::RParen => true,
            Token::Cell(p) => matches!(ctx.ref_kind(*p), Some(ValueKind::Number | ValueKind::Math)),
            _ => false,
        });
    if !computes {
        return Ok(None);
    }
    let number = ctx.scalar_of(nodes)?;
    let number = wiring.hidden(number);
    let op = OpSpec::Sym(SymKind::Join {
        n: 1,
        kinds: 0,
        booleans: false,
        writes: false,
    });
    Ok(Some(Source::computed(op, vec![number])))
}

/// The size `written` with a reference gives, as text: what it computes
/// ([`number_computed`]), else the text it is.
pub(crate) fn size_written(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    written: &ValueChildren,
) -> Result<Wire> {
    match number_computed(ctx, wiring, &written.nodes)? {
        Some(number) => Ok(number.into()),
        None => text_of_children(ctx, wiring, written, None),
    }
}

/// The text `children` are, through hidden ports of `wiring`: literal
/// text (or nothing) its string id, given state as `given` names it, else
/// a constant; a lone reference another text's value
/// ([`of_reference`]); text, references and elements joined in the tick,
/// each element built as a component of the text and read as it shows in
/// text (ADR 0053, amended). A `<text>`'s value, and the text a
/// `<substitute type="text">` or a `<split>` reads.
pub(crate) fn text_of_children(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    children: &ValueChildren,
    given: Option<GivenId>,
) -> Result<Wire> {
    let literal = |id: crate::dast::StrId| match given {
        Some(given) => Wire::given_text(given, id),
        None => Source::constant(id.to_value()).into(),
    };
    // A line is its equation, as in a math (REFERENCES-2.2, #5187).
    if let ChildValue::Reference(p) = children.value
        && !ctx.is_copy()
    {
        ctx.read_as_its_equation(p);
    }
    Ok(match children.value {
        ChildValue::Blank => literal(ctx.intern("")),
        // Each run of spaces and line breaks written is one space, at its
        // ends too (VALUES-2.10).
        ChildValue::Text {
            id: Some(id),
            ref text,
        } => match one_space_each(text) {
            Some(text) => literal(ctx.intern(&text)),
            None => literal(id),
        },
        // A reference to what has no value to alias (a `<group>`): what
        // it stands in as, a group of one's component or a conditional's
        // chosen one (ADR 0076 §5); else the blank, with a warning.
        // A collect of texts or booleans: its items joined (#3847).
        ChildValue::Reference(p) if let Some(source) = collect_text(ctx, wiring, p) => {
            source.into()
        }
        // A select of several: its picks (LISTS-1.1).
        ChildValue::Reference(p) if let Some(source) = ctx.picks_shown(p, wiring, text_of) => {
            source.into()
        }
        ChildValue::Reference(p)
            if ctx
                .reference_type(p)
                .ok()
                .flatten()
                .is_some_and(|ty| ty.default_prop().is_none()) =>
        {
            match ctx.stand_in(p) {
                Some(_) => {
                    // Through a group of a conditional or a pick (#5350).
                    let q = ctx.through_groups_of_one(p);
                    let valueless = |ctx: &mut PlanCtx<'_, '_>, q| {
                        let ty = ctx.reference_type(q).ok().flatten();
                        ty.is_some_and(|ty| ty.default_prop().is_none())
                    };
                    if valueless(ctx, q) {
                        text_of(ctx, wiring, p).into()
                    } else {
                        of_reference(ctx, wiring, q)
                    }
                }
                // A group of several: its content (PLACEMENT-1.1).
                None if ctx.group_of_several(p) => ctx
                    .content_joined(children, wiring, text_of)?
                    .ok_or_else(mixed)?
                    .into(),
                // A group of one that stands in as none: a conditional or a
                // pick, or one component beside a setup (LISTS-2.4, #5350).
                None if ctx.through_groups_of_one(p) != p => text_of(ctx, wiring, p).into(),
                // A group of text alone: that text.
                None if let Some(text) = ctx.text_of_group(p) => {
                    let text = one_space_each(&text).unwrap_or(text);
                    literal(ctx.intern(&text))
                }
                // A conditional: the text of the case shown.
                None if let Some(shown) = ctx.conditional_shown(p, wiring, &text_of) => {
                    shown.into()
                }
                // A group of other content: the blank, with
                // `doenet-w0203`, as any other component with no value.
                None => valueless_any(ctx, p)
                    .unwrap_or_else(|| Source::reference(p))
                    .into(),
            }
        }
        // A conditional that may show no case: the empty text then, no
        // blank (VALUES-1.7).
        ChildValue::Reference(p) if ctx.shows_nothing_at_times(p) => {
            let shown = of_reference(ctx, wiring, p);
            ctx.or_with_no_case(p, shown, None, wiring)
        }
        ChildValue::Reference(p) => of_reference(ctx, wiring, p),
        // One text written in it and nothing else: that text, which a
        // change is passed on to (INTERACTION-2.2, #3581).
        ChildValue::Math if let Some(p) = ctx.sole_text_child(children) => {
            text_of(ctx, wiring, p).into()
        }
        // Text, references and elements: their concatenation (ADR 0053),
        // as a text answer's content and a label's children are joined.
        // Spaces that meet are one (VALUES-2.10).
        ChildValue::Text { id: None, .. } | ChildValue::Math => ctx
            .content_joined_by(
                children,
                wiring,
                text_of,
                crate::program::texts::Sep::Spaced,
            )?
            .ok_or_else(mixed)?
            .into(),
    })
}

/// `text` with each run of spaces and line breaks one space, a run at an end
/// included (VALUES-2.10); `None` where it has none to change.
pub(crate) fn one_space_each(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut in_run = false;
    for ch in text.chars() {
        // Spaces and line breaks; a no-break space is kept, as written.
        if matches!(ch, ' ' | '\t' | '\n' | '\r') {
            if !in_run {
                out.push(' ');
            }
            in_run = true;
        } else {
            out.push(ch);
            in_run = false;
        }
    }
    (out != text).then_some(out)
}

/// Reference `p` as a `<text>` reads it when it names a label, a label's
/// `value` or what an object's `label` holds: its text, with the LaTeX it
/// holds between `\(` and `\)` written as text (`x²`), as `$l.text` is
/// (INHERITANCE-1.9, #5790). None for any other reference.
fn label_as_text(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, p: RefId) -> Option<Source> {
    use crate::components::ComponentType as C;
    let labelled = match ctx.ref_prop_of(p) {
        Some((of, name)) => name == "label" || (of == C::Label && name == "value"),
        None => ctx.ref_elem_type(p) == Some(C::Label),
    };
    if !labelled {
        return None;
    }
    let text = wiring.hidden(Source::reference(p));
    Some(Source::computed(
        OpSpec::Sym(SymKind::DelimitedText),
        vec![text],
    ))
}

/// A text of one reference (ADR 0041 decision 5, ADR 0053): a static
/// sequence's entries joined with commas, or with nothing between them
/// when it is written `displayWithCommas="false"` (one text entry aliased,
/// as a text), a value the records say is no text its text, made in the tick;
/// anything else an alias, as before.
fn of_reference(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: crate::compile::api::RefId,
) -> Wire {
    if let Some(text) = label_as_text(ctx, wiring, p) {
        return text.into();
    }
    if ctx.names_components_in_order(p)
        && let Some(blank) = valueless_any(ctx, p)
    {
        return blank.into();
    }
    match ctx.reference_entries(p) {
        // An empty list has no items, so its text is empty (LISTS-1.2,
        // #4563).
        Some(entries) if entries.is_empty() => empty_text(ctx).into(),
        Some(entries) => {
            let kind = entries.first().and_then(|e| ctx.entry_kind(e));
            match &entries[..] {
                // One text, but for a list of one, which is set as a list is
                // (text.change).
                [ListEntry::Ref(q)]
                    if kind == Some(ValueKind::Text)
                        && !ctx
                            .ref_elem_type(p)
                            .is_some_and(super::list::is_settled_list) =>
                {
                    Source::reference(*q).into()
                }
                _ => {
                    let commas = !ctx.referent_without_commas(p);
                    super::joined_as(ctx, wiring, entries, commas).into()
                }
            }
        }
        None if let Some(source) = capped_text(ctx, wiring, p) => source.into(),
        // A sequence named whole whose count only its referent's plan
        // tells: its cells' texts joined, as the link finds them (LISTS-1.1,
        // #5184).
        None if ctx.names_a_whole_sequence(p) => Source::joined(p).into(),
        None if let Some(by) = ctx.ref_pieces(p) => pieces_joined(wiring, p, by).into(),
        None if let Some(blank) = blank_in_error(ctx, p) => blank.into(),
        None => match kind_of(ctx, p) {
            Some(kind) => shown(ctx, wiring, p, kind)
                .unwrap_or_else(|| Source::reference(p))
                .into(),
            None => valueless(ctx, p)
                .unwrap_or_else(|| Source::reference(p))
                .into(),
        },
    }
}

/// The text of reference `p` to a math or a number in error, which keeps
/// its type: a blank's (VALUES-1.2, DIAGNOSTICS-2.5, #3311).
fn blank_in_error(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Option<Source> {
    if !ctx.names_error(p) || !matches!(kind_of(ctx, p)?, ValueKind::Math | ValueKind::Number) {
        return None;
    }
    let blank = ctx.intern(crate::document::table::BLANK);
    Some(Source::Leaf(Leaf::GivenText(Some(blank))))
}

/// The kind of the value `p` names, an entry of a `<sort>` by what it
/// sorts, where nothing else tells it.
fn kind_of(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Option<ValueKind> {
    ctx.entry_kind(&ListEntry::Ref(p))
        .or_else(|| ctx.operands_kind(p))
}

/// The empty text, computed: no value to write.
fn empty_text(ctx: &mut PlanCtx<'_, '_>) -> Source {
    let empty = ctx.intern("");
    Source::constant(empty.to_value())
}

/// A text's pieces, reference `p` to its `characters`, `words` or `list`
/// whole: joined by `, `, as the current core's list of texts shows
/// (#2988).
fn pieces_joined(wiring: &mut ElemWiring, p: RefId, by: SplitBy) -> Source {
    let text = wiring.hidden(Source::reference(p));
    let how = wiring.hidden(Source::constant(by.code()));
    Source::computed(OpSpec::Sym(SymKind::SplitJoined), vec![text, how])
}

/// Reference `p`, as a `<text>`'s content, when it names a component with
/// no value to show (a `<line>`): the blank, with a warning at the
/// reference, read past what the component stands in as (REFERENCES-2.2,
/// `doenet-w0203`). None for anything else, a prop included, whose type
/// no reference type tells.
fn valueless(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Option<Source> {
    let ty = ctx.reference_type(p).ok().flatten()?;
    if ty.plays(crate::components::Role::Group) {
        return None;
    }
    valueless_any(ctx, p)
}

/// [`valueless`], a group included: one that stands in as no component
/// (a group of several, or of text only), which a `<text>` of it alone
/// would otherwise alias, a value its type doesn't have.
fn valueless_any(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Option<Source> {
    let ty = ctx.reference_type(p).ok().flatten()?;
    if ty.default_prop().is_some() && !ctx.names_components_in_order(p) {
        return None;
    }
    // One that stands in as a text it shows (an ion's name) is that text
    // (REFERENCES-2.2, #4512).
    if !ctx.names_components_in_order(p)
        && let Some(crate::components::types::StandsIn::Shows {
            prop,
            ty: ComponentType::Text,
        }) = ty.typing().and_then(|t| t.stands_in)
        && let Ok(q) = ctx.with_prop(p, prop)
    {
        return Some(Source::reference(q));
    }
    // Markup is its text there, as written in it (text.markup, #5515).
    if ty.is_inline_markup()
        && !ctx.names_components_in_order(p)
        && let Ok(q) = ctx.with_prop(p, "text")
    {
        return Some(Source::reference(q));
    }
    // What could not be built shows nothing, and has its own error (#5518).
    if ty == ComponentType::Error {
        return Some(Source::absent());
    }
    let shown = ctx.ref_shown(p);
    let message = format!(
        "{shown} is a <{}>, which has no value a <text> can show. To show one of its properties, name it, as {shown}.prop",
        ty.tag()
    );
    Some(ctx.type_mix(Some(p), &message))
}

/// The text of reference `p` as what holds it shows it (a choice's text):
/// a list's without its hidden entries, which its value, what a `<text>`
/// of it reads, keeps (LISTS-1.5, #4278).
pub(crate) fn shown_text_of(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: RefId,
) -> Source {
    if ctx.ref_prop_name(p).is_none()
        && let Some(entries) = ctx.reference_entries(p)
    {
        let kind = entries.first().and_then(|e| ctx.entry_kind(e));
        let shown = match ctx.child_hides(p, entries.len()) {
            Some(hides) => hiding_by(ctx, wiring, p, &entries, kind, hides),
            None => hiding(ctx, wiring, p, &entries, kind),
        };
        if let Some(source) = shown {
            return source;
        }
    }
    text_of(ctx, wiring, p)
}

/// The text of reference `p` among other content: a static sequence's
/// entries joined, a value its text ([`shown`]), a text itself.
pub(crate) fn text_of(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, p: RefId) -> Source {
    // A group of one is what it holds (LISTS-2.4, #5350).
    let p = ctx.through_groups_of_one(p);
    // A line is its equation, as in a math (REFERENCES-2.2, #5187).
    ctx.read_as_its_equation(p);
    if let Some(blank) = blank_in_error(ctx, p) {
        return blank;
    }
    if let Some(text) = label_as_text(ctx, wiring, p) {
        return text;
    }
    if let Some(source) = collect_text(ctx, wiring, p) {
        return source;
    }
    // A conditional: the value or the text of the case shown.
    if let Some(shown) = ctx.conditional_shown(p, wiring, &text_of) {
        return shown;
    }
    if ctx.names_components_in_order(p)
        && let Some(blank) = valueless_any(ctx, p)
    {
        return blank;
    }
    if let Some(entries) = ctx.reference_entries(p) {
        if entries.is_empty() {
            // Typed a text, which what joins it reads it as.
            return Source::Leaf(Leaf::GivenText(Some(ctx.intern(""))));
        }
        let kind = entries.first().and_then(|e| ctx.entry_kind(e));
        // A shape's points (`$rect.vertices`) have no text here.
        if kind == Some(ValueKind::Point)
            && let Some(refused) = unjoined_list(ctx, p)
        {
            return refused;
        }
        let commas = !ctx.referent_without_commas(p);
        return super::joined_as(ctx, wiring, entries, commas);
    }
    if let Some(source) = capped_text(ctx, wiring, p) {
        return source;
    }
    // A point's coordinates read whole (`$v.xs`): each one's text,
    // joined with commas (#2989).
    if let Some(refs) = ctx.list_part_refs(p) {
        let entries = refs.into_iter().map(ListEntry::Ref).collect();
        return super::joined_as(ctx, wiring, entries, true);
    }
    // A sequence named whole whose count only its referent's plan tells
    // (#5184).
    if ctx.names_a_whole_sequence(p) {
        return Source::joined(p);
    }
    if let Some(refused) = unjoined_list(ctx, p) {
        return refused;
    }
    // A text's pieces read whole (`$t.words`): joined by `, `, as the
    // current core's list of texts shows (#2988).
    if let Some(by) = ctx.ref_pieces(p) {
        return pieces_joined(wiring, p, by);
    }
    match kind_of(ctx, p) {
        Some(kind) => shown(ctx, wiring, p, kind),
        None => valueless(ctx, p),
    }
    .unwrap_or_else(|| Source::reference(p))
}

/// The most items of a collection whose count only the run knows a text
/// joins.
const MAX_JOINED: usize = crate::limits::MAX_VEC_IN - 1;

/// The text of reference `p` to a capped list whole (ADR 0129; a module's
/// list attribute, ADR 0117 amended): its live entries joined, each past
/// the live length hidden as its row is. None for anything else.
fn capped_text(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, p: RefId) -> Option<Source> {
    // As many as it has, where the records tell, up to what a join takes.
    // The one an index names (`$c[$i]`) is as each of them is.
    let entries = match ctx.names_capped(p) {
        Some(named) => named.entries,
        None => ctx.indexed_list_count(p).map(|_| None)?,
    };
    let cap = entries
        .filter(|&n| n <= 64)
        .unwrap_or_else(|| ctx.live_cap().min(MAX_JOINED));
    let (count, items) = ctx.capped_items(p, cap)?;
    let kind = items
        .first()
        .and_then(|&q| ctx.entry_kind(&ListEntry::Ref(q)));
    if kind == Some(ValueKind::Point) {
        return None;
    }
    Some(live_joined(ctx, wiring, p, count, items, &[]))
}

/// The text of reference `p` to a `<collect>` of values, a repeat of them
/// or a sequence whole: its items joined, as a capped
/// list's (#3847). None for anything else.
fn collect_text(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, p: RefId) -> Option<Source> {
    let (count, items, hides) = ctx.collect_items_shown(p, ctx.live_cap().min(MAX_JOINED), true)?;
    // A hidden item is left out, as the collect shows it (LISTS-1.5).
    Some(live_joined(
        ctx,
        wiring,
        p,
        LiveCount::of(count),
        items,
        &hides,
    ))
}

/// The first `items.len()` items of what `p` names, `count` of them live,
/// joined: each past the live length the blank, which the join leaves out.
fn live_joined(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: RefId,
    count: LiveCount,
    items: Vec<RefId>,
    hides: &[RefId],
) -> Source {
    let kind = items.first().and_then(|&q| kind_of(ctx, q));
    let booleans = kind == Some(ValueKind::Boolean);
    let empty = ctx.intern("");
    if items.is_empty() {
        // Typed a text, as an empty list's.
        return Source::Leaf(Leaf::GivenText(Some(empty)));
    }
    let count = count.port(wiring);
    // As many items as the DoenetML writes are all of them.
    if items.len() == ctx.live_cap().min(MAX_JOINED) {
        wiring.caps(count, items.len(), MAX_JOINED);
    }
    let cap = wiring.hidden(Source::constant(items.len() as f64));
    let over = wiring.hidden(Source::computed(OpSpec::Lt, vec![cap, count]));
    let one = wiring.hidden(Source::constant(1.0));
    let blank = wiring.hidden(Source::constant(empty.to_value()));
    // Entry k shows while k is within the live length, the blank past it,
    // which the join leaves out.
    let n = items.len();
    let parts: Vec<Port> = items
        .into_iter()
        .enumerate()
        .map(|(i, q)| {
            // A number, a math or a point as it shows, not the value it is
            // lowered to.
            let text = match kind {
                Some(kind @ (ValueKind::Number | ValueKind::Math | ValueKind::Point)) => {
                    shown(ctx, wiring, q, kind)
                }
                _ => None,
            }
            .unwrap_or_else(|| {
                let value = wiring.hidden(Source::reference(q));
                super::join(vec![value], booleans)
            });
            let text = wiring.hidden(text);
            let k = wiring.hidden(Source::constant((i + 1) as f64));
            let mut past = wiring.hidden(Source::computed(OpSpec::Lt, vec![count, k]));
            // Or hidden by its own hide, an unset one shown; or a conditional
            // that shows no case.
            for &h in hides.iter().skip(i).step_by(n) {
                let gate = ctx.ref_prop_name(h).is_some_and(|name| name == "choice");
                let h = wiring.hidden(Source::reference(h));
                let zero = wiring.hidden(Source::constant(0.0));
                let h = wiring.hidden(match gate {
                    true => Source::computed(OpSpec::Not, vec![h]),
                    false => Source::computed(OpSpec::NanTo, vec![h, zero]),
                });
                past = wiring.hidden(Source::computed(OpSpec::Max, vec![past, h]));
            }
            let pick = wiring.hidden(Source::computed(OpSpec::Add, vec![one, past]));
            wiring.hidden(Source::vector(
                VecOp::Choose { n: 2 },
                vec![pick, text, blank],
            ))
        })
        .collect();
    let sep = match ctx.referent_without_commas(p) {
        false => crate::program::texts::Sep::Commas,
        true => crate::program::texts::Sep::Empty,
    };
    let join = SymKind::JoinWith {
        n: crate::limits::byte(parts.len()),
        kinds: 0,
        sep,
    };
    // Past the cap the missing value, not the text of some of them.
    let joined = wiring.hidden(Source::computed(OpSpec::Sym(join), parts));
    let pick = wiring.hidden(Source::computed(OpSpec::Add, vec![one, over]));
    Source::vector(VecOp::Choose { n: 1 }, vec![pick, joined])
}

/// A reference to a list of several cells a text can't be formed from
/// here, a list of objects (`$rect.vertices`) or of a point's coordinates
/// whose count is not fixed at the load (`$p.xs`, else joined by
/// [`text_of`]), which have no entries to join: the blank, with a warning
/// where it would read all of them as one value and
/// fail to load (`cells-arity-mismatch`).
fn unjoined_list(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Option<Source> {
    let objects = ctx
        .ref_of_elem(p)
        .and_then(|e| ctx.reference_type(e).ok().flatten())
        .zip(ctx.ref_prop_name(p))
        .and_then(|(ty, name)| ty.prop_type(&name))
        .is_some_and(|t| {
            matches!(
                t,
                crate::components::PropType::ListOf(ComponentType::Point | ComponentType::Vector)
            )
        });
    if !objects && !ctx.ref_list_parts(p) {
        return None;
    }
    ctx.warn(
        "cells-unsupported",
        "the text of a list of points or of coordinates is not known here: it is blank",
    );
    Some(Source::Leaf(Leaf::GivenText(Some(ctx.intern("")))))
}

/// The text of the entries of the capped list `p` names, `entries`, those
/// hidden left out (LISTS-1.5, #2982): each entry's text while its hide
/// doesn't hold, else nothing, joined as the list joins them. None where
/// no entry hides but with the list.
fn hiding(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: RefId,
    entries: &[ListEntry],
    kind: Option<ValueKind>,
) -> Option<Source> {
    let hides = (ctx.entry_hides(p, entries.len())?.into_iter())
        .map(Some)
        .collect();
    hiding_by(ctx, wiring, p, entries, kind, hides)
}

/// [`hiding`], each entry's hide given, None for one never hidden.
fn hiding_by(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: RefId,
    entries: &[ListEntry],
    kind: Option<ValueKind>,
    hides: Vec<Option<RefId>>,
) -> Option<Source> {
    // A point's entry is two cells, which the hide sequence follows.
    if kind == Some(ValueKind::Point) {
        return None;
    }
    if hides.len() != entries.len() || entries.len() > usize::from(u8::MAX) {
        return None;
    }
    let booleans = kind == Some(ValueKind::Boolean);
    let empty = ctx.intern("");
    let parts = entries
        .iter()
        .zip(hides)
        .map(|(e, h)| {
            let ListEntry::Ref(q) = e else { return None };
            let text = match kind {
                Some(kind) => shown(ctx, wiring, *q, kind),
                None => None,
            }
            .unwrap_or_else(|| {
                let value = wiring.hidden(Source::reference(*q));
                super::join(vec![value], booleans)
            });
            let text = wiring.hidden(text);
            let Some(h) = h else { return Some(text) };
            let hide = wiring.hidden(Source::reference(h));
            let hidden = wiring.hidden(Source::computed(OpSpec::Truthy, vec![hide]));
            let one = wiring.hidden(Source::constant(1.0));
            let pick = wiring.hidden(Source::computed(OpSpec::Add, vec![one, hidden]));
            let blank = wiring.hidden(Source::constant(empty.to_value()));
            Some(wiring.hidden(Source::vector(
                VecOp::Choose { n: 2 },
                vec![pick, text, blank],
            )))
        })
        .collect::<Option<Vec<_>>>()?;
    let sep = match ctx.referent_without_commas(p) {
        false => crate::program::texts::Sep::Commas,
        true => crate::program::texts::Sep::Empty,
    };
    let join = SymKind::JoinWith {
        n: crate::limits::byte(parts.len()),
        kinds: 0,
        sep,
    };
    Some(Source::computed(OpSpec::Sym(join), parts))
}

/// Reference `p`, read as `kind`, shown as a text through a hidden port of
/// `wiring` (REFERENCES-2.2, ADR 0064 §3): a number as shown, a boolean as `true`
/// or `false` (VALUES-1.4), a math as its expression prints, a point's or a
/// vector's coordinates as the tuple they are, `(1, 2)` (ADR 0064 §2).
/// `None` for a text, which is itself, and for what has no text.
pub(crate) fn shown(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: crate::compile::api::RefId,
    kind: ValueKind,
) -> Option<Source> {
    match kind {
        // A number as it shows, its `text`: its digits rounded as its
        // display settings, written or not, ask (VALUES-2.1, #3582).
        ValueKind::Number if let Some(q) = ctx.referent_display_text(p) => {
            Some(Source::reference(q))
        }
        // Else as its source shows it, its digits rounded as its literal
        // display settings ask (VALUES-2.1).
        ValueKind::Number if let Some((round, n)) = ctx.referent_rounding(p) => {
            let value = wiring.hidden(Source::reference(p));
            let rounded = wiring.hidden(Source::computed_k(round, value, n));
            let op = OpSpec::Sym(SymKind::Join {
                n: 1,
                kinds: 0,
                booleans: false,
                writes: false,
            });
            Some(Source::computed(op, vec![rounded]))
        }
        ValueKind::Number => Some(as_displayed(ctx, wiring, p, None)),
        ValueKind::Boolean => Some(super::joined(wiring, vec![ListEntry::Ref(p)], true)),
        // The expression, as a math list's entry reads one, not the number
        // a math is lowered to: a math with a free symbol holds no number
        // (`x + 1`, not `NaN`).
        // A math as it shows, its `text`, rounded as its display
        // settings, written or not, ask (INHERITANCE-1.8, #3582).
        ValueKind::Math if let Some(q) = ctx.referent_display_text(p) => Some(Source::reference(q)),
        ValueKind::Math => {
            let id = ctx.entry_math(&ListEntry::Ref(p))?;
            let math = wiring.hidden(Source::sym_expr(id, Post::None));
            Some(as_displayed(ctx, wiring, p, Some(math)))
        }
        ValueKind::Point => {
            let id = ctx.operand_expr(&Source::reference(p))?;
            let math = wiring.hidden(Source::Flow(Flow::MathHandle(id, Post::None)));
            let text = as_displayed(ctx, wiring, p, Some(math));
            // One that may be none is the blank then (VALUES-1.3, #4592).
            if !ctx.may_have_no_coords(p) {
                return Some(text);
            }
            let text = wiring.hidden(text);
            let [x, y] = [0, 1].map(|k| wiring.hidden(Source::coord(p, k)));
            let either = wiring.hidden(Source::computed(OpSpec::BlankTo, vec![x, y]));
            let pick = wiring.hidden(Source::computed_k(OpSpec::BlankWith, either, 1.0));
            Some(Source::vector(VecOp::Choose { n: 1 }, vec![pick, text]))
        }
        ValueKind::Text | ValueKind::List => None,
    }
}

/// The text of the value `p` names, a number, or the math at `math`, as a
/// reader sees it (text.values): its digits as the display settings it
/// shows by ask, an entry of a list by its item's, its list's or its
/// source's (LISTS-1.5), else the usual ones.
fn as_displayed(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: RefId,
    math: Option<Port>,
) -> Source {
    let (by, around) = ctx.shown_by(p);
    let by = match by {
        Some(ShownBy::Text(text)) => return Source::reference(text),
        Some(ShownBy::Itself(q)) => {
            // A number read from a math (an entry of a list of numbers) is
            // not the math's text, only rounded as that is.
            let settings = math.is_none().then(|| ctx.math_settings(q)).flatten();
            if settings.is_none()
                && let Some(text) = ctx.referent_display_text(q)
            {
                return Source::reference(text);
            }
            settings
        }
        Some(ShownBy::Settings(by)) => Some(by),
        None => None,
    };
    let not_given = wiring.hidden(Source::constant(NO_VALUE));
    // A coordinate or another part that is no number shows its math (ADR
    // 0139), and takes one; a component's own number never does.
    let math = math.or_else(|| {
        ctx.names_a_part(p).then(|| {
            let value = wiring.hidden(Source::reference(p));
            let as_math = SymKind::NumberAsMath {
                writes: true,
                symbolic: true,
            };
            wiring.hidden(Source::computed(OpSpec::Sym(as_math), vec![value]))
        })
    });
    let value = match math {
        // The number it is: of a blank the missing value, not the NaN a
        // math cell holds for one.
        Some(math) => wiring.hidden(Source::value_of(math, math)),
        None => wiring.hidden(Source::reference(p)),
    };
    let own = by.unwrap_or([None; 6]).map(|setting| match setting {
        Some(Setting::Of(q)) => wiring.hidden(Source::reference(q)),
        Some(Setting::Written(v)) => wiring.hidden(Source::constant(v)),
        None => not_given,
    });
    let mut args = vec![math.unwrap_or(not_given), value];
    for (k, v) in (around.map_or([NO_VALUE; 6], |a| a.0).into_iter()).enumerate() {
        if v.is_nan() {
            args.push(own[k]);
            continue;
        }
        // What its containers write, where it says nothing itself; digits
        // and decimals are one: neither where the other is given (#3214).
        let mut fill = wiring.hidden(Source::constant(v));
        if let Some(&other) = [own[1], own[0]].get(k) {
            let given = wiring.hidden(Source::computed_k(OpSpec::Mul, other, 0.0));
            let free = wiring.hidden(Source::computed_k(OpSpec::NanTo, given, 1.0));
            let some = wiring.hidden(Source::computed_k(OpSpec::Mul, free, v));
            fill = wiring.hidden(Source::computed(OpSpec::Div, vec![some, free]));
        }
        args.push(wiring.hidden(Source::computed(OpSpec::NanTo, vec![own[k], fill])));
    }
    let text = SymKind::MathText {
        latex: false,
        number: math.is_none(),
        rounded: false,
        // A coordinate that is a symbol is shown as one.
        plain: math.is_none(),
    };
    Source::computed(OpSpec::Sym(text), args)
}

fn mixed() -> Error {
    Error::Unsupported("<text> whose content holds an element that shows no text".into())
}

#[cfg(all(test, feature = "testing"))]
#[path = "text.spec.rs"]
mod spec;
