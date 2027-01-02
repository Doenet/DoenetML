//! `<textInput>`: its definition and its planner.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::document::{ActionView, NO_EDIT};
use crate::error::{Error, Result};
use crate::program::VecOp;
use crate::program::text_ops::SplitBy;
use crate::tick::Request;

component! {
    /// `<textInput>`: `value` is an essential cell holding a string id (the
    /// `prefill`'s, or ""'s), unless `bindValueTo` or a `$ref` child binds it
    /// to another text cell. `immediateValue` is the edit being typed
    /// (`updateImmediateValue`, a typed text, ADR 0121) while `value` is
    /// still the value it was typed over, else `value`; `updateValue`
    /// enters it (Enter, or leaving the input), as the code editor's is
    /// (ADR 0118). An edit not entered is entered at a reload and at a
    /// rebuild (SAVING-2.4, `Document::enter_edits`).
    tags: ["textInput"],
    flags: [copyable, worked],
    reads_as: Text,
    roles: [ImplicitTextInput],
    response: Text(value),
    text: Text(value),
    needs: Label,
    extend_value: Scalar(value),
    default_prop: value,
    props {
        // Shown or not, a display setting (ADR 0071).
        hide: display,
        value: children { attribute: prefill, bind: bindValueTo, text, interactive, rendered },
        // What it follows until the reader enters a value (ADR 0012,
        // amended): its prefill where that names a value (#3649); the text
        // written where `$ti.prefill` is read; else not planned.
        prefill: by_planner { text },
        immediateValue: by_planner { text, rendered },
        // The edit being typed and the value it was typed over (a string
        // id), which `updateImmediateValue` writes.
        immediateEdit: by_planner { private, text, written_by_action },
        immediateBase: by_planner { private, written_by_action },
        // Whether a student entered a value, and whether they typed
        // (ADR 0094).
        valueChanged: by_planner { interactive, boolean },
        immediateValueChanged: by_planner { interactive, boolean },
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::INPUT_LABEL_POSITIONS) { rendered },
        // How many characters a reader sees, words and list items its
        // value has, as a text's (#2988).
        numCharacters: by_planner,
        numWords: by_planner,
        numListItems: by_planner,
        // Whether it is a box of several lines, and its sizes in their
        // normal form, `300px` or `50%` (textInput.size, #2995).
        expanded: by_planner { boolean, rendered },
        width: by_planner { text, rendered },
        height: by_planner { text, rendered },
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        // Whether the reader's focus is in it: written by its
        // `focusChanged`, never saved (`Document::save_state`).
        focused: by_planner { written_by_action, boolean },
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        // Where it sits in a graph, as a text's (#4153).
        ..anchor
    }
    combined_props {
        anchor: [anchorX, anchorY],
    }
    // Its value as a text, as the current core's `text` (no port of its own).
    alternate_names { text: value }
    attributes {
        prefill: Content,
        bindValueTo: Ref,
        expanded: OptFlag,
        width: Content,
        height: Content,
    }
    actions {
        updateImmediateValue: update_immediate_value [Edit],
        updateValue: update_value,
        focusChanged: crate::components::inputs::focus_changed [Edit],
    }
    params { VALUE_CHANGED, IMMEDIATE_VALUE_CHANGED, IMMEDIATE_EDIT, IMMEDIATE_BASE, ENTERED, FOCUSED }
    children: Value,
    planner: Plan(plan),
}

/// `value` aliases what a lone `$ref` child names, else what
/// `bindValueTo` names (a child wins); otherwise it is an
/// essential cell holding the id of its `prefill` text (or of ""), as where
/// what it names is in error.
/// Whether a `ty` starts as its `prefill`, as text (#5014).
pub(crate) fn starts_as_prefill(ty: ComponentType) -> bool {
    ty == ComponentType::TextInput
}

pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut attrs = Attrs::of(ctx.record());
    if matches!(attrs.children.value, ChildValue::Reference(p) if ctx.names_error(p)) {
        attrs.children.value = ChildValue::Blank;
    }
    attrs.bindValueTo = attrs.bindValueTo.filter(|&p| !ctx.names_error(p));
    let at_times = super::bound_at_times(ctx, &mut attrs.children, &mut attrs.bindValueTo);
    let element = attrs.children.element.is_some();
    // A prefill naming a value, which the input follows until a value is
    // written to it (#3649).
    let mut follows = None;
    let mut follows_reference = None;
    // One of text and references, `$a there`: what they show, joined.
    let mut follows_joined = None;
    let mut literal_prefill = None;
    // Bound to a `<math>` the build lowers to numbers (`$n+1`): that math as
    // written, which an entry is written through (INTERACTION-1.3).
    let mut lowered = None;
    // Bound to a point: the tuple of its coordinates, inside math.
    let mut point = None;
    let mut of_case = None;
    let mut written = None;
    let value: Wire = match (&attrs.children.value, &attrs.bindValueTo) {
        _ if element => {
            if let Some(error) = ctx.input_as_content() {
                return Err(error);
            }
            return Err(Error::Unsupported(
                "<textInput> with content other than one reference".into(),
            ));
        }
        (ChildValue::Reference(p), _) | (ChildValue::Blank, Some(p)) => {
            let p = *p;
            lowered = lowered_text(ctx, p)?;
            point = point_math(ctx, p)?;
            of_case = Some(p).filter(|&p| is_math_of_a_case(ctx, p));
            match (&lowered, &point) {
                (None, None) if of_case.is_none() => bound_value(ctx, p)?,
                _ => Wire::absent(),
            }
        }
        // Given by its prefill where one is written, so an extend writing
        // its own starts from it, and else shares what it extends holds.
        (ChildValue::Blank, None) => {
            let given = if attrs.prefill.is_some() {
                GivenId::Attr(attr::prefill, 0)
            } else {
                GivenId::Children(0)
            };
            let written = match attrs.prefill.as_ref().map(|v| &v.value) {
                Some(ChildValue::Reference(p)) => {
                    // A line's equation, as a text shows it (REFERENCES-2.2).
                    ctx.read_as_its_equation(*p);
                    follows_reference = Some(*p);
                    String::new()
                }
                // As a `<text>` reads what is written: each run of spaces
                // one space (VALUES-2.10).
                Some(ChildValue::Text { text, .. }) => {
                    crate::components::values::text::one_space_each(text)
                        .unwrap_or_else(|| text.clone())
                }
                Some(ChildValue::Blank) | None => String::new(),
                Some(_) => {
                    follows_joined = attrs.prefill.clone();
                    String::new()
                }
            };
            let id = ctx.intern(&written);
            // A literal prefill a document reads (`$ti.prefill`) is the
            // text written, as the current core reads it.
            if follows_reference.is_none()
                && follows_joined.is_none()
                && crate::compile::name_read("prefill")
            {
                literal_prefill = Some(id);
            }
            Wire::given_text(given, id)
        }
        // Text written in place is a value it is bound to, comes before
        // `bindValueTo`, and can be changed (INTERACTION-1.1, #3634).
        (ChildValue::Text { text, .. }, _) => {
            let id = ctx.intern(text);
            Wire::given_text(GivenId::Children(0), id)
        }
        // Text and references, `hello $x`: what they show, joined, which
        // takes no entry.
        (ChildValue::Math, _) => {
            written = Some(attrs.children.clone());
            Wire::absent()
        }
    };
    let empty = ctx.intern("");
    // Written on it, else an expanded answer's input is expanded
    // (textInput.expanded).
    let follows_flag = match &attrs.expanded {
        Some(_) => ctx.written_attr_nodes("expanded"),
        None => ctx.parent_attr_nodes("expanded"),
    }
    .filter(|nodes| ctx.written_text(nodes).is_none());
    let expanded = match (&attrs.expanded, ctx.written_attr_text("expanded")) {
        // One a value gives: planned as expanded, and as one line while it
        // isn't ([`follow_expanded`]).
        _ if follows_flag.is_some() => true,
        (Some(_), Some(text)) => !text.trim().eq_ignore_ascii_case("false"),
        (Some(_), None) => true,
        (None, _) => ctx.parent_flag("expanded"),
    };
    // A size written as text is read here; one written with a reference
    // where the document runs.
    let literal = |v: &Option<ValueChildren>| match v.as_ref().map(|v| &v.value) {
        Some(ChildValue::Text { text, .. }) => Some(Some(text.clone())),
        Some(ChildValue::Blank) => Some(Some(String::new())),
        Some(_) => None,
        None => Some(None),
    };
    let (width_text, height_text) = (literal(&attrs.width), literal(&attrs.height));
    let width = size(
        ctx,
        "width",
        width_text.clone().flatten().as_deref(),
        expanded,
    );
    let height = size(
        ctx,
        "height",
        height_text.clone().flatten().as_deref(),
        expanded,
    );
    let sizes = Sizes {
        expanded,
        width: ctx.intern(&width),
        height: ctx.intern(&height),
    };
    let full_width = sizes.width;
    let mut wiring = wiring_of(value, empty, sizes);
    let at = Props::PORTS;
    if let Some((spec, math, mut args)) = lowered {
        args[0] = Arg::Own(wiring.hidden(math));
        wiring.replace(at.value, Source::op(spec, args));
    }
    // A point's text, as a math's, which an entry is read back into as
    // math: a tuple of its dimension writes each coordinate, anything else
    // is refused and the point kept (COPIES-1.10, #4979; ADR 0076 §4,
    // amended).
    if let Some(p) = of_case {
        point = Some(super::math_input::bound_math(ctx, &mut wiring, p).source);
    }
    if let Some(math) = point {
        let text = text_of_math(&mut wiring, math);
        wiring.replace(at.value, text);
    }
    if let Some(written) = written {
        let text_of = crate::components::values::text::text_of;
        let n = wiring.n_ports();
        let Some(joined) = ctx.content_joined(&written, &mut wiring, text_of)? else {
            return Err(Error::Unsupported(
                "<textInput> with content that shows in no text".into(),
            ));
        };
        wiring.hold_texts_after(n);
        wiring.replace(at.value, joined);
    }
    // Following its prefill (ADR 0012, amended): the prefill until a value
    // is written, else what was written, held as its own; any write lands
    // there and ends the following (`VecOp::Follow`).
    if let Some(id) = literal_prefill {
        wiring.set_planned([(
            at.prefill,
            Wire::from(Source::Leaf(Leaf::GivenText(Some(id)))),
        )]);
    }
    // A text itself, and any other value the text it shows as (a number, a
    // math, a list).
    if let Some(p) = follows_reference {
        follows = Some(match ctx.entry_kind(&ListEntry::Ref(p)) {
            Some(ValueKind::Text) if !ctx.reads_as_list(p) => Source::reference(p),
            _ => match crate::components::values::text::text_of(ctx, &mut wiring, p) {
                // A value whose kind nothing here tells, an answer's
                // response: as it shows, a text whatever it is.
                Source::Flow(Flow::Alias(Arg::Ref(q, post))) if q == p => {
                    let value = wiring.hidden(Source::Flow(Flow::Alias(Arg::Ref(q, post))));
                    crate::components::values::join(vec![value], false)
                }
                shown => shown,
            },
        });
        // The empty text while a conditional shows nothing (VALUES-1.7).
        if ctx.shows_nothing_at_times(p) {
            follows = follows.map(|s| ctx.or_with_no_case(p, s.into(), None, &mut wiring).source);
        }
    }
    if let Some(written) = follows_joined {
        follows = ctx.content_joined(
            &written,
            &mut wiring,
            crate::components::values::text::text_of,
        )?;
        if follows.is_none() {
            return Err(Error::Unsupported(
                "<textInput> with a prefill that shows in no text".into(),
            ));
        }
    }
    if let Some(prefill) = follows {
        let entered = wiring.param(param::ENTERED, 0.0);
        let held = wiring.hidden_wire(Wire::given_text(GivenId::Children(0), empty));
        wiring.set_planned([(at.prefill, Wire::from(prefill))]);
        wiring.replace(
            at.value,
            Source::vector(VecOp::Follow, vec![entered, at.prefill, held]),
        );
    }
    if let Some(p) = at_times {
        let bound = if is_math_of_a_case(ctx, p) {
            let math = super::math_input::bound_math(ctx, &mut wiring, p);
            text_of_math(&mut wiring, math.source).into()
        } else {
            bound_value(ctx, p)?
        };
        super::bind_at_times(ctx, &mut wiring, at.value, p, bound);
    }
    // Its width while it is one line; its height is what it is either way.
    let one_line = match (&width_text, &attrs.width) {
        _ if follows_flag.is_none() => None,
        (None, Some(written)) => Some(size_followed(ctx, &mut wiring, "width", written, false)?),
        (Some(Some(text)), _) => {
            read_size(text)
                .filter(|&(_, unit)| unit != "%")
                .map(|(v, unit)| {
                    let id = ctx.intern(&format!("{}{unit}", number_text(v)));
                    Source::Leaf(Leaf::GivenText(Some(id)))
                })
        }
        _ => None,
    };
    let mut full = Source::Leaf(Leaf::GivenText(Some(full_width)));
    for (name, text, written, port) in [
        ("width", width_text, &attrs.width, at.width),
        ("height", height_text, &attrs.height, at.height),
    ] {
        if let (None, Some(written)) = (text, written) {
            let source = size_of_reference(ctx, &mut wiring, name, written, expanded)?;
            if name == "width" {
                full = source.clone();
            }
            wiring.replace(port, source);
        }
    }
    if let Some(nodes) = follows_flag {
        follow_expanded(ctx, &mut wiring, &nodes, full, one_line)?;
    }
    // The prefill of one that does not start as it, where a document reads
    // it.
    let bound = attrs.bindValueTo.is_some() || !matches!(attrs.children.value, ChildValue::Blank);
    if attrs.prefill.is_none() && crate::compile::name_read("prefill") {
        let none = Source::Leaf(Leaf::GivenText(Some(empty)));
        wiring.set_planned([(at.prefill, Wire::from(none))]);
    } else if let Some(prefill) = attrs.prefill.as_ref().filter(|_| bound)
        && crate::compile::name_read("prefill")
    {
        let text_of = crate::components::values::text::text_of;
        let shown = match &prefill.value {
            ChildValue::Text { text, .. } => {
                Some(Source::Leaf(Leaf::GivenText(Some(ctx.intern(text)))))
            }
            ChildValue::Reference(p) => Some(text_of(ctx, &mut wiring, *p)),
            _ => ctx.content_joined(prefill, &mut wiring, text_of)?,
        };
        if let Some(shown) = shown {
            wiring.set_planned([(at.prefill, Wire::from(shown))]);
        }
    }
    Ok(wiring)
}

/// A text input's form: whether it is expanded, and its width and height
/// as string ids of their normal form.
pub(crate) struct Sizes {
    pub(crate) expanded: bool,
    pub(crate) width: crate::dast::StrId,
    pub(crate) height: crate::dast::StrId,
}

/// Have a text input planned as expanded, `width` wide, be so only while
/// the flag `nodes` write (`expanded="$b"`) holds, and one line while it
/// doesn't, `one_line` wide, or the default (textInput.expanded,
/// ATTRIBUTES-1.2).
pub(crate) fn follow_expanded(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    nodes: &[crate::dast::NodeId],
    width: Source,
    one_line: Option<Source>,
) -> Result<()> {
    let at = Props::PORTS;
    let on = ctx.condition(nodes, wiring)?;
    wiring.replace(at.expanded, Source::own(on));
    let one = wiring.hidden(Source::constant(1.0));
    let pick = wiring.hidden(Source::computed(OpSpec::Add, vec![one, on]));
    let one_line = one_line.unwrap_or_else(|| {
        let default = ctx.intern(default_size("width", false));
        Source::Leaf(Leaf::GivenText(Some(default)))
    });
    let line = wiring.hidden(one_line);
    let full = wiring.hidden(width);
    let of = Source::vector(VecOp::Choose { n: 2 }, vec![pick, line, full]);
    wiring.replace(at.width, of);
    Ok(())
}

/// The default `name` (`width` or `height`) of a one-line or an expanded
/// input (textInput.size, as decided on #2995).
pub(crate) fn default_size(name: &str, expanded: bool) -> &'static str {
    match (name, expanded) {
        ("width", false) => "100px",
        ("width", true) => "100%",
        _ => "120px",
    }
}

/// Size attribute `name` as written, in its normal form: a length in
/// pixels or em, or a percentage of at most 100% (a warning past it); a
/// size that can't be read is an error at the attribute, and the default
/// is taken. A size that does nothing as written is a warning at it
/// (DIAGNOSTICS-2.8): a height on a one-line input, a percentage height,
/// and a percentage width on a one-line input, which are ignored.
fn size(ctx: &mut PlanCtx<'_, '_>, name: &str, written: Option<&str>, expanded: bool) -> String {
    let default = default_size(name, expanded).to_string();
    let Some(text) = written else {
        return default;
    };
    // As if not written: an extend's, a copy's or a copyWithState's is
    // its source's (REFERENCES-1.5, #5092), else the default.
    let unwritten = |ctx: &mut PlanCtx<'_, '_>, default: String| {
        ctx.extend_attr_text(name)
            .and_then(|source| read_size(&source))
            .filter(|&(v, unit)| unit != "%" || (name == "height") != expanded && v <= 100.0)
            .map_or(default, |(v, unit)| format!("{}{unit}", number_text(v)))
    };
    let Some((v, unit)) = read_size(text) else {
        ctx.error_not_boxing(&Error::BadSize {
            attr: name.into(),
            text: text.into(),
        });
        return unwritten(ctx, default);
    };
    if name == "height" && !expanded {
        height_ignored(ctx);
    }
    // A percentage height, or a percentage width on a one-line input, is
    // a share of nothing fixed: it does nothing, a warning, and is ignored
    // (textInput.size).
    // A percentage height can't be used: the page grows to fit what it
    // holds, so there is nothing for it to be a share of. An error at it,
    // read as not written (textInput.size, #5234).
    if unit == "%" && name == "height" && expanded {
        ctx.error_at_attribute(
            name,
            "doenet-e0110",
            &format!(
                "The `{name}` attribute is `{}`, a percentage, which can't be used: the page grows to fit what it holds, so there is nothing for the height to be a share of. It is read as not written.",
                text.trim()
            ),
            &[("attribute", name.into()), ("value", text.trim().into())],
        );
        return unwritten(ctx, default);
    }
    // A percentage width on a one-line input does nothing: its line closes
    // around the input. A warning, and it is ignored.
    if unit == "%" && name == "width" && !expanded {
        ctx.warn_at_attribute(
            name,
            "doenet-w0269",
            &share_of_a_line(name, text.trim()),
            &[("attribute", name.into()), ("value", text.trim().into())],
        );
        return default;
    }
    // More than all the space available: an error, read as not written.
    if unit == "%" && v > 100.0 {
        ctx.error_at_attribute(
            name,
            "doenet-e0109",
            &format!(
                "The `{name}` attribute is `{}`, more than all the space available, which can't be used: it is read as not written.",
                text.trim()
            ),
            &[("attribute", name.into()), ("value", text.trim().into())],
        );
        return unwritten(ctx, default);
    }
    format!("{}{unit}", number_text(v))
}

/// The message at a percentage width, `text`, on a one-line input.
fn share_of_a_line(name: &str, text: &str) -> String {
    format!(
        "The `{name}` attribute is `{text}`, a percentage, which does nothing on a one-line input: its line closes around the input, so there is nothing for the width to be a share of. It is ignored."
    )
}

/// A `height` on a one-line input, which is drawn one line tall: a
/// warning at it (DIAGNOSTICS-2.8).
fn height_ignored(ctx: &mut PlanCtx<'_, '_>) {
    ctx.warn_at_attribute(
        "height",
        "doenet-w0217",
        "The `height` attribute is ignored: a `<textInput>` reads it only when `expanded` is `true`, and here `expanded` is `false`",
        &[
            ("attribute", "height".into()),
            ("componentType", "textInput".into()),
            ("mode", "expanded".into()),
            ("values", "`true`".into()),
            ("value", "false".into()),
            (
                "written",
                ctx.written_attr_text("expanded").is_some().to_string(),
            ),
        ],
    );
}

/// Size attribute `name` written with a reference (`width="$t.width"`):
/// what it reads, in its normal form, read where the document runs
/// (`SymKind::SizeText`), else the default, with no diagnostic, as the
/// value can change (textInput.size, VALUES-1.1). A height on a one-line
/// input is warned of, as a literal one is.
fn size_of_reference(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    name: &str,
    written: &ValueChildren,
    expanded: bool,
) -> Result<Source> {
    if name == "height" && !expanded {
        height_ignored(ctx);
    }
    // One the DoenetML fixes through its references (`width="$neg px"` of
    // a number written as -20) that is no size: a warning at it, and the
    // default is used (DIAGNOSTICS-2.2, #5253).
    // So is one that is a size but can't be used there, a share of more
    // than all the space or of nothing fixed, which `size` reports written.
    if let Some(fixed) = ctx.attr_fixed_text(name) {
        // Arithmetic is the number it computes; a `%` is a unit.
        let computed = (!fixed.contains('%'))
            .then(|| crate::compile::constant_math(fixed.trim()))
            .flatten()
            .map(|v| v.to_string());
        let fixed = computed.as_deref().unwrap_or(fixed.trim());
        let warning = match read_size(fixed) {
            None => Some((
                "cells-bad-size",
                Error::BadSize {
                    attr: name.into(),
                    text: fixed.into(),
                }
                .to_string(),
            )),
            Some((_, "%")) if name == "height" && expanded => Some((
                "doenet-w0269",
                format!(
                    "The `{name}` attribute is `{fixed}`, a percentage, which does nothing: the page grows to fit what it holds, so there is nothing for the height to be a share of. It is ignored."
                ),
            )),
            Some((_, "%")) if name == "width" && !expanded => {
                Some(("doenet-w0269", share_of_a_line(name, fixed)))
            }
            Some((v, "%")) if name == "width" && v > 100.0 => Some((
                "doenet-w0220",
                format!(
                    "The `{name}` attribute is `{fixed}`, more than all the space available, so it is read as `100%`."
                ),
            )),
            Some(_) => None,
        };
        if let Some((code, message)) = warning {
            let args = [("attribute", name.into()), ("value", fixed.into())];
            ctx.warn_at_attribute(name, code, &message, &args);
        }
    }
    size_followed(ctx, wiring, name, written, expanded)
}

/// What size attribute `name`, written with a reference, reads as the
/// document runs ([`size_of_reference`]).
fn size_followed(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    name: &str,
    written: &ValueChildren,
    expanded: bool,
) -> Result<Source> {
    let text = crate::components::values::text::size_written(ctx, wiring, written)?;
    let text = wiring.hidden_wire(text);
    let default = ctx.intern(default_size(name, expanded));
    let default = wiring.hidden(Source::constant_text(default));
    Ok(Source::computed(
        OpSpec::Sym(crate::program::SymKind::SizeText {
            // a share of the width an expanded input fills
            percent: name == "width" && expanded,
        }),
        vec![text, default],
    ))
}

/// Size attribute `name` as written, in its normal form (`120px`), for a
/// size with no percentage (a math input's `minWidth`, mathInput.min-width):
/// one that can't be read, is negative or is a percentage is an error at
/// the attribute, and `default` is taken.
pub(crate) fn length(
    ctx: &mut PlanCtx<'_, '_>,
    name: &str,
    written: Option<&str>,
    default: &str,
) -> String {
    let Some(text) = written else {
        return default.into();
    };
    match read_size(text) {
        Some((v, unit)) if unit != "%" => format!("{}{unit}", number_text(v)),
        _ => {
            ctx.error_not_boxing(&Error::BadSize {
                attr: name.into(),
                text: text.into(),
            });
            default.into()
        }
    }
}

pub(crate) use crate::program::text_ops::read_size;
use crate::program::text_ops::size_number_text as number_text;

/// What reference `p` binds the input to: the component it names, or,
/// for one with no value of its own, what it stands in as (a group of
/// one's component, a conditional's chosen one; ADR 0076 §5). A group that
/// stands in as no component is refused with `cells-no-default-prop`: the
/// input would alias a value its type doesn't have. Any other is bound as
/// it is, which linking refuses as a value that doesn't fit.
fn bound(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Result<RefId> {
    // The text of a name that is a latex in one branch (#5615).
    let Some(ty) = ctx.reference_type(p).ok().flatten() else {
        ctx.read_as_its_equation(p);
        return Ok(p);
    };
    // A `<latex>` is its LaTeX, a text, though math reads its math
    // (latex.change, #5506).
    if let Some(q) = crate::components::containers::layout::text_of_latex(ctx, p) {
        return Ok(q);
    }
    if ty.default_prop().is_some() {
        ctx.read_as_its_equation(p);
        return Ok(p);
    }
    match ctx.stand_in(p) {
        Some(q) => {
            ctx.read_as_its_equation(q);
            Ok(q)
        }
        None if ty.plays(crate::components::Role::Group) => {
            Err(Error::NoDefaultProp(ctx.ref_shown(p)))
        }
        None => Ok(p),
    }
}

/// The cells `names` of the component `q` names whole, of type `ty`, that
/// its text is made of. A display setting is read as it is given, where a
/// reference to it (`$m.displayDigits`) reads its default. An entry of a
/// list has the settings' defaults.
fn shown_by(
    ctx: &mut PlanCtx<'_, '_>,
    q: RefId,
    ty: ComponentType,
    names: &[&'static str],
) -> Result<Vec<Arg>> {
    let whole = ctx.ref_elem_type(q) == Some(ty);
    let port = |name| (ty.prop_index(name).filter(|_| whole)).and_then(|k| u16::try_from(k).ok());
    names
        .iter()
        .map(|&name| match port(name) {
            _ if matches!(name, "expr" | "value") => ctx.reference_prop(q, name),
            Some(at) => Ok(Arg::Ref(q, crate::compile::ir::Sel::Port(at))),
            None => Ok(Arg::Const(NO_VALUE)),
        })
        .collect()
}

/// The text of the `<math>` named whole by `p` that the build lowers to
/// numbers: how it is made, the math as written, and the inputs, whose
/// first is the math's cell. None for any other referent.
fn lowered_text(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Result<Option<(OpSpec, Source, Vec<Arg>)>> {
    let q = bound(ctx, p)?;
    if ctx.ref_prop_name(q).is_some()
        || ctx.reference_type(q).ok().flatten() != Some(ComponentType::Math)
    {
        return Ok(None);
    }
    let Some(math) = ctx.lowered_math(q) else {
        return Ok(None);
    };
    let args = shown_by(
        ctx,
        q,
        ComponentType::Math,
        crate::components::derived::MATH_SHOWN,
    )?;
    let spec = OpSpec::Sym(crate::program::SymKind::MathText {
        latex: false,
        number: false,
        rounded: false,
        plain: false,
    });
    Ok(Some((spec, math, args)))
}

/// The tuple of the coordinates of the point named whole by `p`, inside
/// math (ADR 0089), as a math input bound to it holds it. None for any
/// other referent.
fn point_math(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Result<Option<Source>> {
    let q = bound(ctx, p)?;
    if ctx.ref_prop_name(q).is_some()
        || ctx.entry_kind(&ListEntry::Ref(q)) != Some(ValueKind::Point)
    {
        return Ok(None);
    }
    let reference = Source::reference(q);
    Ok(ctx
        .operand_expr(&reference)
        .map(|id| Source::Flow(Flow::MathHandle(id, crate::program::Post::None))))
}

/// Whether reference `p` names a conditional whose cases each show a math.
fn is_math_of_a_case(ctx: &PlanCtx<'_, '_>, p: RefId) -> bool {
    ctx.case_may_be_none(p).is_some() && ctx.ref_kind(p) == Some(ValueKind::Math)
}

/// The text of `math`, as it shows with no display setting written, which an
/// entry is read back into.
fn text_of_math(wiring: &mut ElemWiring, math: Source) -> Source {
    let math = Arg::Own(wiring.hidden(math));
    let mut args = vec![math, math];
    args.extend((2..crate::components::derived::MATH_SHOWN.len()).map(|_| Arg::Const(NO_VALUE)));
    let spec = OpSpec::Sym(crate::program::SymKind::MathText {
        latex: false,
        number: false,
        rounded: false,
        plain: false,
    });
    Source::op(spec, args)
}

/// The text of the value reference `p` names, which a text written to it
/// changes, as an input bound to it (a spreadsheet's `<cell>$n</cell>`).
/// None for a number or a math of a type not told here (a repeat's `$v`).
pub(crate) fn text_written_through(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: RefId,
) -> Result<Option<Wire>> {
    use ComponentType::{Integer, Math, Number};
    if matches!(ctx.ref_kind(p), Some(ValueKind::Number | ValueKind::Math))
        && !matches!(
            ctx.reference_type(p).ok().flatten(),
            Some(Number | Integer | Math)
        )
    {
        return Ok(None);
    }
    match lowered_text(ctx, p)? {
        Some((spec, math, mut args)) => {
            if let Some(first) = args.first_mut() {
                *first = Arg::Own(wiring.hidden(math));
            }
            Ok(Some(Source::op(spec, args).into()))
        }
        None => bound_value(ctx, p).map(Some),
    }
}

/// The input's value bound by reference `p` ([`bound`]): a number, an
/// integer or a math named whole is bound by its text, as its `text`
/// writes it, which an entry is read back into: as a number's content, or
/// as math in text notation, one that is neither refused (#3613). A
/// boolean is bound by its word (#3552). A choice input that selects
/// several, by the texts chosen, joined by commas, and an entry chooses
/// those it names (choiceInput.write, #3695). Any other aliases what it
/// names.
fn bound_value(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Result<Wire> {
    use crate::components::derived::{MATH_SHOWN, NUMBER_SHOWN, NUMBER_SHOWN_NEVER_BLANK};
    let q = bound(ctx, p)?;
    // What the case shown of a conditional is, too (#5970).
    let case = ctx.case_may_be_none(q).is_some();
    let whole = case || ctx.ref_prop_name(q).is_none();
    // A boolean, by its word (#3552).
    if ctx.ref_kind(q) == Some(ValueKind::Boolean) {
        let word = OpSpec::Sym(crate::program::SymKind::BooleanWord { local: None });
        return Ok(Source::op(word, vec![Arg::Ref(q, crate::compile::ir::Sel::Whole)]).into());
    }
    if let Some(chosen) = ctx.chosen_texts(q) {
        return Ok(chosen.into());
    }
    let ty = match ctx.ref_kind(q).filter(|_| case) {
        Some(ValueKind::Number) => Some(ComponentType::Number),
        _ => ctx.reference_type(q).ok().flatten(),
    };
    let (ty, number, names) = match ty {
        Some(ty @ ComponentType::Number) if whole => (ty, true, NUMBER_SHOWN),
        Some(ty @ ComponentType::Integer) if whole => (ty, true, NUMBER_SHOWN_NEVER_BLANK),
        Some(ty @ ComponentType::Math) if whole => (ty, false, MATH_SHOWN),
        _ => return Ok(Source::reference(q).into()),
    };
    let args = shown_by(ctx, q, ty, names)?;
    let spec = OpSpec::Sym(crate::program::SymKind::MathText {
        latex: false,
        number,
        rounded: false,
        plain: false,
    });
    Ok(Source::op(spec, args).into())
}

/// A text input's wiring from its `value`: the edit, the value it was
/// typed over, and `immediateValue` choosing between them. `empty` is the
/// string id of "", the edit before any is typed. The implicit input of a
/// text answer is planned with it too (ADR 0067).
pub(crate) fn wiring_of(value: Wire, empty: crate::dast::StrId, sizes: Sizes) -> ElemWiring {
    let mut wiring = ElemWiring::of(ComponentType::TextInput);
    let at = Props::PORTS;
    // 2 (the edit) while it was typed over the current value, else 1;
    // typed over a missing value too, which no NaN equals (#3695).
    let current = wiring.hidden(Source::computed(
        OpSpec::Same,
        vec![at.immediateBase, at.value],
    ));
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, current, 1.0));
    let count = |by: SplitBy| {
        Wire::computed(
            OpSpec::Sym(crate::program::SymKind::SplitCount { by }),
            vec![at.value],
        )
    };
    wiring.set_planned(Planned {
        value,
        // Planned by the caller where the prefill names a value.
        prefill: Wire::absent(),
        immediateValue: Source::vector(
            VecOp::Choose { n: 2 },
            vec![pick, at.value, at.immediateEdit],
        )
        .into(),
        immediateEdit: Wire::given_text(GivenId::Param(param::IMMEDIATE_EDIT), empty),
        // No string id: no edit yet.
        immediateBase: Wire::param(param::IMMEDIATE_BASE, NO_EDIT),
        valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
        focused: Wire::param(param::FOCUSED, 0.0),
        immediateValueChanged: Wire::param(param::IMMEDIATE_VALUE_CHANGED, 0.0),
        numCharacters: count(SplitBy::Character),
        numWords: count(SplitBy::TextWord),
        numListItems: count(SplitBy::ListItem),
        expanded: Source::constant(f64::from(u8::from(sizes.expanded))).into(),
        width: Source::Leaf(Leaf::GivenText(Some(sizes.width))).into(),
        height: Source::Leaf(Leaf::GivenText(Some(sizes.height))).into(),
    });
    wiring
}

/// `updateImmediateValue(text)`: the edit, a typed text
/// (`Document::typed_text`), typed over the current value.
fn update_immediate_value(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    let Some(&text) = args.first() else {
        return Vec::new();
    };
    vec![
        view.request(at.immediateEdit, text),
        view.request(at.immediateBase, view.value(at.value)),
        view.request(at.immediateValueChanged, 1.0),
    ]
}

/// `updateValue`: the edit entered, `value` set to it, when it was typed
/// over the current value and differs from it, by content (a typed text
/// has an id of its own, ADR 0121). Read from the edit and its base,
/// which are state: `immediateValue` may not be computed (a pruned load).
fn update_value(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    let edit = view.value(at.immediateEdit);
    let (base, value) = (view.value(at.immediateBase), view.value(at.value));
    // Typed over a missing value (an entry past a list's, #3695): a
    // request keeps no NaN's bits, so any NaN is the same base.
    let typed_over = base.to_bits() == value.to_bits() || (base.is_nan() && value.is_nan());
    if !typed_over {
        return Vec::new();
    }
    // An entry equal to the value changes nothing, but is an entry: an
    // input following its prefill follows it no more (INTERACTION-1.8),
    // as the write lands in what it holds (`VecOp::Follow`). Any other's
    // edit is done with, and triggers nothing.
    if view.text(at.immediateEdit) == view.text(at.value) {
        let mut out = vec![view.request(at.immediateBase, NO_EDIT)];
        if !view.value(at.prefill).is_nan() {
            out.push(view.request(at.value, edit));
        }
        return out;
    }
    // The edit is done with: its base is `NO_EDIT`, which no value is (as at
    // load), so `immediateValue` is `value` again: the edit where the
    // request lands, what was there where it is refused (a value that
    // does not run backward snaps back, as on the current core).
    vec![
        view.request(at.value, edit),
        view.request(at.immediateBase, NO_EDIT),
        view.request(at.valueChanged, 1.0),
        view.request(at.immediateValueChanged, 1.0),
    ]
}

#[cfg(all(test, feature = "testing"))]
#[path = "text_input.spec.rs"]
mod spec;

#[cfg(test)]
mod size_tests {
    use super::read_size;

    /// A size reads as pixels, a percentage or em; `in`, `cm`, `mm` and
    /// `pt` convert at CSS's ratios; a negative or unreadable one is none
    /// (textInput.size).
    #[test]
    fn a_size_reads_in_its_units() {
        assert_eq!(read_size("300"), Some((300.0, "px")));
        assert_eq!(read_size(" 300px "), Some((300.0, "px")));
        assert_eq!(read_size("50%"), Some((50.0, "%")));
        assert_eq!(read_size("2in"), Some((192.0, "px")));
        assert_eq!(read_size("36pt"), Some((48.0, "px")));
        assert_eq!(read_size("10em"), Some((10.0, "em")));
        assert_eq!(read_size("-20px"), None);
        assert_eq!(read_size("abc"), None);
        assert_eq!(read_size("3furlongs"), None);
        assert_eq!(read_size("600 pixels"), Some((600.0, "px")));
        assert_eq!(read_size("6IN"), Some((576.0, "px")));
        assert_eq!(read_size("1e2px"), Some((100.0, "px")));
        assert_eq!(read_size("wide"), None);
    }
}
