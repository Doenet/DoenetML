//! Inputs, answers and buttons as the viewer is sent them: their labels,
//! where a label sits, their values and the credit an input shows, and
//! the order a shuffled widget shows its items in (#3307). The bridge's
//! contracts for them (`contracts.ts`), ported.

use serde_json::Value;

use crate::dast::NodeId;
use crate::document::{Child, CompIdx, Document};

use super::elements::{Props, props};
use super::read::{
    BLANK, Reader, children_of_type, described_by, hidden_by_hide, is_tag, kept_child, list_cells,
    prop_cell,
};
use super::values::{embedded_input, is_display_math, stands_as_shown};

/// What a button is sent: its click, its label, its style.
pub(crate) fn button_props(r: &mut Reader<'_>, c: CompIdx, click: &str) -> Props {
    let label = label(r, c);
    let has_latex = label_has_latex(&label);
    let mut out = props([
        ("clickAction", click.into()),
        ("label", label.into()),
        ("labelHasLatex", has_latex.into()),
        ("disabled", r.bool(c, "disabled").into()),
        // The style DoenetViewer fills it with (its `highContrastColor`).
        ("selectedStyle", Value::Object(super::graph::style_of(r, c))),
    ]);
    // Its `<label>`, drawn as the button's text, as an input's.
    label_element(r, c, &mut out);
    out
}

pub(crate) fn answer_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let mut out = answer_check_props(r, c);
    // Its label, as the current core sends it, for an exporter to print
    // before its inputs; the prototype draws an answer's label on the
    // input it makes.
    let text = label(r, c);
    out.insert("label".into(), text.into());
    label_element(r, c, &mut out);
    description_element(r, c, &mut out);
    // Its short description, which its one input shows too (#4249).
    out.insert(
        "shortDescription".into(),
        super::rest::short_description(r, c).into(),
    );
    // Written `inline`, it flows with the sentence whatever input it holds,
    // as the current core's answer does (answerChecksTag: an inline answer
    // holding a block choice input).
    out.insert("inline".into(), flag_through(r.doc, c, "inline").into());
    out
}

/// Flag `name` as written on `c`, else on what it shows again: an extend
/// or a copy is drawn as its source is, unless it says otherwise.
fn flag_through(doc: &Document, c: CompIdx, name: &str) -> bool {
    super::graph::flag_or(doc, c, name, false)
}

/// The label an answer's button shows where correctness is hidden: its
/// own label, as the core resolves it, else `Submit Response`
/// (answer.submit-label). The core's `submitLabel` is `Check Work` for one
/// with no label written and correctness shown by the document; a host
/// hiding correctness (a display flag) wants the other default.
fn no_correctness_label(r: &mut Reader<'_>, c: CompIdx) -> String {
    let label = r.text(c, "submitLabel");
    let written = r.doc.attr_through(c, "submitLabel").is_some()
        || r.doc.attr_through(c, "submitLabelNoCorrectness").is_some();
    if !written && label == r.word("answer-submit-label", "Check Work") {
        r.word("answer-submit-label-no-correctness", "Submit Response")
    } else {
        label
    }
}

fn answer_check_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let mut out = answer_button_props(r, c);
    // Its credit by attempt, which its button shows ("Max credit
    // available"), as the current core's (CORE-REQUESTS row 252): none
    // reduced without `creditByAttempt`.
    let reduced = prop_cell(r.doc, c, "creditIsReducedByAttempt").is_some()
        && r.bool(c, "creditIsReducedByAttempt");
    out.insert("creditIsReducedByAttempt".into(), reduced.into());
    for (name, none) in [
        ("numIncorrectSubmissions", 0.0),
        ("creditFactorUsed", 1.0),
        ("nextCreditFactor", 1.0),
    ] {
        let v = match prop_cell(r.doc, c, name) {
            Some(_) if reduced => r.num(c, name),
            _ => none,
        };
        out.insert(name.into(), v.into());
    }
    out
}

/// Whether answer `c`'s button sits with its one input: as its plan has it,
/// but where what is chosen as the document runs or loads (the case shown of
/// a `<conditionalContent>`, a repeat's iterations, a select's picks) holds
/// some, by the inputs it has now, which the plan doesn't count.
fn one_input_checks(r: &mut Reader<'_>, c: CompIdx) -> bool {
    fn count(r: &mut Reader<'_>, c: CompIdx, chosen: &mut bool) -> usize {
        let doc = r.doc;
        let mut n = 0;
        for k in doc.component_children(c) {
            let ty = doc.component_type(k);
            match ty.tag() {
                _ if ty.response().is_some() => n += 1,
                "award" | "considerAsResponses" | "answer" => {}
                "conditionalContent" | "repeat" | "repeatForSequence" | "select" => {
                    *chosen = true;
                    if stands_as_shown(r, k) {
                        n += count(r, k, chosen);
                    }
                }
                "case" if !stands_as_shown(r, k) => {}
                _ => n += count(r, k, chosen),
            }
        }
        n
    }
    let mut chosen = false;
    let n = count(r, c, &mut chosen);
    if chosen {
        n == 1 && !r.bool(c, "delegateCheckWorkToAncestor")
    } else {
        r.bool(c, "delegateCheckWorkToInput")
    }
}

fn answer_button_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let to_input = one_input_checks(r, c);
    let to_ancestor = r.bool(c, "delegateCheckWorkToAncestor");
    props([
        ("creditAchieved", r.num(c, "credit").into()),
        ("numSubmissions", r.num(c, "numSubmissions").into()),
        // Section-wide check work (ADR 0097).
        ("justSubmitted", r.bool(c, "justSubmitted").into()),
        ("numAttemptsLeft", r.num(c, "numAttemptsLeft").into()),
        ("disabled", r.bool(c, "disabled").into()),
        // Whether it shows correctness and colors its inputs
        // (answer.show-correctness, answer.color-correctness).
        ("showCorrectness", r.bool(c, "showCorrectness").into()),
        ("colorCorrectness", r.bool(c, "colorCorrectness").into()),
        ("delegateCheckWork", (to_ancestor || to_input).into()),
        // Whether it draws a check-work button: none when the document
        // submits by itself (`autoSubmit`), as the current core's
        // `suppressCheckWork` and a matching's `showCheckWork`.
        ("showCheckWork", (!r.doc.auto_submit()).into()),
        // Its button then sits with its one input, compact unless the
        // input takes a block of its own.
        ("delegateCheckWorkToInput", to_input.into()),
        // Its button's label (answer.submit-label): one written (or
        // inherited) is used whether correctness is shown or not; the
        // default where the host hides correctness, which the core does
        // not see, is `Submit Response`.
        ("submitLabel", r.text(c, "submitLabel").into()),
        (
            "submitLabelNoCorrectness",
            no_correctness_label(r, c).into(),
        ),
        (
            "forceFullCheckWorkButton",
            flag_through(r.doc, c, "forceFullCheckWorkButton").into(),
        ),
        (
            "forceSmallCheckWorkButton",
            flag_through(r.doc, c, "forceSmallCheckWorkButton").into(),
        ),
    ])
}

pub(crate) fn slider_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let kind = r.doc.component_type(c).slider_kind();
    let texts = kind == "text";
    let value: serde_json::Value = if texts {
        r.text(c, "value").into()
    } else {
        r.num(c, "value").into()
    };
    let mut out = props([
        ("from", r.num(c, "from").into()),
        ("to", r.num(c, "to").into()),
        ("step", r.num(c, "step").into()),
        ("value", value.clone()),
    ]);
    presentation(r, c, &mut out);
    // The values written in it (slider.items), in order, and where it is
    // among them, from 0 (where among its steps, for a slider of `from`,
    // `to` and `step`, which has none).
    // Of a range, its values are the renderer's own, from its from, to and
    // step, and no cells of a pruned load.
    let items = if r.doc.component_type(c).item_child().is_some() {
        super::matching::sequence(r, c, "items")
    } else {
        Vec::new()
    };
    let doc = r.doc;
    let items: serde_json::Value = if texts {
        items
            .iter()
            .map(|&id| doc.text_of(id).unwrap_or("").to_string())
            .collect::<Vec<_>>()
            .into()
    } else {
        items.into()
    };
    out.insert("index".into(), r.num(c, "index").into());
    out.insert("items".into(), items);
    out.insert("type".into(), kind.into());
    // Its value as written beside it: a number rounded by its display
    // settings.
    let shown = if texts {
        value
    } else {
        let display = r.display(c);
        display.round_number(r.num(c, "value")).into()
    };
    out.insert("valueForDisplay".into(), shown);
    // How it is drawn (#3348): ticks and their labels, previous and next
    // buttons, and its value beside it, by the current core's defaults.
    for (name, fallback) in [
        ("showTicks", true),
        ("showControls", false),
        ("showValue", true),
        ("rotateTickLabels", false),
    ] {
        out.insert(
            name.into(),
            super::graph::flag_or(r.doc, c, name, fallback).into(),
        );
    }
    // Its width as its renderer draws it (`sizeToCSS`), 300 pixels unless
    // written as a length or a percentage (slider.drawn).
    let width = r
        .doc
        .attr_through(c, "width")
        .and_then(|text| crate::components::inputs::text_input::read_size(&text))
        .filter(|&(_, unit)| unit != "em")
        .unwrap_or((300.0, "px"));
    out.insert(
        "width".into(),
        serde_json::json!({ "size": width.0, "isAbsolute": width.1 == "px" }),
    );
    out
}

pub(crate) fn number_input_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let mut out = props([("value", r.num(c, "value").into())]);
    presentation(r, c, &mut out);
    out
}

/// The value's `latex` as its editor's own would write it: a word is its
/// letters, not an `\operatorname`, and it holds no `\,` (the current
/// core's `stripLatex`).
fn as_typed(latex: &str) -> String {
    let latex = latex.replace("\\,", "");
    let mut parts = latex.split("\\operatorname{");
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        match part.split_once('}') {
            Some((word, rest)) if !word.contains('{') => {
                out.push_str(word);
                out.push_str(rest);
            }
            _ => {
                out.push_str("\\operatorname{");
                out.push_str(part);
            }
        }
    }
    out
}

/// The least width of a math input's box that the size `text` says, as its
/// renderer takes it: a number of pixels, or a multiple of the font size as
/// written (`10em`). None for one that is neither (#2995, #5192).
pub(super) fn least_width(text: &str) -> Option<Value> {
    match crate::components::inputs::text_input::read_size(text)? {
        (w, "px") => Some(w.into()),
        (_, "em") => Some(text.trim().into()),
        _ => None,
    }
}

/// What the student typed comes back as the expression the core parsed
/// it to, as text and as LaTeX (or the number, for a math input bound to
/// one), with the LaTeX the field is given (#3359).
pub(crate) fn math_input_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let expr = prop_cell(r.doc, c, "expr");
    let handle = expr.map_or(f64::NAN, |cell| r.cell(cell));
    let value = r.num(c, "value");
    // LaTeX being typed (#3359), while the input still holds what it was
    // typed over: the expression typed, and the field's own LaTeX
    // (`rawRendererValue`) as typed, so MathQuill is not rewritten under
    // the cursor.
    let typing = r
        .typed
        .clone()
        .filter(|t| t.base.to_bits() == handle.to_bits());
    // As text, and as LaTeX for an editor that draws math (#3391).
    // `prefillLatex` is shown as written until a student enters a value
    // or types (#2996).
    let untouched = prop_cell(r.doc, c, "valueChanged").is_none_or(|k| r.cell(k) != 1.0)
        && prop_cell(r.doc, c, "immediateValueChanged").is_none_or(|k| r.cell(k) != 1.0);
    // A reference there shows the LaTeX the element it names writes: an
    // `<m>`'s as written, a `<math>`'s (#2996).
    // An extend shows its source's: it starts from none of its own
    // (REFERENCES-1.9).
    let source = r.doc.extended_source(c);
    let named_latex = |r: &mut Reader<'_>| {
        let at = crate::components::inputs::math_input::PREFILL_LATEX;
        let k = r.doc.components.linked(source, at).next()?;
        if is_display_math(r.doc, k) {
            Some(r.md_latex(k))
        } else if is_tag(r.doc, k, "math") {
            Some(r.math_latex(k))
        } else if matches!(
            r.doc.component_type(k).text_kind(),
            Some(crate::components::TextKind::Text(_))
        ) {
            // A text's, as it is (`prefillLatex="$ti"`).
            Some(r.text(k, "value"))
        } else {
            None
        }
    };
    // So does one followed, while the input holds what it is read as.
    let followed_latex = |r: &mut Reader<'_>| {
        r.doc.attr_text(c, "removeStrings")?;
        let mut cell = |name| r.kept_prop(c, name);
        let (prefill, held) = (cell("prefill")?, cell("expr")?);
        r.doc.followed_prefill_latex(c, prefill, held)
    };
    // A literal prefill holding a string `removeStrings` takes out shows
    // as written too, its value that LaTeX read as an entry (#2996).
    let own_latex = !r.doc.overrules_latex(source);
    let prefill_latex = match r.doc.attr_text(source, "prefillLatex") {
        Some(text) if own_latex => Some(text),
        _ => named_latex(r)
            .filter(|_| own_latex)
            .or_else(|| r.doc.prefill_shown_latex(source))
            .or_else(|| followed_latex(r)),
    }
    .filter(|_| untouched && typing.is_none());
    // Its value shows rounded by its display settings, 10 significant
    // digits and no small number as zero where it writes none, as the
    // current core's math input (#3630).
    let display = {
        let mut d = r.display(c);
        let unwritten = |r: &mut Reader<'_>, name: &str| {
            prop_cell(r.doc, c, name).is_none_or(|k| r.cell(k).is_nan())
        };
        if unwritten(r, "displayDigits") && unwritten(r, "displayDecimals") {
            d.digits = 10.0;
        }
        if unwritten(r, "displaySmallAsZero") {
            d.small_as_zero = 0.0;
        }
        d
    };
    // Its box, and its LaTeX, leave a blank empty for the reader to fill
    // (`()/x`), as an editor holds it.
    let in_box = crate::sym::Display {
        show_blanks: false,
        ..display
    };
    let editing = if expr
        .is_some_and(|k| r.doc.value_types.get(k.index()) == Some(&crate::program::ValueType::Math))
    {
        prop_cell(r.doc, c, "immediateValue").filter(|&cell| {
            let v = r.cell(cell);
            !v.is_nan() && v.to_bits() != handle.to_bits()
        })
    } else {
        // Bound to a number: the edit, while it is over that number.
        prop_cell(r.doc, c, "immediateBase")
            .filter(|&cell| {
                let base = r.cell(cell);
                base == value || (base.is_nan() && value.is_nan())
            })
            .and_then(|_| prop_cell(r.doc, c, "immediateEdit"))
    };
    let (text, latex) = match (&typing, expr) {
        _ if prefill_latex.is_some() => {
            let l = prefill_latex.clone().unwrap_or_default();
            (l.clone(), l)
        }
        (Some(t), _) if !t.handle.is_nan() => r.doc.handle_text_latex(t.handle),
        // An edit typed and not entered (`updateImmediateValue`, its
        // `immediateValue` while it is typed over the current
        // expression): the box shows it as typed, the LaTeX the bridge
        // sent, unrounded and even where it can't be read, as the current
        // core's does (#3627); else as read.
        (None, _) if let Some(cell) = editing => match r.text(c, "typedLatex") {
            typed if !typed.is_empty() => (typed.clone(), typed),
            _ => (
                r.doc.display_plain_text(cell, &display),
                r.doc.display_latex(cell, &in_box),
            ),
        },
        (_, Some(cell)) if !handle.is_nan() => (
            r.doc.display_plain_text(cell, &display),
            r.doc.display_latex(cell, &in_box),
        ),
        // NaN shows an empty box, unless `hideNaN` is false (#2996); the
        // blank shows one whatever it is.
        _ if value.is_nan()
            && !crate::program::is_missing(value)
            && !super::graph::flag_or(r.doc, c, "hideNaN", true) =>
        {
            ("NaN".to_string(), "NaN".to_string())
        }
        _ if value.is_nan() => (String::new(), String::new()),
        // Bound to a number: rounded as its own display settings ask, as
        // a math is (mathInput.display).
        _ => (
            display.number_text(value),
            r.number_shown_latex(value, &in_box),
        ),
    };
    // Why the LaTeX typed did not parse, shown in its preview
    // (CORE-REQUESTS row 37).
    let error = typing.as_ref().and_then(|t| t.error.clone());
    // With nothing being typed, the LaTeX typed last, which the input
    // saves, while its value is still the edit it was typed as: after a
    // reload too, the field as the student typed it (CORE-REQUESTS row
    // 92). Once its value changes otherwise, the value's own LaTeX.
    // Unless its display settings round a number in it: then the value's
    // own LaTeX, rounded, as the current core's box shows after an entry
    // (`mathInput.box`, #3630).
    // Padding and the notation are not rounding: the box keeps what was
    // typed under `padZeros` and `avoidScientificNotation` (#3603).
    let rounds = expr.is_some_and(|cell| {
        !handle.is_nan() && {
            let shown = crate::sym::Display {
                pad_zeros: false,
                avoid_scientific_notation: false,
                ..display
            };
            let full = crate::sym::Display {
                digits: 17.0,
                decimals: f64::NAN,
                small_as_zero: 0.0,
                ..shown
            };
            r.doc.display_plain_text(cell, &shown) != r.doc.display_plain_text(cell, &full)
        }
    });
    let mut saved = || {
        let edit = prop_cell(r.doc, c, "immediateEdit").map(|k| r.cell(k))?;
        let typed = (!handle.is_nan() && edit.to_bits() == handle.to_bits() && !rounds)
            .then(|| r.text(c, "typedLatex"))?;
        (!typed.is_empty()).then_some(typed)
    };
    let raw = match typing {
        Some(t) => t.latex,
        None if prefill_latex.is_none() => saved().unwrap_or_else(|| as_typed(&latex)),
        None => latex.clone(),
    };
    let mut out = props([
        ("text", text.into()),
        ("latex", latex.clone().into()),
        ("immediateValueLatex", latex.into()),
        ("rawRendererValue", raw.into()),
    ]);
    // The least width of its box (mathInput.min-width).
    if prop_cell(r.doc, c, "minWidth").is_some() {
        let text = r.text(c, "minWidth");
        if let Some(width) = least_width(&text) {
            out.insert("minWidth".into(), width);
        }
    }
    // Its own written flag, else its parent's (an answer's), as the
    // current core's `showPreview` (CORE-REQUESTS row 36).
    let preview = match r.doc.attr_through(c, "showPreview") {
        Some(_) => super::graph::flag_or(r.doc, c, "showPreview", false),
        None => r
            .doc
            .parent(c)
            .is_some_and(|p| super::graph::flag_or(r.doc, p, "showPreview", false)),
    };
    out.insert("showPreview".into(), preview.into());
    if preview {
        // A `prefillLatex` shown as written is read for one too, as what
        // is typed is.
        let error = error.or_else(|| {
            prefill_latex
                .as_deref()
                .and_then(|l| r.doc.math_latex_error_for(c, l))
        });
        // What it shows for an input that does not parse is the blank its
        // value is, not the LaTeX written, as the current core's.
        if error.is_some() && prefill_latex.is_some() {
            out.insert("immediateValueLatex".into(), "\u{ff3f}".into());
        }
        out.insert(
            "errorMessageRawRenderer".into(),
            error.map_or(Value::Null, Value::from),
        );
    }
    // The names its editor shows as functions (CORE-REQUESTS row 38): the
    // editor's own defaults are the JavaScript core's.
    let attr = |name: &str| r.doc.attr_through(c, name);
    let (additional, removed, reset) = (
        attr("additionalFunctionNames"),
        attr("removedFunctionNames"),
        attr("resetFunctionNames"),
    );
    let names = crate::components::inputs::math_input::effective_function_names(
        additional.as_deref(),
        removed.as_deref(),
        reset.as_deref(),
    );
    out.insert("effectiveFunctionNames".into(), names.into());
    presentation(r, c, &mut out);
    input_credit(r, c, false, &mut out);
    out
}

pub(crate) fn text_input_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    // The edit being typed, else the value (ADR 0118), as the bridge sends.
    let mut out = props([("immediateValue", r.text(c, "immediateValue").into())]);
    presentation(r, c, &mut out);
    let expanded = r.num(c, "expanded") == 1.0;
    out.insert("expanded".into(), expanded.into());
    // Each size as its renderer draws it (`sizeToCSS`): a number of
    // pixels, a percentage, or a multiple of the font size, sent with its
    // unit (`em`), which is no share of the space available.
    for name in ["width", "height"] {
        let text = r.text(c, name);
        let size = crate::components::inputs::text_input::read_size(&text).map(|(v, unit)| {
            if unit == "em" {
                serde_json::json!({ "size": v, "isAbsolute": true, "unit": "em" })
            } else {
                serde_json::json!({ "size": v, "isAbsolute": unit == "px" })
            }
        });
        if let Some(size) = size {
            out.insert(name.into(), size);
        }
    }
    out.insert("validationState".into(), "unvalidated".into());
    input_credit(r, c, false, &mut out);
    out
}

pub(crate) fn boolean_input_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let mut out = props([
        ("immediateValue", r.bool(c, "value").into()),
        (
            "asToggleButton",
            flag_through(r.doc, c, "asToggleButton").into(),
        ),
    ]);
    presentation(r, c, &mut out);
    input_credit(r, c, false, &mut out);
    out
}

pub(crate) fn choice_input_props(r: &mut Reader<'_>, c: CompIdx) -> Props {
    let choices = children_of_type(r.doc, choice_source(r.doc, c), "choice");
    let n = choices.len();
    let mut out = Props::new();
    presentation(r, c, &mut out);
    let selected = selected_places(r, c, n);
    out.insert("selectedIndices".into(), selected.into());
    out.insert(
        "selectMultiple".into(),
        (r.num(c, "selectMultiple") == 1.0).into(),
    );
    // Its own, its source's or its answer's (choiceInput.inline).
    out.insert("inline".into(), r.bool(c, "inline").into());
    // An inline one is a dropdown: its choices' text names them (a
    // screen reader's announcements, typing to find one), and its
    // placeholder shows while none is chosen. The core's text of each,
    // until a choice's `text` is rendered, in the order shown, as its
    // choices are sent, so a place's text is its choice's and the order
    // written is not told (#3307).
    let shown = shown_items(r.doc, c, |cell| r.cell(cell)).unwrap_or(choices);
    // A choice's own text where it has one: math notation in it as its
    // text (`f(ξ) = sin(ξ)`, #3723).
    let texts: Vec<String> = shown
        .iter()
        .map(|&k| {
            let own = r
                .prop_cell(k, "text")
                .filter(|_| !r.missing(k, "text") && !r.num(k, "text").is_nan())
                .map(|_| r.text(k, "text"));
            own.unwrap_or_else(|| r.doc.rendered_text(k))
                .trim()
                .to_string()
        })
        .collect();
    out.insert("choiceTexts".into(), texts.into());
    out.insert(
        "placeHolder".into(),
        r.doc
            .attr_through(c, "placeHolder")
            .unwrap_or_default()
            .into(),
    );
    // Its choices are sent as shown (`shown_items`, #3307), so the order
    // drawn is theirs; `selectedIndices` are places as shown.
    out.insert(
        "choiceOrder".into(),
        (1..=shown.len()).collect::<Vec<usize>>().into(),
    );
    // A disabled choice is drawn disabled (choiceInput.choice-disabled).
    let disabled: Vec<bool> = shown.iter().map(|&k| r.bool(k, "disabled")).collect();
    out.insert("choicesDisabled".into(), disabled.into());
    // A choice its `hide` hides is not drawn (CORE-REQUESTS row 15).
    let hidden: Vec<bool> = shown.iter().map(|&k| hidden_by_hide(r, k)).collect();
    out.insert("choicesHidden".into(), hidden.into());
    input_credit(r, c, false, &mut out);
    out
}

/// The places selected among the choices of `c`: the selected indices, as
/// many as are live, or the one selected index.
pub(crate) fn selected_places(r: &mut Reader<'_>, c: CompIdx, n: usize) -> Vec<f64> {
    places(r.doc, c, n, |cell| r.cell(cell))
}

/// [`selected_places`], read outside a view.
pub(crate) fn selected_index_places(doc: &Document, c: CompIdx) -> Vec<f64> {
    let n = children_of_type(doc, choice_source(doc, c), "choice").len();
    places(doc, c, n, |cell| doc.cells[cell.index()])
}

fn places(
    doc: &Document,
    c: CompIdx,
    n: usize,
    mut read: impl FnMut(crate::document::CellIdx) -> f64,
) -> Vec<f64> {
    let mut num = |name: &str| prop_cell(doc, c, name).map_or(f64::NAN, &mut read);
    if num("selectMultiple") == 1.0 {
        let count = num("numSelectedIndices");
        let cells = list_cells(doc, c);
        if cells.len() < 3 * n {
            return Vec::new();
        }
        let live = if count.fract() == 0.0 && count.is_finite() {
            (count.max(0.0) as usize).min(n)
        } else {
            0
        };
        return cells
            .get(n..n + live)
            .unwrap_or(&[])
            .iter()
            .map(|&cell| read(cell))
            .collect();
    }
    let selected = num("selectedIndex");
    if selected.fract() == 0.0 && selected >= 1.0 {
        vec![selected]
    } else {
        Vec::new()
    }
}

/// The credit an input shows of the answer that reads it: its own when
/// the answer colors its inputs separately and gives one (ADR 0077), else
/// the answer's; and whether that answer was just submitted, so an input
/// outside it (`forAnswer`) is colored as one inside it is (#3879). Of a
/// fraction input, what its numerator shows, or its `denominator`.
pub(crate) fn input_credit(r: &mut Reader<'_>, c: CompIdx, denominator: bool, out: &mut Props) {
    let doc = r.doc;
    let Some(a) = doc.input_answer(c) else {
        return;
    };
    // Where the answer doesn't show its correctness or doesn't color its
    // inputs, the input shows no credit and is drawn uncolored
    // (answer.color-correctness): `colorCorrectness` false, as
    // DoenetViewer's input reads it. Sent only then.
    let holds =
        |r: &mut Reader<'_>, name: &str| prop_cell(doc, a, name).is_none() || r.bool(a, name);
    if !holds(r, "showCorrectness") || !holds(r, "colorCorrectness") {
        out.insert("colorCorrectness".into(), false.into());
        return;
    }
    // Under a section-wide check work that doesn't color its answers
    // separately, every input shows the credit its button reports, and
    // is colored once it was just submitted (#3877).
    if let Some(at) = checking_container(r, a)
        && !doc
            .attr_through(at, "colorAnswersSeparately")
            .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "" | "true"))
    {
        let for_check_work = r.num(at, "creditAchievedForCheckWork");
        let credit = if for_check_work.is_nan() {
            r.num(at, "creditAchieved")
        } else {
            for_check_work
        };
        out.insert(
            "creditAchieved".into(),
            (if credit.is_nan() { 0.0 } else { credit }).into(),
        );
        out.insert(
            "answerJustSubmitted".into(),
            r.bool(at, "justSubmitted").into(),
        );
        return;
    }
    let own = if denominator {
        doc.answer_denominator_credit(a, c)
    } else {
        doc.answer_input_credit(a, c)
    };
    let own = own.map_or(f64::NAN, |cell| r.cell(cell));
    let credit = if own.is_nan() {
        r.num(a, "credit")
    } else {
        own
    };
    out.insert(
        "creditAchieved".into(),
        (if credit.is_nan() { 0.0 } else { credit }).into(),
    );
    out.insert(
        "answerJustSubmitted".into(),
        r.bool(a, "justSubmitted").into(),
    );
}

/// The container above answer `a` whose check-work button submits it
/// (ADR 0097): the nearest that makes the button, under which every
/// container between suppresses its answers' buttons.
fn checking_container(r: &mut Reader<'_>, a: CompIdx) -> Option<CompIdx> {
    let doc = r.doc;
    let mut p = doc.parent(a);
    while let Some(at) = p {
        if prop_cell(doc, at, "suppressAnswerSubmitButtons").is_some()
            && r.bool(at, "suppressAnswerSubmitButtons")
        {
            if prop_cell(doc, at, "createSubmitAllButton").is_some()
                && r.bool(at, "createSubmitAllButton")
            {
                return Some(at);
            }
        } else if prop_cell(doc, at, "suppressAnswerSubmitButtons").is_some() {
            return None;
        }
        p = doc.parent(at);
    }
    None
}

/// Whether an input is drawn as disabled: one that is `disabled` or `fixed`
/// takes nothing the reader enters (INHERITANCE-1.4).
pub(crate) fn takes_nothing(r: &mut Reader<'_>, c: CompIdx) -> bool {
    r.bool(c, "disabled") || r.kept_prop(c, "fixed") == Some(1.0)
}

/// An input's label, where it sits, and its short description.
pub(crate) fn presentation(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    // Where its label sits: its `labelPosition` prop (ADR 0089).
    let position =
        if prop_cell(r.doc, c, "labelPosition").is_none() || r.missing(c, "labelPosition") {
            None
        } else {
            Some(r.text(c, "labelPosition"))
        };
    let text = label(r, c);
    let labeled = !text.trim().is_empty();
    // Whether it takes a reader's input (INHERITANCE-1.4, ADR 0122).
    out.insert("disabled".into(), takes_nothing(r, c).into());
    out.insert("labelHasLatex".into(), label_has_latex(&text).into());
    out.insert("label".into(), text.into());
    label_element(r, c, out);
    description_element(r, c, out);
    // With none, or an empty one (the input an answer makes, #4193), its
    // tag's default, as the JavaScript core sends: a boolean input's label
    // after it, any other's before.
    let position = position
        .filter(|p| !p.trim().is_empty())
        .unwrap_or_else(|| {
            if is_tag(r.doc, c, "booleanInput") {
                "end".into()
            } else {
                "start".into()
            }
        });
    out.insert(
        "labelPosition".into(),
        (if position == "start" { "start" } else { "end" }).into(),
    );
    // A `<label for>` written apart from it names it (#2927): drawn where
    // it is written, its text is the input's accessible name.
    // Read through the reader, so the input is described again when it
    // changes, as its own label is.
    let (external, element) = external_label(r, c);
    let mut description = input_short_description(r, c);
    // With no name of its own, one written in an equation is named by it:
    // a label written apart would lose to a description (#4410).
    if description.trim().is_empty() && !labeled && element.is_none() && external.is_empty() {
        description = equation_around(r, c);
    }
    out.insert("shortDescription".into(), description.into());
    if !external.is_empty() {
        out.insert("externalLabel".into(), external.into());
    }
    // The `<label for>` as the element it is drawn as, so a control whose
    // own markup hides its name (MathQuill's textarea) names it in its
    // `aria-labelledby`, as `DoenetViewer`'s does.
    if let Some(id) = element {
        out.insert("externalLabelElementId".into(), id.into());
    }
}

/// The answer that made `c`, its input when none is written in it (ADR
/// 0077): an input with no element of its own whose parent is an answer.
fn made_by_answer(doc: &Document, c: CompIdx) -> Option<CompIdx> {
    if doc.components.dast_node[c.index()] != NodeId::NONE {
        return None;
    }
    doc.parent(c)
        .filter(|&parent| is_tag(doc, parent, "answer"))
}

/// Whether `c` is written in a `<setup>`, where it is never drawn.
fn in_setup(doc: &Document, c: CompIdx) -> bool {
    std::iter::successors(doc.parent(c), |&p| doc.parent(p)).any(|p| is_tag(doc, p, "setup"))
}

/// The text of a `<label for>` that names `c`, or the answer that made it
/// (ADR 0077), written apart from it, and the element it is drawn as;
/// empty and none when none does. One in a `<setup>` is never drawn and
/// names none (#4649).
fn external_label(r: &mut Reader<'_>, c: CompIdx) -> (String, Option<u32>) {
    let doc = r.doc;
    let mut targets = vec![c];
    targets.extend(made_by_answer(doc, c));
    for i in 0..doc.components.len() {
        let k = CompIdx::new(i as u32);
        if is_tag(doc, k, "label")
            && doc
                .components
                .link_target(k)
                .is_some_and(|t| targets.contains(&t))
            && !in_setup(doc, k)
        {
            return (label_value(r, k), r.id_of(k));
        }
    }
    (String::new(), None)
}

/// The props of a `<label>` written apart from what it labels (#3982):
/// its `selectedStyle`, which DoenetViewer draws its text in, and, for a
/// `<label for>`, the element whose field it labels (`forTargetElementId`:
/// the input, or the input an answer has) and whether that is a group of
/// fields (`forTargetIsGroup`: a choice input that is not inline, a matrix
/// or a fraction input), which DoenetViewer labels by a span, not by
/// `<label for>`.
pub(crate) fn standalone_label_props(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    let doc = r.doc;
    out.insert(
        "selectedStyle".into(),
        Value::Object(super::graph::style_of(r, c)),
    );
    let Some(target) = doc.components.link_target(c) else {
        return;
    };
    let input = if is_tag(doc, target, "answer") {
        let mut todo = vec![target];
        let mut found = None;
        while let Some(k) = todo.pop() {
            for child in doc.children(k) {
                let Child::Component(m) = child else { continue };
                if doc.component_type(m).is_input() {
                    found = Some(m);
                    break;
                }
                if !is_tag(doc, m, "answer") {
                    todo.push(m);
                }
            }
            if found.is_some() {
                break;
            }
        }
        found
    } else if doc.component_type(target).is_input() {
        Some(target)
    } else {
        None
    };
    let Some(input) = input else { return };
    let Some(id) = r.id_of(input) else { return };
    let group = match doc.component_type(input).tag() {
        "matrixInput" | "fractionInput" => true,
        "choiceInput" => !r.bool(input, "inline"),
        _ => false,
    };
    out.insert("forTargetElementId".into(), id.into());
    out.insert("forTargetIsGroup".into(), group.into());
}

/// A component's label: its last `<label>` child's text (none when that
/// is hidden), its `label` attribute, its name when `labelIsName`, its
/// referent's, or, for the input an answer makes, the answer's.
///
/// Its cells are recorded, so a label that changes describes its element
/// again (#3398).
/// The `<label>` child `c`'s label is from, as `labelElementId`: an
/// element of its own that no element shows as a child. An exporter that
/// prints the label prints it, so its markup (`<em>`, `<delete>`, math)
/// is kept, where `label` drops it (the current core's label child). A
/// label inherited or copied is not `c`'s own: none.
pub(crate) fn label_element(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    if let Some(source) = label_source(r.doc, c)
        && let Some(own) = kept_child(r.doc, source, "label")
        && !hidden_by_hide(r, own)
        && let Some(id) = r.id_of(own)
    {
        out.insert("labelElementId".into(), id.into());
    }
}

/// `c`'s own `<description>` child, as `descriptionElementId`: an element
/// of its own that no element shows as a child, which DoenetViewer draws
/// behind an info button beside an input, an answer's button or a graph,
/// and names in its `aria-details`. The input an answer makes (no source of
/// its own) has its answer's, as its label is (ADR 0077).
pub(crate) fn description_element(r: &mut Reader<'_>, c: CompIdx, out: &mut Props) {
    let doc = r.doc;
    // Its own, else, as an answer's one input, the answer's (#4249).
    let made = (doc.components.dast_node[c.index()] == NodeId::NONE)
        .then(|| doc.parent(c))
        .flatten()
        .filter(|&p| is_tag(doc, p, "answer"));
    let owner = match made.or_else(|| sole_input_of(doc, c)) {
        Some(parent) if kept_child(doc, c, "description").is_none() => parent,
        _ => c,
    };
    if let Some(own) = kept_child(doc, owner, "description")
        && !hidden_by_hide(r, own)
        && let Some(id) = r.id_of(own)
    {
        out.insert("descriptionElementId".into(), id.into());
    }
}

pub(crate) fn label(r: &mut Reader<'_>, c: CompIdx) -> String {
    label_of(r, c)
}

/// Record every cell of `c` and of what it holds: the text of a
/// component in a label is read whole (`Document::rendered_text`), not
/// through the reader.
pub(crate) fn record_all(r: &mut Reader<'_>, c: CompIdx) {
    let doc = r.doc;
    let mut todo = vec![c];
    while let Some(k) = todo.pop() {
        for &cell in doc.comp_cells(k) {
            r.follow(cell);
        }
        todo.extend(doc.children(k).filter_map(|ch| match ch {
            Child::Component(k) => Some(k),
            Child::Text(_) => None,
        }));
    }
}

/// The last `<label>` whose `forObject` names `c`, outside a legend: one
/// in a `<legend>` labels its entry there, not the object (as the current
/// core's legend alone reads `forObject`).
pub(crate) fn label_for_object(doc: &Document, c: CompIdx) -> Option<CompIdx> {
    let at = crate::components::containers::label::FOR_OBJECT;
    // The links are few: read them, not every component.
    doc.components
        .links
        .iter()
        .filter(|&&(k, a, t)| t == c && a == at && is_tag(doc, k, "label"))
        .map(|&(k, _, _)| k)
        .filter(|&k| !in_legend(doc, k))
        .last()
}

/// Whether `c` is written in a `<legend>`.
fn in_legend(doc: &Document, c: CompIdx) -> bool {
    let mut p = doc.parent(c);
    while let Some(at) = p {
        if is_tag(doc, at, "legend") {
            return true;
        }
        p = doc.parent(at);
    }
    false
}

fn label_of(r: &mut Reader<'_>, c: CompIdx) -> String {
    let doc = r.doc;
    if let Some(last) = kept_child(doc, c, "label") {
        return if hidden_by_hide(r, last) {
            String::new()
        } else {
            label_value(r, last)
        };
    }
    // Not a graphical object's, whose `label` is refused (#4060).
    if !doc.component_type(c).is_graphical()
        && let Some(text) = doc.attr_text(c, "label")
    {
        return text;
    }
    // A `<label forObject>` written elsewhere naming it.
    if let Some(k) = label_for_object(doc, c) {
        return if hidden_by_hide(r, k) {
            String::new()
        } else {
            label_value(r, k)
        };
    }
    if let Some(is_name) = doc.setting_written(c, "labelIsName")
        && !is_name.trim().eq_ignore_ascii_case("false")
    {
        // The property, which a write changes; a clone's or a copy's
        // that names nothing of its own reads its referent's name.
        return written_label(r, c, true)
            .filter(|l| !l.is_empty())
            .unwrap_or_else(|| name_as_label(doc, c));
    }
    // An extended or copied answer's input, the label its answer writes.
    if let Some(answer) = answer_relabeling(doc, c) {
        return label_of(r, answer);
    }
    // A list's entry, the label of what it came from (INHERITANCE-1.9,
    // #5800).
    if let Some(referent) = doc.referent(c).or_else(|| doc.entry_stands_for(c)) {
        return label_of(r, referent);
    }
    // A sort's or a shuffle's entry, the label of the operand it shows.
    if doc.components.dast_node[c.index()] == NodeId::NONE
        && let Some((of, _)) = super::read::operand_shown(r, c, 0)
        && of != c
    {
        return label_of(r, of);
    }
    // The input an answer makes (no source of its own) shows the answer's
    // label (ADR 0077).
    if doc.components.dast_node[c.index()] == NodeId::NONE
        && let Some(parent) = doc.parent(c)
        && is_tag(doc, parent, "answer")
    {
        return label_of(r, parent);
    }
    // The one input written in an answer, with no label of its own, shows
    // the answer's, as the JavaScript core gives it (#4194).
    if let Some(answer) = sole_input_of(doc, c) {
        return label_of(r, answer);
    }
    written_label(r, c, false).unwrap_or_default()
}

/// The `label` property, where the label is a value a reader or an
/// `updateValue` may change (#2984): its name made a label (`named`), on
/// any type with one, or a button's or an input's empty label where
/// nothing else gives one (`plan_label`).
fn written_label(r: &mut Reader<'_>, c: CompIdx, named: bool) -> Option<String> {
    let ty = r.doc.component_type(c);
    let pi = ty.prop_index("label")?;
    if ty.prop_defs()[pi].from != crate::components::PropFrom::Display
        || !(named || ty.is_button() || ty.is_input())
    {
        return None;
    }
    // One the load doesn't keep is given no label.
    let cell = r.prop_cell(c, "label")?;
    r.kept(cell)?;
    Some(r.text(c, "label"))
}

/// The component whose own `<label>` child is `c`'s label, as `label_of`
/// finds it: `c`, or the answer whose label `c` shows (the input it makes,
/// or the one input written in it). None for a label from an attribute,
/// from `labelIsName` or copied from a referent.
fn label_source(doc: &Document, c: CompIdx) -> Option<CompIdx> {
    if kept_child(doc, c, "label").is_some() {
        return Some(c);
    }
    if doc.attr_text(c, "label").is_some()
        || doc
            .setting_written(c, "labelIsName")
            .is_some_and(|v| !v.trim().eq_ignore_ascii_case("false"))
    {
        return None;
    }
    if let Some(answer) = answer_relabeling(doc, c) {
        return label_source(doc, answer);
    }
    if doc.referent(c).is_some() {
        return None;
    }
    if doc.components.dast_node[c.index()] == NodeId::NONE
        && let Some(parent) = doc.parent(c)
        && is_tag(doc, parent, "answer")
    {
        return label_source(doc, parent);
    }
    sole_input_of(doc, c).and_then(|answer| label_source(doc, answer))
}

/// The answer that extends or copies another and writes a label of its
/// own, which its one input `c`, itself of the other's, shows over the
/// other answer's (answer.label, #5792). None where the input it is of has
/// a label written on it.
fn answer_relabeling(doc: &Document, c: CompIdx) -> Option<CompIdx> {
    let labels =
        |k: CompIdx| kept_child(doc, k, "label").is_some() || doc.attr_text(k, "label").is_some();
    let mut at = doc.referent(c)?;
    let made = (doc.components.dast_node[c.index()] == NodeId::NONE)
        .then(|| doc.parent(c))
        .flatten()
        .filter(|&p| is_tag(doc, p, "answer"));
    let answer = made.or_else(|| sole_input_of(doc, c))?;
    if !labels(answer) {
        return None;
    }
    loop {
        if labels(at) {
            return None;
        }
        match doc.referent(at) {
            Some(next) => at = next,
            None => return Some(answer),
        }
    }
}

/// The answer `c` is the only input of, if it is one: the nearest answer
/// around it, none of whose other descendants (outside answers within it)
/// is an input.
fn sole_input_of(doc: &Document, c: CompIdx) -> Option<CompIdx> {
    if !doc.component_type(c).is_input() {
        return None;
    }
    let answer = std::iter::successors(doc.parent(c), |&p| doc.parent(p))
        .find(|&p| is_tag(doc, p, "answer"))?;
    let mut inputs = 0;
    let mut todo = vec![answer];
    while let Some(k) = todo.pop() {
        for child in doc.children(k) {
            let Child::Component(m) = child else { continue };
            if is_tag(doc, m, "answer") {
                continue;
            }
            if doc.component_type(m).is_input() {
                inputs += 1;
            }
            todo.push(m);
        }
    }
    (inputs == 1).then_some(answer)
}

/// The text of a `<label>`: its text, and math in it as `\(…\)`.
/// The one literal text `c` holds, alone or inside a chain of inline
/// markup tags, each the only child of the one around it
/// (`<label><em>Hello</em></label>`), between the curly quotes of a `<q>`
/// or an `<sq>` among them (#5791).
fn sole_marked_text(doc: &Document, c: CompIdx) -> Option<String> {
    use crate::components::ComponentType as C;
    let (mut at, mut quote) = (c, None);
    for _ in 0..10 {
        match &doc.children(at).collect::<Vec<_>>()[..] {
            [Child::Text(text)] => {
                return Some(match quote {
                    None => text.to_string(),
                    Some(false) => format!("\u{201c}{text}\u{201d}"),
                    Some(true) => format!("\u{2018}{text}\u{2019}"),
                });
            }
            [Child::Component(k)] => {
                let ty = doc.component_type(*k);
                if !ty.is_inline_markup() {
                    return None;
                }
                match ty {
                    C::Q | C::Sq if quote.is_none() => quote = Some(ty == C::Sq),
                    _ if ty.text_kind().is_some() => return None,
                    _ => {}
                }
                at = *k;
            }
            _ => return None,
        }
    }
    None
}

pub(crate) fn label_value(r: &mut Reader<'_>, c: CompIdx) -> String {
    let doc = r.doc;
    // A label of one literal text holds it as a value a write through the
    // label changes (`<textInput>$P.label</textInput>`, #3398): drawn as
    // its value, which the view follows. So does a graph's axis label, of
    // one literal text, which an input bound to the graph's `xLabel`
    // writes (#3000).
    if ["label", "xLabel", "yLabel"]
        .iter()
        .any(|&tag| is_tag(doc, c, tag))
        && let Some(text) = sole_marked_text(doc, c)
        && let Some(cell) = prop_cell(doc, c, "value")
    {
        match r.kept(cell) {
            // Kept for no one (a legend's): nothing writes it.
            None => return text.to_string(),
            Some(v) if !v.is_nan() => return r.text(c, "value"),
            Some(_) => {}
        }
    }
    let mut out = String::new();
    for child in doc.children(c) {
        let piece = match child {
            Child::Text(t) => t.to_string(),
            Child::Component(k) => label_piece(r, k),
        };
        out.push_str(&piece);
    }
    out.trim().to_string()
}

/// A label's child component `k` as the label draws it.
fn label_piece(r: &mut Reader<'_>, k: CompIdx) -> String {
    let doc = r.doc;
    if hidden_by_hide(r, k) {
        String::new()
    } else if is_tag(doc, k, "label") {
        label_value(r, k)
    } else if is_display_math(doc, k) {
        crate::program::text_ops::delimited_latex(&r.md_latex(k))
    } else if is_tag(doc, k, "math") {
        crate::program::text_ops::delimited_latex(&r.math_latex(k))
    } else if is_tag(doc, k, "point") {
        // Its coordinates as math (`$p.coords`), as the current
        // core's label typesets them.
        // One that is missing is a blank, as other values are.
        match super::graph::point_latex(r, k) {
            latex if latex == BLANK => latex,
            latex => format!("\\({latex}\\)"),
        }
    } else if is_tag(doc, k, "line") {
        // Its equation, as a math is (REFERENCES-2.2, #5187).
        match r.value_latex(k) {
            latex if latex == BLANK => latex,
            latex => crate::program::text_ops::delimited_latex(&latex),
        }
    } else if let Some(points) = points_listed(r, k) {
        // A list of points, a sort or a collect of them: each as
        // one alone (LISTS-1.1, #5512).
        let pieces: Vec<String> = points.into_iter().map(|q| label_piece(r, q)).collect();
        pieces.join(", ")
    } else if crate::components::values::boolean::valueless_in_math(doc.component_type(k))
        && doc
            .component_type(k)
            .typing()
            .is_some_and(|t| t.kind == crate::components::types::TypeKind::Object)
    {
        // An object with no value to show is the blank.
        BLANK.into()
    } else if is_tag(doc, k, "mathValue")
        && let Some(cell) = prop_cell(doc, k, "value")
        && doc.value_types.get(cell.index()) == Some(&crate::program::ValueType::Math)
        && !r.cell(cell).is_nan()
    {
        // By its display settings, as it is drawn on its own (`$r.length`
        // is 3.16, not every digit of it).
        let latex = super::math::displayed_held_latex(r, k, cell);
        format!("\\({latex}\\)")
    } else {
        record_all(r, k);
        doc.rendered_text(k)
    }
}

/// The points `k`, a list shown with commas, shows, in order: None for
/// anything else, or where it shows any other.
fn points_listed(r: &mut Reader<'_>, k: CompIdx) -> Option<Vec<CompIdx>> {
    let doc = r.doc;
    let ty = doc.component_type(k);
    if !super::kinds::shows_items(ty)
        || doc
            .attr_through(k, "asList")
            .is_some_and(|a| a.trim().eq_ignore_ascii_case("false"))
    {
        return None;
    }
    let children = super::tree::components_in_order(r, k, doc.children(k).collect());
    let live = (ty.live_len())
        .and_then(|pi| doc.comp_cells(k).get(pi).copied())
        .map_or(usize::MAX, |cell| r.cell(cell).max(0.0) as usize);
    let mut points = Vec::new();
    for child in children.into_iter().take(live) {
        match child {
            Child::Text(t) if t.trim().is_empty() => {}
            Child::Component(q) if is_tag(doc, q, "point") => {
                if !hidden_by_hide(r, q) {
                    points.push(q);
                }
            }
            _ => return None,
        }
    }
    (!points.is_empty()).then_some(points)
}

pub(crate) use crate::program::text_ops::label_has_latex;

/// A name shown as a label (`labelIsName`): its own, else its
/// referent's, in words (`text_ops::name_as_label`).
fn name_as_label(doc: &Document, c: CompIdx) -> String {
    let mut name = String::new();
    let mut k = Some(c);
    while let Some(at) = k {
        let own = doc
            .name(at)
            .map(str::to_string)
            .or_else(|| doc.attr_text(at, "name"));
        if let Some(own) = own.filter(|o| !o.trim().is_empty()) {
            name = own.trim().to_string();
            break;
        }
        k = doc.referent(at);
    }
    crate::program::text_ops::name_as_label(&name)
}

/// What names input `c` for a screen reader: its own short description,
/// or its answer's, else that of the input it extends (REFERENCES-1.5).
fn input_short_description(r: &mut Reader<'_>, c: CompIdx) -> String {
    let own = own_short_description(r, c);
    let doc = r.doc;
    match doc.referent(c) {
        Some(referent)
            if own.is_empty() && doc.component_type(referent) == doc.component_type(c) =>
        {
            input_short_description(r, referent)
        }
        _ => own,
    }
}

/// The equation input `c` is written in, read as text with `blank` where
/// each of its inputs sits, the one of `c` numbered when there are several
/// (DIAGNOSTICS-1.3, #4410): `x = blank + 3`. Empty for one that is drawn
/// in no equation. A row of an `<md>` is its own equation.
fn equation_around(r: &mut Reader<'_>, c: CompIdx) -> String {
    let doc = r.doc;
    let Some(math) = doc
        .parent(c)
        .filter(|&p| embedded_input(doc, c) && (is_display_math(doc, p) || is_tag(doc, p, "mrow")))
    else {
        return String::new();
    };
    let (Some(id), Some((template, ids))) = (r.id_of(c), r.children_template(math)) else {
        return String::new();
    };
    let Some(place) = ids.iter().position(|&k| k == id) else {
        return String::new();
    };
    let mut latex = template;
    for k in &ids {
        latex = latex.replace(&format!("\\doenetInputSlot{{{k}}}"), BLANK);
    }
    let spoken = doc.math.engine.spoken_equation(&latex);
    let this = if ids.len() > 1 {
        format!("blank {} of {}", place + 1, ids.len())
    } else {
        "blank".into()
    };
    let mut out = String::new();
    for (k, piece) in spoken.trim().split(BLANK).enumerate() {
        if k > 0 {
            out.push_str(if k - 1 == place { &this } else { "blank" });
        }
        out.push_str(piece);
    }
    if out.is_empty() { this } else { out }
}

/// An input's short description: its own, or the answer's for the input
/// an answer makes.
fn own_short_description(r: &mut Reader<'_>, c: CompIdx) -> String {
    let doc = r.doc;
    // A `<shortDescription>` child, the last one, as the answer's below
    // (#2927).
    if let Some(k) = described_by(r, c, "shortDescription") {
        return super::rest::described_text(r, k);
    }
    // A fraction input's box is described by the part it is, "numerator"
    // or "denominator", as the current core's `_fractionInputComponent`.
    if is_tag(doc, c, "_fractionInputComponent") {
        return doc.attr_text(c, "part").unwrap_or_default();
    }
    // The input an answer makes, or its one input (#4249): the answer's.
    let made = (doc.components.dast_node[c.index()] == NodeId::NONE)
        .then(|| doc.parent(c))
        .flatten()
        .filter(|&p| is_tag(doc, p, "answer"));
    if let Some(parent) = made.or_else(|| sole_input_of(doc, c)) {
        return described_by(r, parent, "shortDescription")
            .map(|k| super::rest::described_text(r, k))
            .unwrap_or_default();
    }
    String::new()
}

/// The choice input whose choices choice input `c` draws: its own, or,
/// where it has none, those of the choice input it extends (#3692), as
/// the current core draws an extend's copies of them.
pub(crate) fn choice_source(doc: &Document, c: CompIdx) -> CompIdx {
    let mut at = c;
    for _ in 0..16 {
        if !children_of_type(doc, at, "choice").is_empty() {
            return at;
        }
        match doc.referent(at) {
            Some(r) if is_tag(doc, r, "choiceInput") && r != at => at = r,
            _ => return at,
        }
    }
    at
}

/// The items of a widget whose display shuffles them, in the order shown:
/// a choice input's choices, a Parsons problem's blocks; none for any
/// other. The order is the first `n` of its list cells, read with `read`;
/// the items as written when those do not name them all.
pub(crate) fn shown_items(
    doc: &Document,
    c: CompIdx,
    mut read: impl FnMut(crate::document::CellIdx) -> f64,
) -> Option<Vec<CompIdx>> {
    let (c, items) = if is_tag(doc, c, "choiceInput") {
        let src = choice_source(doc, c);
        (src, children_of_type(doc, src, "choice"))
    } else if is_tag(doc, c, "parsons") {
        (c, parsons_blocks(doc, c))
    } else {
        return None;
    };
    let n = items.len();
    let cells = list_cells(doc, c);
    if n == 0 || cells.len() < 3 * n {
        return Some(items);
    }
    let shown: Vec<Option<CompIdx>> = cells
        .get(..n)
        .unwrap_or(&[])
        .iter()
        .map(|&cell| {
            let at = read(cell);
            (at.fract() == 0.0 && at >= 1.0)
                .then(|| items.get(at as usize - 1).copied())
                .flatten()
        })
        .collect();
    // Choices that come and go (#4447): those there are, then none; the
    // first place 0 where there are none.
    let there = shown.iter().take_while(|k| k.is_some()).count();
    let rest_none = shown.iter().skip(there).all(Option::is_none);
    let none_there = cells.first().is_some_and(|&cell| read(cell) == 0.0);
    if rest_none && (there > 0 || none_there) {
        Some(shown.into_iter().flatten().collect())
    } else {
        Some(items)
    }
}

/// The `<block>`s of a `<parsons>`, as written: its children's and its
/// `<anyOrder>`s'.
pub(crate) fn parsons_blocks(doc: &Document, c: CompIdx) -> Vec<CompIdx> {
    let mut out = Vec::new();
    for child in doc.children(c) {
        if let Child::Component(k) = child {
            if is_tag(doc, k, "block") {
                out.push(k);
            } else if is_tag(doc, k, "anyOrder") {
                out.extend(parsons_blocks(doc, k));
            }
        }
    }
    out
}
