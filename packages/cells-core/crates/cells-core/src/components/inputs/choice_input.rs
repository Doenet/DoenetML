//! `<choiceInput>`: its definition and its planner.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::dast::{Dast, NodeId, NodeKind};
use crate::document::{ActionView, CompIdx};
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::order::InOrder as _;
use crate::program::{SymKind, VecOp};
use crate::tick::Request;

/// A choice input's definition, of text values (`ChoiceInput`) or of
/// math values (`MathChoiceInput`, #3731): the same props in the same
/// order, so one planner wires both through [`Props`].
macro_rules! choice_input_component {
    (
        $(#[$doc:meta])*
        flags: [$($flag:ident),*],
        reads_as: $reads:ident,
        $(roles: [$($role:ident),*],)?
        selected_value: by_planner $({ $($sv:ident),* })?,
        $(text: $tkind:ident($tprop:ident),)?
        settle: MathChoices($settle:path)
    ) => {
        component! {
            $(#[$doc])*
            tags: ["choiceInput"],
            flags: [copyable, worked, drawn_extend_is_bare $(, $flag)*],
            reads_as: $reads,
            $(roles: [$($role),*],)?
            response: Index(selectedIndex),
            $(text: $tkind($tprop),)?
            needs: Label,
            list_item: Choices,
            settle: MathChoices($settle),
            default_prop: selectedValue,
            sequence: [choiceOrder, selectedIndices, selectedValues, choiceTexts, choiceMaths] quiet [selectedValues, choiceTexts, choiceMaths] live [choiceOrder: numChoices, choiceTexts: numChoices, choiceMaths: numChoices],
            props {
                // Shown or not, a display setting (ADR 0071).
                hide: display,
                preliminaryIndex: attr(0.0) { attribute: selectedIndex, written_by_action },
                // `ChoiceIndex` over `preliminaryIndex`, with the number of choices;
                // with `selectMultiple` the first place chosen.
                selectedIndex: by_planner { interactive, rendered },
                // The place among its choices, from 1, of the one chosen (the one
                // `choiceOrder` names at `selectedIndex`), 0 for none (ADR 0077).
                selectedChoice: by_planner,
                // The place among its choices, from 1, of the one its answer
                // last submitted, 0 for none or outside an answer (#3755, #3979).
                submittedChoice: by_planner,
                // The chosen choice's text, empty for none (ADR 0077).
                selectedValue: by_planner $({ $($sv),* })?,
                // The text of the chosen choice, and of the one its answer last
                // submitted, blank for none: its answer's current and submitted
                // response, read by position.
                responseValue: by_planner { private, text },
                submittedValue: by_planner { private, text },
                // With `selectMultiple`, the chosen choices' texts, and those its
                // answer last submitted, joined by commas: its answer's response
                // (#3762), the submitted ones blank before a submission.
                responseValues: by_planner { private, text },
                submittedValues: by_planner { private, text },
                // With `selectMultiple` and `bindValueTo` a text, which choices
                // the text names, a bit a choice in document order (bit 0 the
                // first), which its choices read as their ranks and its
                // `updateSelectedIndices` writes; absent otherwise (choiceInput.bind).
                boundChosen: by_planner { private, written_by_action },
                // Of choices that come and go (#4447), with
                // `selectMultiple` what each is now, a digit of base
                // `LIVE_RANK_BASE` a choice, the first's the ones: 0 not
                // shown, else 1 more than its rank; else 0. Missing where
                // none does, by which the view tells that its answer
                // records the choice and not its place.
                liveRanks: by_planner { private, read_by_action },
                // With `selectMultiple`, which choice its `preselectChoice`
                // names, by its place among the choices; absent otherwise
                // (choiceInput.preselect).
                preselected: by_planner { private },
                // Whether a student changed it: the bridge writes 1 with a
                // student's write (ADR 0094).
                valueChanged: by_planner { interactive, boolean },
                // Where its label sits (ADR 0089).
                labelPosition: choice(crate::components::INPUT_LABEL_POSITIONS) { rendered },
                // Its label as text (INHERITANCE-1.9): planned after its planner
                // (`plan_label`), a reference reading a `<label>` child first.
                label: display { text },
                // Whether several may be chosen (ADR 0077, amended).
                selectMultiple: by_planner { boolean, rendered },
                // How many are chosen: the live length of `selectedIndices` and
                // `selectedValues`.
                numSelectedIndices: by_planner { rendered },
                // How many choices it has (#2995).
                numChoices: by_planner,
                // Whether it is a dropdown (choiceInput.inline): written on it or
                // its source, else its answer's: a bare extend sits elsewhere.
                inline: by_planner { boolean, sited, rendered },
                // Its choices' feedbacks, of the one submitted (#2993), joined by
                // spaces, and how many.
                feedbacks: by_planner { text },
                // The same, as an index takes one (`$x.feedbacks[2]`):
                // joined by U+001E, planned where the document reads them.
                feedbackEntries: by_planner { text, private },
                numFeedbacks: by_planner,
                // Attributes read back as the current core shows them (ADR 0124).
                labelIsName: echo("false"),
                // Whether the reader's focus is in it: written by its
                // `focusChanged`, never saved (`Document::save_state`).
                focused: by_planner { written_by_action, boolean },
                matchPartial: echo("false"),
                shuffleOrder: echo("false"),
                preserveLastChoice: echo("false"),
            }
            alternate_names {
                immediateValueChanged: valueChanged,
                numValues: numSelectedIndices,
                values: selectedValues,
                // What the current core records when its answer is submitted.
                valueToRecordOnSubmit: selectedIndices,
            }
            // Whether a renderer shows it as a dropdown.
            presentation { inline, placeHolder }
            attributes {
                selectedIndex: Value,
                selectMultiple: On,
                matchPartial: On,
                shuffleOrder: On,
                preserveLastChoice: On,
                // The place, as shown, it starts chosen at (#2995).
                preselectChoice: Value,
                // The value it is bound to: the choice whose text it is is
                // chosen, and choosing writes that text (choiceInput.bind).
                bindValueTo: Ref,
            }
            actions { updateSelectedIndices: select, focusChanged: crate::components::inputs::focus_changed [Edit] }
            params { VALUE_CHANGED, FOCUSED, CHOSEN }
            // Its choices are built as components, and counted here.
            children: Rendered {
                choices: [Choice],
            },
            planner: Plan(plan),

        }
    };
}

choice_input_component! {
    /// `<choiceInput>`: `selectedIndex` is the 1-based position of the
    /// chosen `<choice>` as shown, the missing value for none (ADR 0046,
    /// ADR 0088). The input's own state is `preliminaryIndex`, and
    /// `selectedIndex` is it when it names a choice, else missing; a
    /// request for another index (0, NaN, a fraction, out of range) is
    /// refused (choiceInput.write, #3721). The choices are shown in `choiceOrder`, a
    /// second public sequence over its own ports (ADR 0053), one cell a
    /// choice: entry `k` is the 1-based position among its `<choice>`
    /// children of the choice shown `k`-th. That is document order, or
    /// with `shuffleOrder` an order drawn at load from the seed (ADR 0037),
    /// the last choice kept last with `preserveLastChoice`.
    ///
    /// With `selectMultiple` (its own, or the answer's whose `<choice>`s
    /// it is made of), each `<choice>` holds where it was chosen among
    /// those chosen (`selectedRank`, 0 for not), essential state a
    /// student's selection writes, and the input derives the rest from
    /// them (ADR 0077, amended). `selectedIndices` and `selectedValues`
    /// are two more named sequences, one cell a choice: a capped list (ADR
    /// 0041 decision 2) of the chosen places as shown, in the order they
    /// were chosen (as the current core keeps them), and their texts, the
    /// first `numSelectedIndices` live and the rest missing.
    /// `selectedIndex` and `selectedValue` are the first. An answer
    /// records `selectedIndices` itself, a list response (the answer's
    /// `responseIndices`). A bare `$ci` is the text of its
    /// choice, `selectedValue`, as the current core's `selectedValues`.
    flags: [],
    reads_as: Text,
    roles: [ImplicitChoiceInput],
    selected_value: by_planner { text },
    settle: MathChoices(math_choices)
}

/// The type a `<choiceInput>` written at `node` is: one of math values
/// where it holds choices, each of whose content is one component holding a
/// math (a `<math>`, a `<number>`, math notation), or a reference to one, as
/// the current core decides it at load (`propertyTypesAtLoad.ts`, TYPES-2.1,
/// #3731), also those in a `<shuffle>`, a `<sort>` or a plain `<group>`.
/// Space around the one component is content, so its choice a text
/// (`Choice.js`'s `math`). What a reference names is found by its name
/// alone here, so of elements with one name each must hold a math; one that
/// is not found keeps the texts.
fn math_choices(d: &Dast, node: NodeId) -> Option<ComponentType> {
    let mut any = false;
    (choices_are_maths(d, node, &mut any, 0) && any).then_some(ComponentType::MathChoiceInput)
}

/// How many references deep a choice's type is followed.
const DEEPEST: usize = 8;

/// Whether every choice in `node` holds one math; `any` where it has one.
fn choices_are_maths(d: &Dast, node: NodeId, any: &mut bool, depth: usize) -> bool {
    // A repeat over no values, which wrote none, by the choices it holds
    // (#3694): one holding its value alone is of the value's type.
    let emptied = (d.emptied_repeats(node)).all(|r| {
        d.children(r).iter().all(|&c| match (d.kind(c), d.str(c)) {
            (NodeKind::Element, "_repeatSetup") => true,
            (NodeKind::Element, "choice") if holds_its_value(d, r, c) => {
                *any |= repeat_gives_math(d, r, depth);
                repeat_gives_math(d, r, depth)
            }
            _ => one_choice(d, c, any, depth),
        })
    });
    emptied
        && d.children(node).iter().all(|&c| {
            // Those of a `<conditionalContent>` too, shown or not (TYPES-1.1).
            if let Some(cases) = d.choice_cases(c) {
                return (cases.iter().flat_map(|k| &k.choices))
                    .all(|&c| one_choice(d, c, any, depth));
            }
            one_choice(d, c, any, depth)
        })
}

/// [`choices_are_maths`] of one child.
fn one_choice(d: &Dast, c: NodeId, any: &mut bool, depth: usize) -> bool {
    match (d.kind(c), d.str(c)) {
        (NodeKind::Text, text) => text.trim().is_empty(),
        (NodeKind::Element, "label") => true,
        (NodeKind::Element, "choice") => match d.children(c) {
            &[one] if holds_math(d, one, depth) => {
                *any = true;
                true
            }
            _ => false,
        },
        (NodeKind::Element, "shuffle" | "sort" | "group") => choices_are_maths(d, c, any, depth),
        // A bare reference to a choice adds none (choiceInput.choice-reference,
        // #5866).
        (NodeKind::Macro, _) => names_a_choice(d, c),
        _ => false,
    }
}

/// Whether reference `m` names choices alone: every element of its name one.
fn names_a_choice(d: &Dast, m: NodeId) -> bool {
    let Some(&name) = d.macro_path(m).last().filter(|_| !d.macro_has_index(m)) else {
        return false;
    };
    let name = d.strings.get(name).trim();
    let mut named = NodeId::below(d.len())
        .filter(|&x| d.kind(x) == NodeKind::Element && written(d, x, "name") == Some(name))
        .peekable();
    named.peek().is_some() && named.all(|x| d.str(x) == "choice")
}

/// Whether `n`, a component or a reference to one, holds one math.
fn holds_math(d: &Dast, n: NodeId, depth: usize) -> bool {
    let is_math = |k: ValueKind| matches!(k, ValueKind::Math | ValueKind::Number);
    let kind_of = |ty: ComponentType, prop: &str| {
        (ty.prop_type(prop).and_then(|pt| pt.value_kind())).is_some_and(is_math)
    };
    match d.kind(n) {
        NodeKind::Element => ComponentType::from_tag(d.str(n)).is_some_and(|ty| {
            ty.is_notation() || ty.def().default_prop.is_some_and(|prop| kind_of(ty, prop))
        }),
        NodeKind::Macro if depth < DEEPEST && !d.is_function_macro(n) => {
            let parts: Vec<_> = d.macro_parts(n).collect();
            let indices = |i: usize| d.part_indices(parts[i]).count();
            let names = d.macro_path(n);
            let Some(last) = parts.len().checked_sub(1) else {
                return false;
            };
            let name_of = |i: usize| d.strings.get(names[i]).trim();
            let whole = (0..last).all(|i| indices(i) == 0);
            let named = |i: usize| {
                let name = name_of(i);
                NodeId::below(d.len()).filter(move |&x| {
                    d.kind(x) == NodeKind::Element && written(d, x, "name") == Some(name)
                })
            };
            let all = |i: usize, is: &dyn Fn(NodeId) -> bool| {
                let mut found = named(i).peekable();
                found.peek().is_some() && found.all(is)
            };
            // By its name, or what holds it and its name.
            match indices(last) {
                0 => {
                    whole
                        && (last == 0 && names_iteration_math(d, name_of(0), depth)
                            || all(last, &|x| holds_one(d, x, depth + 1))
                            || last == 1
                                && named(last).next().is_none()
                                && all(0, &|x| {
                                    ComponentType::from_tag(d.str(x)).is_some_and(|ty| {
                                        kind_of(ty, name_of(1))
                                            || d.str(x) == "point" && name_of(1) == "coords"
                                    })
                                }))
                }
                // An entry of a list of maths.
                1 => whole && all(last, &|x| lists_maths(d, x)),
                _ => false,
            }
        }
        _ => false,
    }
}

/// Whether element `x`, which a choice names, holds one math: a choice input
/// of maths too.
fn holds_one(d: &Dast, x: NodeId, depth: usize) -> bool {
    match d.str(x) {
        "choiceInput" => {
            let mut any = false;
            choices_are_maths(d, x, &mut any, depth) && any
        }
        // Its coordinates.
        "point" => true,
        // Of one math.
        "select" => {
            matches!(written(d, x, "type"), Some("math" | "number"))
                && d.attr_peek(x, "numToSelect").is_none()
        }
        _ => holds_math(d, x, depth),
    }
}

/// Whether choice `c` of repeat `r` holds the repeat's value alone.
fn holds_its_value(d: &Dast, r: NodeId, c: NodeId) -> bool {
    let &[m] = d.children(c) else {
        return false;
    };
    d.kind(m) == NodeKind::Macro
        && !d.macro_has_index(m)
        && matches!(d.macro_path(m), &[name] if written(d, r, "valueName") == Some(d.strings.get(name).trim()))
}

/// Whether the values of repeat `r` are maths or numbers.
fn repeat_gives_math(d: &Dast, r: NodeId, depth: usize) -> bool {
    let sequence = d.str(r) == "repeatForSequence";
    match written(d, r, "type") {
        Some(ty) => matches!(ty, "math" | "number"),
        None if sequence => d.attr_peek(r, "type").is_none(),
        None => d.attr_peek(r, "for").is_some_and(|a| {
            matches!(d.attr_children(a), &[m] if d.kind(m) == NodeKind::Macro
            && !d.macro_has_index(m)
            && depth < DEEPEST
            && (d.macro_path(m).last()).is_some_and(|&id| {
                let mut lists = NodeId::below(d.len()).filter(|&l| {
                    d.kind(l) == NodeKind::Element
                        && written(d, l, "name") == Some(d.strings.get(id).trim())
                }).peekable();
                lists.peek().is_some() && lists.all(|l| lists_maths(d, l))
            }))
        }),
    }
}

/// Whether `name` is what a repeat calls the value of an iteration, a math or
/// a number, or the iteration's place; every one that calls something so.
fn names_iteration_math(d: &Dast, name: &str, depth: usize) -> bool {
    let mut any = false;
    let all = NodeId::below(d.len()).all(|x| {
        if d.kind(x) != NodeKind::Element || !matches!(d.str(x), "repeat" | "repeatForSequence") {
            return true;
        }
        let calls = |attr: &str| written(d, x, attr).is_some_and(|n| n == name);
        if calls("indexName") {
            any = true;
            return true;
        }
        if !calls("valueName") {
            return true;
        }
        any = true;
        repeat_gives_math(d, x, depth)
    });
    any && all
}

/// The text attribute `name` of element `x` is written as, trimmed.
fn written<'d>(d: &'d Dast, x: NodeId, name: &str) -> Option<&'d str> {
    match d.attr_children(d.attr_peek(x, name)?) {
        &[k] if d.kind(k) == NodeKind::Text => Some(d.str(k).trim()),
        _ => None,
    }
}

/// Whether element `x` is a list each of whose entries is a math.
fn lists_maths(d: &Dast, x: NodeId) -> bool {
    match d.str(x) {
        "mathList" | "numberList" => true,
        "list" => matches!(written(d, x, "type"), Some("math" | "number")),
        _ => false,
    }
}

/// `<choiceInput>` whose choices each hold one math (#3731).
pub(crate) mod math {
    use super::*;

    choice_input_component! {
        /// A `<choiceInput>` whose every choice holds one math, settled at
        /// outline (TYPES-1.1, `Settle::MathChoices`): as a choice input
        /// of texts, but its selected value and values are its choices'
        /// maths, `choiceMaths`, and a math written to it chooses the
        /// choice it equals (#3731). Made by outlining, never by a tag.
        flags: [internal],
        reads_as: Math,
        selected_value: by_planner,
        // Its text the chosen choice's math's.
        text: Held(selectedValue),
        settle: MathChoices(super::math_choices)
    }
}

/// `updateSelectedIndices`: a student's choice of the places `args` (as
/// shown, from 1), in the order given, which marks the input changed (ADR
/// 0094). Of an input that selects several, each `<choice>` child's
/// `selectedRank` is requested: where its place first comes among `args`
/// (a place that names none, or one given before, is passed over), 0 when
/// it is not among them, so the input reports them in the order given, as
/// the current core keeps them; else `selectedIndex` is requested the
/// first place, or `preliminaryIndex` none for none. A disabled choice's place is passed
/// over, as the current core passes it: choosing it alone changes
/// nothing.
fn select(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let changed = view.request(Props::AT.valueChanged, 1.0);
    // An extend has none of its own: it chooses among its source's.
    let mut of = view.comp();
    let mut choices: Vec<CompIdx>;
    loop {
        choices = (view.children_of(of))
            .filter(|&k| view.type_of(k) == ComponentType::Choice)
            .collect();
        match view.referent_of(of) {
            Some(from)
                if choices.is_empty()
                    && from != of
                    && crate::components::is_choice_input(view.type_of(from)) =>
            {
                of = from;
            }
            _ => break,
        }
    }
    let order = view.sequence(0);
    // A disabled choice can't be chosen (choiceInput.choice-disabled,
    // #3760): its place is passed over.
    let disabled = |place: f64| {
        place.fract() == 0.0
            && place >= 1.0
            && order
                .get(place as usize - 1)
                .and_then(|&j| choices.get((j as usize).wrapping_sub(1)))
                .is_some_and(|&k| view.value_of(k, super::choice::Props::AT.disabled) == 1.0)
    };
    if view.value(Props::AT.selectMultiple) != 1.0 {
        let first = args.first().copied().unwrap_or(0.0);
        if disabled(first) {
            return Vec::new();
        }
        // None chosen: `selectedIndex` refuses a place that names none.
        let places = 1.0..=order.len() as f64;
        let chosen = if first.fract() == 0.0 && places.contains(&first) {
            view.request(Props::AT.selectedIndex, first)
        } else {
            view.request(Props::AT.preliminaryIndex, crate::program::MISSING)
        };
        return vec![chosen, changed];
    }
    // A fixed extend holds what is its own, and the choices are its
    // source's (INHERITANCE-1.1).
    if view.holds(Props::AT.valueChanged) {
        return Vec::new();
    }
    let args: Vec<f64> = args.iter().copied().filter(|&p| !disabled(p)).collect();
    let args = &args[..];
    // Bound to a text (choiceInput.bind): the choices chosen, a bit each,
    // which the text they name is written from.
    if !view.value(Props::AT.boundChosen).is_nan() {
        let mut mask = 0.0;
        for &place in args {
            if place.fract() != 0.0 || place < 1.0 || place > order.len() as f64 {
                continue;
            }
            let j = order[place as usize - 1];
            let bit = 2f64.powi(j as i32 - 1);
            if j.fract() == 0.0
                && j >= 1.0
                && j <= choices.len() as f64
                && (mask / bit).floor() % 2.0 == 0.0
            {
                mask += bit;
            }
        }
        return vec![view.request(Props::AT.boundChosen, mask), changed];
    }
    // Of choices that come and go, each holds the rank of its place, not
    // its own (#4447): what is chosen stays the places chosen, as the
    // current core keeps them.
    let by_place = !view.value(Props::AT.liveRanks).is_nan();
    let mut rank = vec![0.0; choices.len()];
    let mut next = 1.0;
    for &place in args {
        if place.fract() != 0.0 || place < 1.0 || place > order.len() as f64 {
            continue;
        }
        let j = order[place as usize - 1];
        let holder = if by_place { place } else { j };
        if j.fract() == 0.0
            && j >= 1.0
            && j <= choices.len() as f64
            && rank[holder as usize - 1] == 0.0
        {
            rank[holder as usize - 1] = next;
            next += 1.0;
        }
    }
    let mut out: Vec<Request> = choices
        .iter()
        .zip(rank)
        .map(|(&k, r)| view.request_of(k, super::choice::Props::AT.selectedRank, r))
        .collect();
    out.push(changed);
    out
}

/// The base of the digits of `liveRanks`, one a choice, and the most
/// choices whose digits a number holds exactly.
pub(crate) const LIVE_RANK_BASE: f64 = 16.0;
pub(crate) const MAX_LIVE_RANKS: usize = 13;

/// Whether a choice input of record `record` selects several and is
/// bound to a value (choiceInput.bind): its choices read which are chosen
/// from what it is bound to.
pub(crate) fn binds_multiple(record: &Record) -> bool {
    selects_multiple(record) && Attrs::of(record).bindValueTo.is_some()
}

/// Whether a choice input of record `record` selects several: its own
/// `selectMultiple`, or, for the input an answer makes of its
/// `<choice>`s, the answer's, which its record reads (ADR 0088).
pub(crate) fn selects_multiple(record: &Record) -> bool {
    Attrs::of(record).selectMultiple
}

/// The rank the choice at `place` (from 1, among the choices written) of
/// a choice input of record `record` that selects several starts at: its
/// place among the choices written `preSelect`, which start chosen in that
/// order (choiceInput.preselect, #3693); 0 for one not written so.
pub(crate) fn preselect_rank(record: &Record, place: usize) -> f64 {
    let choices = &Attrs::of(record).choices;
    let pre =
        |m: &crate::compile::ir::record::Member| super::choice::Attrs::of(&m.record).preSelect;
    match choices.get(place.wrapping_sub(1)) {
        Some(m) if pre(m) => (choices[..place].iter().filter(|m| pre(m)).count()) as f64,
        _ => 0.0,
    }
}

/// Whether a choice input of record `record` selects several and starts
/// with the choice its `preselectChoice` names, which its choices read
/// (choiceInput.preselect).
pub(crate) fn preselects_multiple(record: &Record) -> bool {
    let attrs = Attrs::of(record);
    selects_multiple(record)
        && attrs.preselectChoice.is_some()
        && attrs.bindValueTo.is_none()
        && !(attrs.choices.iter()).any(|m| super::choice::Attrs::of(&m.record).preSelect)
}

/// Whether a choice input of record `record` gives partial credit with
/// `selectMultiple`: its own `matchPartial` (an answer's is the answer's
/// to read).
pub(crate) fn matches_partial(record: &Record) -> bool {
    Attrs::of(record).matchPartial
}

/// Whether an extend of a `ty` can't write `shuffleOrder`: a choice input
/// shares its selection, in its referent's order (REFERENCES-1.9, #5086).
pub(crate) fn extend_takes_no_order(ty: ComponentType) -> bool {
    ty == ComponentType::ChoiceInput
}

/// What an `extend` of a choice input can't write (REFERENCES-1.9): it
/// shares its selection with its referent, so it takes neither choices
/// of its own (`doenet-e0058`) nor `shuffleOrder` (`doenet-e0059`).
fn extend_errors(ctx: &PlanCtx<'_, '_>) -> Result<()> {
    let Some(referent) = ctx.extend_shown() else {
        return Ok(());
    };
    if ctx.written_attr_nodes("shuffleOrder").is_some() {
        return Err(Error::ExtendChoiceInputShuffleOrder { referent });
    }
    if ctx.writes_child("choice") {
        return Err(Error::ExtendChoiceInputChoices { referent });
    }
    Ok(())
}

/// Whether it is a dropdown: as written on it or its source, else its
/// answer's (choiceInput.inline).
fn is_inline(ctx: &PlanCtx<'_, '_>) -> bool {
    let written = |text: String| !text.trim().eq_ignore_ascii_case("false");
    match (
        ctx.written_attr_text("inline"),
        ctx.extend_chain_attr_text("inline"),
    ) {
        (Some(text), _) | (None, Some(text)) => written(text),
        (None, None) => ctx.extend_shown().is_none() && ctx.parent_flag("inline"),
    }
}

/// `labelPosition` places a dropdown's label; a list of buttons has its
/// label above it, so there it changes nothing (choiceInput.label-position,
/// #3728). An `inline` that is no literal decides neither at load.
fn warn_label_position(ctx: &mut PlanCtx<'_, '_>, inline: bool) {
    if !inline
        && ctx.written_attr_nodes("labelPosition").is_some()
        && (ctx.written_attr_nodes("inline").is_none() || ctx.written_attr_text("inline").is_some())
    {
        ctx.warn_at_attribute(
            "labelPosition",
            "doenet-w0012",
            "labelPosition is ignored for non-inline choiceInput",
            &[],
        );
    }
}

/// What is said of an extend that writes only settings of its own, which is
/// its source again (#4989): the error of an `inline` one that can't show
/// a choice, and a warning at a `labelPosition` that places nothing.
pub(crate) fn check_extend_settings(ctx: &mut PlanCtx<'_, '_>) -> Result<()> {
    let inline = is_inline(ctx);
    warn_label_position(ctx, inline);
    if inline && ctx.written_attr_nodes("inline").is_some() {
        // A dropdown shows its choices as text.
        ctx.source_shows_no_input_in("choice")?;
    }
    Ok(())
}

/// What starts a choice input chosen and is ignored, a warning at the
/// attribute ignored (choiceInput.preselect, DIAGNOSTICS-2.8): with
/// `bindValueTo`, its `preselectChoice` and every `preSelect`, as the
/// binding decides; else a `preselectChoice` a `preSelect` wins over, and
/// in an input that chooses one, each `preSelect` after the first shown.
/// Where a shuffle (of the places `at_random`) decides which that is, each
/// of them: it differs by variant, and a diagnostic is the same in every
/// variant (DIAGNOSTICS-1.1, #5973). `places` holds the choice at each other
/// place. A `preselectChoice` the DoenetML fixes at a place naming no choice
/// does nothing, a warning too.
fn preselect_warnings(
    ctx: &mut PlanCtx<'_, '_>,
    attrs: &Attrs,
    choices: &[Inner],
    multiple: bool,
    (places, at_random): (&[usize], std::ops::Range<usize>),
) {
    let pre_selects = |j: usize| {
        (attrs.choices.get(j)).is_some_and(|m| super::choice::Attrs::of(&m.record).preSelect)
    };
    let pre: Vec<usize> = (places.iter().map(|&k| k - 1))
        .filter(|&j| pre_selects(j))
        .collect();
    // A shuffle moves a choice only among its own places, so the places
    // before them are shown first.
    let drawn: Vec<usize> = (at_random.map(|k| places[k] - 1))
        .filter(|&j| pre_selects(j))
        .collect();
    let by_shuffle = drawn.len() > 1 && drawn.contains(&pre[0]);
    let written = attrs.preselectChoice.is_some();
    let ignored_pre: &[usize] = match () {
        _ if attrs.bindValueTo.is_some() => &pre,
        _ if multiple || pre.is_empty() => &[],
        _ if by_shuffle => &pre,
        _ => &pre[1..],
    };
    for &j in ignored_pre {
        if let Some(child) = choices.get(j) {
            ctx.warn_at_child_attribute(
                child,
                "preSelect",
                crate::diagnostics::IGNORED,
                "preSelect ignored: another choice starts chosen, or the choice input is bound",
                &if attrs.bindValueTo.is_some() {
                    crate::diagnostics::ignored_beside("preSelect", "bindValueTo")
                } else if by_shuffle && drawn.contains(&j) {
                    crate::diagnostics::ignored("preSelect", "firstShown")
                } else {
                    crate::diagnostics::ignored("preSelect", "alreadyChosen")
                },
            );
        }
    }
    if !written {
        return;
    }
    if attrs.bindValueTo.is_some() || !pre.is_empty() {
        ctx.warn_at_attribute(
            "preselectChoice",
            crate::diagnostics::IGNORED,
            "preselectChoice ignored: a choice with preSelect starts chosen, or the choice input is bound",
            &crate::diagnostics::ignored_beside(
                "preselectChoice",
                match &attrs.bindValueTo {
                    Some(_) => "bindValueTo",
                    None => "preSelect",
                },
            ),
        );
        return;
    }
    let n = attrs.choices.len() as f64;
    if let Some(Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v))) = attrs.preselectChoice
        && !(v.fract() == 0.0 && v >= 1.0 && v <= n)
    {
        // Written so, an error at it, read as not written (DIAGNOSTICS-2.8,
        // #5234).
        ctx.error_at_attribute(
            "preselectChoice",
            PRESELECT_NO_CHOICE,
            "`preselectChoice` names no choice, so it is read as not written and nothing starts chosen.",
            &[],
        );
    }
    // One a reader's value gives may name no choice: an info at it, at
    // load, read as not written meanwhile (DIAGNOSTICS-2.9, #5180).
    let reader_decides = attrs.preselectChoice.as_ref().is_some_and(|s| {
        ctx.input_may_leave_invalid(s, |v| v.fract() == 0.0 && v >= 1.0 && v <= n)
            .is_some()
    });
    if reader_decides {
        use crate::diagnostics::Meanwhile;
        ctx.info_at_attribute(
            Some("preselectChoice"),
            "cells-setting-default",
            "`preselectChoice` is read from what a reader enters: while that names no choice, it is read as not written",
            &crate::diagnostics::meanwhile_args("preselectChoice", Meanwhile::Unwritten),
        );
    }
}

/// The most choices a `selectMultiple` input bound to a text has: one
/// bit of a number each ([`SymKind::TextItemsNamed`]).
const MAX_BOUND_CHOICES: usize = 30;

/// A `preselectChoice` naming no choice.
const PRESELECT_NO_CHOICE: &str = "cells-preselect-no-choice";

/// Its choices must be `<choice>` elements. `choiceOrder` is the
/// positions in order, or a shuffle of them by a draw (of all but the
/// last, with `preserveLastChoice`). With `selectMultiple`, what is
/// chosen is its choices' flags.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let inline = is_inline(ctx);
    // An inline choice input written with an input in a choice: the
    // dropdown shows the choice as text, so the input is an error at it,
    // in a choice an extend may not add too (REFERENCES-1.11).
    if let Err(error) = extend_errors(ctx) {
        return Err(
            match inline
                .then(|| ctx.input_in_error("choice", "choice"))
                .flatten()
            {
                Some((mark, input)) => Error::Several(vec![
                    error,
                    Error::AtNode {
                        mark,
                        error: Box::new(input),
                    },
                ]),
                None => error,
            },
        );
    }
    if inline {
        ctx.error_at_input_in("choice", "choice");
    }
    let attrs = Attrs::of(ctx.record());
    warn_label_position(ctx, inline);
    if inline {
        // A dropdown shows its choices as text.
        ctx.source_shows_no_input_in("choice")?;
    }
    let multiple = attrs.selectMultiple;
    if multiple && attrs.selectedIndex.is_some() {
        return Err(Error::Unsupported(
            "<choiceInput selectMultiple selectedIndex>: choose with each <choice>".into(),
        ));
    }
    let n = attrs.choices.len();
    // Its places chosen are sorted and counted by vector operators, as
    // an answer's choices are chosen among (`MAX_CHOICES`).
    if multiple && n > crate::limits::MAX_CHOICES {
        return Err(Error::Unsupported(format!(
            "<choiceInput selectMultiple> of more than {} choices",
            crate::limits::MAX_CHOICES
        )));
    }
    let base = (n + 1) as f64;
    let at = Props::PORTS;
    let mut wiring = ElemWiring::with_list(ctx.component_type(), n);
    // How many of the positions are shuffled: none without
    // `shuffleOrder`, all but the last with `preserveLastChoice`.
    let shuffled = match (attrs.shuffleOrder, attrs.preserveLastChoice) {
        (false, _) => 0,
        (true, false) => n,
        (true, true) => n.saturating_sub(1),
    };
    let mut order: Vec<Wire> = Vec::with_capacity(n);
    let mut shuffled_ports: Vec<Port> = Vec::new();
    if shuffled > 1 {
        if shuffled > crate::limits::MAX_VEC_IN - 1 {
            return Err(Error::Unsupported(format!(
                "<choiceInput shuffleOrder> of more than {} choices",
                crate::limits::MAX_VEC_IN - 1
            )));
        }
        // What decides the order drawn: the choices, and which of them
        // are shuffled.
        let draw = wiring.draw(DrawOn {
            attrs: &[attr::shuffleOrder, attr::preserveLastChoice],
            children: true,
            resample: None,
        });
        let mut args = vec![draw];
        args.extend((1..=shuffled).map(|k| wiring.hidden(Source::constant(k as f64))));
        let ports = wiring.hidden_vector(VecOp::Shuffle { n: byte(shuffled) }, args);
        shuffled_ports.extend(ports.iter().copied());
        order.extend(ports.into_iter().map(Wire::own));
    }
    order.extend((order.len() + 1..=n).map(|k| Wire::constant(k as f64)));
    if let Some(error) = ctx.grouped_choices() {
        return Err(error);
    }
    // The order as ports: what is shown at each place, among the choices.
    // Only a shuffled order is read by its ports: written order is its
    // places themselves.
    let mut order_ports: Vec<Port> = shuffled_ports.clone();
    if shuffled > 1 {
        for k in shuffled_ports.len() + 1..=n {
            order_ports.push(wiring.hidden(Source::constant(k as f64)));
        }
    }
    // A `<shuffle>` or a `<sort>` among the choices orders its run of them
    // (#3694): a sort by their texts, written literally, when compiled; a
    // shuffle drawn at load from the seed, as `shuffleOrder` draws.
    let runs = if shuffled > 1 {
        Vec::new()
    } else {
        ctx.choice_runs()
    };
    let conditionals = ctx.choice_conditionals()?;
    let permuted = shuffled > 1 || !runs.is_empty() || !conditionals.is_empty();
    // Each place's choice, but for the places a shuffle orders at load.
    let mut places: Vec<usize> = (1..=n).collect();
    let at_random = match runs.iter().find(|r| r.shuffle) {
        Some(r) => r.start..r.end,
        None => 0..shuffled,
    };
    if !runs.is_empty() {
        if runs.iter().filter(|r| r.shuffle).count() > 1 {
            return Err(Error::Unsupported(
                "more than one <shuffle> among the choices".into(),
            ));
        }
        for r in runs.iter().filter(|r| !r.shuffle) {
            let Some(texts) = r.texts.iter().cloned().collect::<Option<Vec<String>>>() else {
                return Err(Error::Unsupported(
                    "a <sort> of choices that hold more than text".into(),
                ));
            };
            let mut run: Vec<usize> = (r.start..r.end).collect();
            run.order_by(|&a, &b| texts[a - r.start].cmp(&texts[b - r.start]));
            for (j, k) in run.into_iter().enumerate() {
                places[r.start + j] = k + 1;
            }
        }
        let mut ports: Vec<Port> = places
            .iter()
            .map(|&k| wiring.hidden(Source::constant(k as f64)))
            .collect();
        if let Some(r) = runs.iter().find(|r| r.shuffle)
            && r.end - r.start > 1
        {
            let draw = wiring.draw(DrawOn {
                attrs: &[],
                children: true,
                resample: None,
            });
            let mut args = vec![draw];
            args.extend((r.start + 1..=r.end).map(|k| wiring.hidden(Source::constant(k as f64))));
            let drawn = wiring.hidden_vector(
                VecOp::Shuffle {
                    n: byte(r.end - r.start),
                },
                args,
            );
            for (j, p) in drawn.into_iter().enumerate() {
                ports[r.start + j] = p;
            }
        }
        order = ports.iter().map(|&p| Wire::own(p)).collect();
        order_ports = ports;
    }
    // The choices of the cases shown, in the order written, are those
    // there are (#4447): each place's the next one shown, missing past
    // them, and how many.
    let mut live_choices = None;
    if !conditionals.is_empty() {
        if n >= usize::from(u8::MAX)
            || (attrs.choices.iter()).any(|m| super::choice::Attrs::of(&m.record).preSelect)
        {
            return Err(Error::Unsupported(
                "a <conditionalContent> among the choices of a <choiceInput> with preSelect".into(),
            ));
        }
        if multiple && n > MAX_LIVE_RANKS {
            return Err(Error::Unsupported(format!(
                "a <conditionalContent> among more than {MAX_LIVE_RANKS} choices of a <choiceInput selectMultiple>"
            )));
        }
        // Each choice's place among them all, as ordered, while it is
        // shown, else 0. Drawn in an order (a shuffle), one choice coming
        // or going leaves the others in theirs.
        let mut ranks: Vec<Port> = if order_ports.is_empty() {
            (1..=n)
                .map(|k| wiring.hidden(Source::constant(k as f64)))
                .collect()
        } else {
            wiring.hidden_vector(VecOp::ChosenPlaces { n: byte(n) }, order_ports.clone())
        };
        ranks.truncate(n);
        for (start, cases) in conditionals {
            let mut k = start;
            // Whether no case before it is shown.
            let mut open: Option<Port> = None;
            for case in cases {
                let holds = match &case.condition {
                    Some(nodes) => Some(ctx.condition(nodes, &mut wiring)?),
                    None => None,
                };
                let shown = match (open, holds) {
                    (Some(o), Some(h)) => {
                        Some(wiring.hidden(Source::computed(OpSpec::Mul, vec![o, h])))
                    }
                    (one, None) | (None, one) => one,
                };
                if let Some(h) = holds {
                    let not = wiring.hidden(Source::computed(OpSpec::Not, vec![h]));
                    open = Some(match open {
                        Some(o) => wiring.hidden(Source::computed(OpSpec::Mul, vec![o, not])),
                        None => not,
                    });
                }
                for _ in &case.choices {
                    if let (Some(shown), Some(rank)) = (shown, ranks.get_mut(k)) {
                        *rank = wiring.hidden(Source::computed(OpSpec::Mul, vec![shown, *rank]));
                    }
                    k += 1;
                }
            }
        }
        let mut ports = wiring.hidden_vector(VecOp::ChosenPlaces { n: byte(n) }, ranks);
        live_choices = ports.pop();
        // No choice shown: the first is 0, where one never named is missing.
        if let Some(first) = ports.first_mut() {
            *first = wiring.hidden(Source::computed_k(OpSpec::NanTo, *first, 0.0));
        }
        order = ports.iter().map(|&p| Wire::own(p)).collect();
        order_ports = ports;
    }
    // The choice at place `place` (as shown), by its place among the
    // choices: `choiceOrder` there; missing for no place.
    let choice_at = |wiring: &mut ElemWiring, place: Port| -> Port {
        if permuted {
            let mut args = vec![place];
            args.extend(order_ports.iter().copied());
            wiring.hidden(Source::computed(
                OpSpec::Vec(VecOp::Choose { n: byte(n) }),
                args,
            ))
        } else {
            wiring.hidden(Source::computed_k(OpSpec::ChoiceIndex, place, n as f64))
        }
    };
    // The texts of the choices; a copy whose choices are its referent's
    // has none of its own to read.
    let choices = ctx.children_playing(crate::components::Role::Choice);
    let own_choices = choices.len() == n && n > 0;
    let texts: Vec<Port> = if own_choices {
        choices
            .iter()
            .map(|c| wiring.hidden(c.port(super::choice::Props::PORTS.text)))
            .collect()
    } else {
        Vec::new()
    };
    // The text of the choice at `choice` (its place among the choices),
    // missing for none, or none to read.
    let text_of = |choice: Port| -> Wire {
        if texts.is_empty() {
            return Wire::absent();
        }
        let mut args = vec![choice];
        args.extend(texts.iter().copied());
        Source::computed(OpSpec::Vec(VecOp::Choose { n: byte(n) }), args).into()
    };
    let mut live_ranks = match live_choices {
        Some(_) => Wire::constant(0.0),
        None => Wire::absent(),
    };
    // The places chosen, as shown, and how many: with `selectMultiple`
    // from the choices' flags, else the one `selectedIndex` names.
    let bound_multiple = multiple && attrs.bindValueTo.is_some();
    // The rank each choice holds.
    let mut place_ranks: Vec<Port> = Vec::new();
    let (first, indices, count): (Wire, Vec<Port>, Wire) = if multiple && own_choices {
        let ranks: Vec<Port> = choices
            .iter()
            .map(|c| wiring.hidden(c.port(super::choice::Props::PORTS.selectedRank)))
            .collect();
        // The rank of the choice shown at each place.
        let shown: Vec<Port> = (1..=n)
            .map(|j| {
                if permuted && live_choices.is_none() {
                    let mut args = vec![order_ports[j - 1]];
                    args.extend(ranks.iter().copied());
                    wiring.hidden(Source::computed(
                        OpSpec::Vec(VecOp::Choose { n: byte(n) }),
                        args,
                    ))
                } else {
                    ranks[j - 1]
                }
            })
            .collect();
        // A shuffle's are its choices', whose order is given beside them; of
        // choices that come and go, each holds the rank of its place.
        place_ranks.clone_from(&ranks);
        if live_choices.is_some() {
            // Each place's choice's digit, by what it is worth: none of a
            // place with no choice.
            let worth: Vec<Port> = (0..n)
                .map(|k| wiring.hidden(Source::constant(LIVE_RANK_BASE.powi(k as i32))))
                .collect();
            let digits: Vec<Port> = (order_ports.iter().zip(&shown))
                .map(|(&k, &rank)| {
                    let mut args = vec![k];
                    args.extend(worth.iter().copied());
                    let worth = wiring.hidden(Source::computed(
                        OpSpec::Vec(VecOp::Choose { n: byte(n) }),
                        args,
                    ));
                    let worth = wiring.hidden(Source::computed_k(OpSpec::NanTo, worth, 0.0));
                    let digit = wiring.hidden(Source::computed_k(OpSpec::Add, rank, 1.0));
                    wiring.hidden(Source::computed(OpSpec::Mul, vec![worth, digit]))
                })
                .collect();
            live_ranks = Source::vector(
                VecOp::Reduce {
                    op: crate::program::Reduction::Sum,
                    n: byte(n),
                },
                digits,
            )
            .into();
        }
        // Whether the choice shown at each place is chosen: in document
        // order, the choice's own `selected`.
        let chosen: Vec<Port> = if permuted {
            shown
                .iter()
                .map(|&r| wiring.hidden(Source::op(OpSpec::Lt, vec![Arg::Const(0.0), Arg::Own(r)])))
                .collect()
        } else {
            choices
                .iter()
                .map(|c| wiring.hidden(c.port(super::choice::Props::PORTS.selected)))
                .collect()
        };
        // Not bound: the places chosen from the ranks alone, so a place
        // written to an entry chooses it there (#3695).
        let written = !bound_multiple && n < usize::from(u8::MAX);
        let mut listed = None;
        let indices: Vec<Port> = if written {
            let mut places = wiring.hidden_vector(VecOp::ChosenPlaces { n: byte(n) }, shown);
            listed = places.pop();
            places
        } else {
            // Each place chosen as its rank then its place in one number
            // (`rank * base + j`), else past every one (`j / 0`), sorted: the
            // places chosen first, in the order chosen. The ranks are 1 to
            // the number chosen (the action writes them so), so the `k`-th
            // key's place is it less `k * base`. A request on `selectedIndex`
            // stops at the sort, as no request writes a choice's rank.
            let keys: Vec<Port> = shown
                .iter()
                .zip(&chosen)
                .enumerate()
                .map(|(j, (&r, &c))| {
                    // Bound to a text, the choices it names are chosen in the
                    // order shown (choiceInput.bind): each keyed by its place.
                    let key = if bound_multiple {
                        wiring.hidden(Source::constant((j + 1) as f64))
                    } else {
                        let scaled = wiring.hidden(Source::computed_k(OpSpec::Mul, r, base));
                        wiring.hidden(Source::computed_k(OpSpec::Add, scaled, (j + 1) as f64))
                    };
                    wiring.hidden(Source::computed(OpSpec::Div, vec![key, c]))
                })
                .collect();
            let sorted = wiring.hidden_vector(
                VecOp::Sort {
                    n: byte(n),
                    decreasing: false,
                },
                keys,
            );
            sorted
                .iter()
                .enumerate()
                .map(|(k, &key)| {
                    let lead = if bound_multiple {
                        0.0
                    } else {
                        (k + 1) as f64 * base
                    };
                    let place = wiring.hidden(Source::computed_k(OpSpec::Sub, key, lead));
                    wiring.hidden(Source::computed_k(OpSpec::ChoiceIndex, place, n as f64))
                })
                .collect()
        };
        let count = match listed {
            // Read with the places, the list they are is one value, which a
            // list input bound to it writes (#3695).
            Some(count) => Wire::own(count),
            None => Source::vector(
                VecOp::Reduce {
                    op: crate::program::Reduction::Sum,
                    n: byte(n),
                },
                chosen,
            )
            .into(),
        };
        (Wire::own(indices[0]), indices, count)
    } else if multiple {
        // A copy whose choices are its referent's: nothing to read.
        let none: Vec<Port> = (0..n)
            .map(|_| {
                wiring.hidden(Source::op(
                    OpSpec::ChoiceIndex,
                    vec![Arg::Const(0.0), Arg::Const(0.0)],
                ))
            })
            .collect();
        (Wire::absent(), none, Wire::absent())
    } else {
        let one = Source::computed_k(OpSpec::ChoiceIndex, at.preliminaryIndex, n as f64);
        let chosen = wiring.hidden(Source::op(
            OpSpec::Lt,
            vec![Arg::Const(0.0), Arg::Own(at.selectedIndex)],
        ));
        let mut indices = Vec::with_capacity(n);
        if n > 0 {
            indices.push(at.selectedIndex);
        }
        for _ in 1..n {
            indices.push(wiring.hidden(Source::op(
                OpSpec::ChoiceIndex,
                vec![Arg::Const(0.0), Arg::Const(0.0)],
            )));
        }
        (one.into(), indices, Wire::own(chosen))
    };
    // The choice chosen first, by its place among the choices, 0 for
    // none (a missing index chooses none).
    let first_place = match indices.first() {
        Some(&k) if multiple => k,
        _ => at.selectedIndex,
    };
    let first_choice = choice_at(&mut wiring, first_place);
    let selected_choice = Source::computed_k(OpSpec::NanTo, first_choice, 0.0);
    // The choice its answer last submitted, by its place among the
    // choices, as `selectedChoice` reads `selectedIndex`; 0 for none, and
    // outside an answer or of one choosing several (#3755).
    let submitted_choice = match ctx.ancestor_prop(|ty| ty == ComponentType::Answer, "submitted") {
        Some(Some(submitted)) if !multiple => {
            let place = wiring.hidden(submitted);
            // Of choices that come and go, the answer records the choice
            // itself (#4447, `plan_choice_answer`).
            let choice = if live_choices.is_some() {
                place
            } else {
                choice_at(&mut wiring, place)
            };
            Source::computed_k(OpSpec::NanTo, choice, 0.0)
        }
        _ => Source::constant(0.0),
    };
    // The chosen and the submitted choice's text as its answer's
    // response, blank for none (the first branch), as the current core's
    // response is.
    let mut response_text = |place: Port| {
        if texts.is_empty() {
            return Source::absent();
        }
        let mut args = vec![wiring.hidden(Source::computed_k(OpSpec::Add, place, 1.0))];
        // The missing value, a value of every type, shown blank (ADR 0046).
        args.push(wiring.hidden(Source::constant(crate::program::MISSING)));
        args.extend(texts.iter().copied());
        Source::computed(OpSpec::Vec(VecOp::Choose { n: byte(n + 1) }), args)
    };
    let response_value = response_text(at.selectedChoice);
    let submitted_value = response_text(at.submittedChoice);
    // With `selectMultiple`, its answer's response: the texts of the
    // choices chosen, and of those its answer last submitted, by the
    // places in its `submittedIndices`, joined by commas, a choice not
    // chosen (past the count) left out (#3762).
    let (response_values, submitted_values) = if multiple && !texts.is_empty() && n <= 64 {
        let empty = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(ctx.intern("")))));
        let named = |wiring: &mut ElemWiring, choice: Port| -> Port {
            let mut args = vec![
                wiring.hidden(Source::computed_k(OpSpec::Add, choice, 1.0)),
                empty,
            ];
            args.extend(texts.iter().copied());
            wiring.hidden(Source::computed(
                OpSpec::Vec(VecOp::Choose { n: byte(n + 1) }),
                args,
            ))
        };
        let joined = |inputs: Vec<Port>| {
            Source::computed(
                OpSpec::Sym(SymKind::JoinWith {
                    n: byte(inputs.len()),
                    kinds: 0,
                    sep: crate::program::texts::Sep::Commas,
                }),
                inputs,
            )
        };
        // Of its own choices, read from their ranks, below.
        let chosen: Vec<Port> = indices
            .iter()
            .filter(|_| place_ranks.is_empty())
            .map(|&k| {
                let c = choice_at(&mut wiring, k);
                named(&mut wiring, c)
            })
            .collect();
        let mut submitted = Vec::with_capacity(n);
        for k in 1..=n {
            let Some(place) = ctx.answer_list_entry("submittedIndices", k as i64) else {
                break;
            };
            let place = wiring.hidden(place);
            // Of choices that come and go, the choice itself.
            let c = if live_choices.is_some() {
                place
            } else {
                choice_at(&mut wiring, place)
            };
            submitted.push(named(&mut wiring, c));
        }
        let submitted = match ctx.ancestor_prop(|ty| ty == ComponentType::Answer, "numSubmissions")
        {
            Some(Some(num)) if submitted.len() == n => {
                let num = wiring.hidden(num);
                let ever =
                    wiring.hidden(Source::op(OpSpec::Lt, vec![Arg::Const(0.0), Arg::Own(num)]));
                let at = wiring.hidden(Source::computed_k(OpSpec::Add, ever, 1.0));
                let missing = wiring.hidden(Source::constant(crate::program::MISSING));
                let all = wiring.hidden(joined(submitted));
                Source::computed(OpSpec::Vec(VecOp::Choose { n: 2 }), vec![at, missing, all])
            }
            _ => Source::absent(),
        };
        let chosen = if chosen.is_empty() {
            Source::absent()
        } else {
            joined(chosen)
        };
        (chosen, submitted)
    } else {
        (Source::absent(), Source::absent())
    };
    // The choices' texts in the order shown (#2995): in written order,
    // their own.
    let shown_ports: Vec<Port> = if texts.is_empty() {
        Vec::new()
    } else if permuted {
        order_ports
            .iter()
            .map(|&k| {
                let mut args = vec![k];
                args.extend(texts.iter().copied());
                wiring.hidden(Source::computed(
                    OpSpec::Vec(VecOp::Choose { n: byte(n) }),
                    args,
                ))
            })
            .collect()
    } else {
        texts.clone()
    };
    // A text written to it chooses the choices it names (#3695).
    let response_values = if place_ranks.is_empty() || shown_ports.is_empty() || n > 64 {
        response_values
    } else {
        let ordered = permuted && live_choices.is_none();
        let args = if ordered {
            [&place_ranks[..], &texts, &order_ports].concat()
        } else {
            [&place_ranks[..], &shown_ports].concat()
        };
        Source::computed(
            OpSpec::Sym(SymKind::TextsRanked {
                n: byte(n),
                ordered,
            }),
            args,
        )
    };
    // Where its places can be written (#3695): one place chosen, or of
    // several, its choices its own and not bound; its texts then the texts
    // shown at its places, so a text written to one chooses the
    // choice it names there.
    let places_written = (!multiple || (own_choices && attrs.bindValueTo.is_none()))
        && !texts.is_empty()
        && n < usize::from(u8::MAX);
    // An entry past those chosen is the missing value, a blank (#3691).
    let missing = (places_written && multiple)
        .then(|| wiring.hidden(Source::constant(crate::program::MISSING)));
    let text_at = |wiring: &mut ElemWiring, place: Port, texts: &[Port]| {
        let mut args = vec![
            place,
            missing.expect("built where entries are text at places"),
        ];
        args.extend(texts.iter().copied());
        wiring.hidden(Source::computed(
            OpSpec::Sym(crate::program::SymKind::PlaceText { n: byte(n) }),
            args,
        ))
    };
    // Of math choices (#3731): its choices' maths in the order shown,
    // and a value the math shown at its place, the missing value (a
    // blank) for none, so a math written to it chooses the choice it
    // equals and one equal to none is refused.
    let of_maths = ctx.component_type() == ComponentType::MathChoiceInput;
    let shown_maths: Option<Vec<Port>> =
        (of_maths && own_choices && n >= 1 && n <= usize::from(u8::MAX)).then(|| {
            let maths: Vec<Port> = choices
                .iter()
                .map(|c| wiring.hidden(c.port(super::choice::Props::PORTS.math)))
                .collect();
            if !permuted {
                return maths;
            }
            order_ports
                .iter()
                .map(|&k| {
                    let mut args = vec![k];
                    args.extend(maths.iter().copied());
                    wiring.hidden(Source::computed(
                        OpSpec::Vec(VecOp::Choose { n: byte(n) }),
                        args,
                    ))
                })
                .collect()
        });
    let math_at = |wiring: &mut ElemWiring, place: Port, maths: &[Port]| {
        let none = wiring.hidden(Source::constant(crate::program::MISSING));
        let mut args = vec![place, none];
        args.extend(maths.iter().copied());
        Source::computed(
            OpSpec::Sym(crate::program::SymKind::PlaceMath {
                n: byte(maths.len()),
            }),
            args,
        )
    };
    // The first is the choice chosen first's.
    let values: Vec<Wire> = indices
        .iter()
        .enumerate()
        .map(|(i, &k)| {
            if let Some(maths) = &shown_maths {
                let value = math_at(&mut wiring, k, maths);
                return Wire::own(wiring.hidden(value));
            }
            // Of maths but none of its own (a copy, #4426): the blank,
            // as one of texts is the empty text.
            if of_maths {
                return Source::constant(crate::program::MISSING).into();
            }
            if places_written && multiple {
                return Wire::own(text_at(&mut wiring, k, &shown_ports));
            }
            let choice = if i == 0 {
                first_choice
            } else {
                choice_at(&mut wiring, k)
            };
            text_of(choice)
        })
        .collect();
    // Where it starts chosen (#2995): its `selectedIndex`; else, in
    // written order, the first of its choices written `preSelect`; else
    // its `preselectChoice`, a place as shown, or a value it starts as;
    // else none.
    let preselected = attrs
        .choices
        .iter()
        .position(|m| super::choice::Attrs::of(&m.record).preSelect)
        .filter(|_| !permuted);
    preselect_warnings(ctx, &attrs, &choices, multiple, (&places, at_random));
    // In a shuffled or sorted input, the first `preSelect` choice shown
    // (choiceInput.preselect): at each place, the place where the choice
    // shown there is written so, else past every place; the least, past
    // every place read as none.
    let pre_flags: Vec<f64> = attrs
        .choices
        .iter()
        .map(|m| f64::from(u8::from(super::choice::Attrs::of(&m.record).preSelect)))
        .collect();
    let first_shown_pre =
        (permuted && !multiple && pre_flags.contains(&1.0) && n == pre_flags.len()).then(|| {
            let past = (n + 1) as f64;
            let flags: Vec<Port> = pre_flags
                .iter()
                .map(|&f| wiring.hidden(Source::constant(f)))
                .collect();
            let keys: Vec<Port> = order_ports
                .iter()
                .enumerate()
                .map(|(i, &k)| {
                    let mut args = vec![k];
                    args.extend(flags.iter().copied());
                    let is_pre = wiring.hidden(Source::computed(
                        OpSpec::Vec(VecOp::Choose { n: byte(n) }),
                        args,
                    ));
                    // `past` less (`past` - place) where it is one.
                    let less = wiring.hidden(Source::computed_k(
                        OpSpec::Mul,
                        is_pre,
                        (i + 1) as f64 - past,
                    ));
                    wiring.hidden(Source::computed_k(OpSpec::Add, less, past))
                })
                .collect();
            let least = wiring.hidden(Source::vector(
                VecOp::Reduce {
                    op: crate::program::Reduction::Min,
                    n: byte(n),
                },
                keys,
            ));
            let some = wiring.hidden(Source::op(
                OpSpec::Lt,
                vec![Arg::Own(least), Arg::Const(past)],
            ));
            let place = wiring.hidden(Source::computed(OpSpec::Mul, vec![least, some]));
            // Drawn at build, then the student's: a seed.
            Wire::from(Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(Arg::Own(
                place,
            )))))
        });
    let own_preselects = preselects_multiple(ctx.record()) && own_choices;
    let preselected_choice: Wire = match &attrs.preselectChoice {
        Some(s) if own_preselects => {
            let place = wiring.hidden(s.clone());
            // Of choices that come and go, each holds the rank of its place.
            if live_choices.is_some() {
                Wire::own(place)
            } else {
                Wire::own(choice_at(&mut wiring, place))
            }
        }
        _ => Wire::absent(),
    };
    let start: Wire = match (attrs.selectedIndex, preselected, attrs.preselectChoice) {
        (Some(s), _, _) => s.into(),
        (None, Some(j), _) => Source::given((j + 1) as f64).into(),
        (None, None, _) if first_shown_pre.is_some() => first_shown_pre.expect("checked"),
        (None, None, Some(s)) if !multiple && !matches!(s, Source::Leaf(_)) => {
            // Followed until the reader chooses, as a prefill is
            // (INTERACTION-1.1).
            let chosen = wiring.param(param::CHOSEN, 0.0);
            let named = wiring.hidden(s);
            let held = wiring.hidden_wire(Wire::given(GivenId::Children(0), 0.0));
            Source::vector(VecOp::Follow, vec![chosen, named, held]).into()
        }
        (None, None, Some(s)) => s.into(),
        (None, None, None) => Source::given(0.0).into(),
    };
    wiring.set_sequence("choiceOrder", order);
    wiring.set_sequence(
        "selectedIndices",
        indices.into_iter().map(Wire::own).collect(),
    );
    wiring.set_sequence("selectedValues", values);
    // Its text is the text shown at its first place, so a text written to
    // it chooses the choice it names there, letter case and the spaces
    // around it ignored, and one naming none is refused (#3695).
    let selected_value = if let Some(maths) = &shown_maths {
        math_at(&mut wiring, at.selectedIndex, maths)
    } else if of_maths && n == 0 {
        // No choices (a repeat over an empty list, #3694): a math, the
        // blank, which a point reads as one.
        Source::Leaf(Leaf::GivenMath(None))
    } else if of_maths {
        Source::constant(crate::program::MISSING)
    } else if places_written && !shown_ports.is_empty() {
        // The blank for none (choiceInput.choose, #3722).
        let none = wiring.hidden(Source::Leaf(Leaf::missing_text()));
        let mut args = vec![at.selectedIndex, none];
        args.extend(shown_ports.iter().copied());
        Source::computed(
            OpSpec::Sym(crate::program::SymKind::PlaceText { n: byte(n) }),
            args,
        )
    } else if texts.is_empty() {
        Source::absent()
    } else {
        // The text of the choice chosen, the blank for none (the first
        // branch; #3722).
        let mut args = vec![wiring.hidden(Source::computed_k(OpSpec::Add, at.selectedChoice, 1.0))];
        args.push(wiring.hidden(Source::Leaf(Leaf::missing_text())));
        args.extend(texts.iter().copied());
        Source::computed(OpSpec::Vec(VecOp::Choose { n: byte(n + 1) }), args)
    };
    let shown_texts: Vec<Wire> = if shown_ports.is_empty() {
        (0..n).map(|_| Wire::absent()).collect()
    } else {
        shown_ports.iter().map(|&t| Wire::own(t)).collect()
    };
    // Bound to a value (choiceInput.bind): the place of the choice shown
    // whose text is its text, letter case and the spaces around ignored
    // (#3695), 0 for none; choosing writes the text of the choice chosen.
    let bound: Option<Wire> = match attrs.bindValueTo {
        Some(p) if !multiple && own_choices && n <= usize::from(u8::MAX) => {
            use crate::program::SymKind;
            // Another choice input's values chosen: their text (#2995).
            let chosen = ctx.chosen_texts(p);
            // A math names the choice whose text, read as math, it is as
            // written, and choosing writes that math.
            // A number names the choice whose text is that number.
            let kind = match chosen {
                Some(_) => Some(ValueKind::Text),
                None => ctx.entry_kind(&ListEntry::Ref(p)),
            };
            let (math, number) = match kind {
                Some(ValueKind::Math) => (true, false),
                Some(ValueKind::Number) => (false, true),
                Some(ValueKind::Text) => (false, false),
                // A list, a point, a boolean: no one text names a choice
                // that choosing can write back.
                _ => {
                    return Err(Error::Unsupported(
                        "<choiceInput bindValueTo> of a list, a boolean, or of what is no one value"
                            .into(),
                    ));
                }
            };
            let (value, op) = if let Some(chosen) = chosen {
                (chosen, SymKind::TextPlace { n: byte(n) })
            } else if number {
                (Source::reference(p), SymKind::NumberPlace { n: byte(n) })
            } else if math {
                // The expression, not its numeric value.
                let bound = Source::reference(p);
                let expr = match ctx.operand_expr(&bound) {
                    Some(id) => Source::Flow(Flow::MathHandle(id, crate::program::Post::None)),
                    None => bound,
                };
                (expr, SymKind::MathPlace { n: byte(n) })
            } else {
                let text = crate::components::values::text::text_of(ctx, &mut wiring, p);
                (text, SymKind::TextPlace { n: byte(n) })
            };
            let mut args = vec![wiring.hidden(value)];
            for &t in &shown_ports {
                args.push(match () {
                    _ if math => {
                        // Its text as it shows a math (`x²`), read back.
                        wiring.hidden(Source::computed(
                            OpSpec::Sym(SymKind::ShownTextAsMath),
                            vec![t],
                        ))
                    }
                    _ if number => wiring.hidden(Source::computed(
                        OpSpec::Sym(SymKind::TextAsNumber {
                            nan: false,
                            latex: false,
                        }),
                        vec![t],
                    )),
                    _ => t,
                });
            }
            Some(Source::computed(OpSpec::Sym(op), args).into())
        }
        _ => None,
    };
    // With `selectMultiple`, bound to a text: which choices its items
    // name (choiceInput.bind), a bit a choice, which the choices read.
    let bound_chosen: Wire = match attrs.bindValueTo {
        Some(p) if multiple => {
            let chosen = ctx.chosen_texts(p);
            let text =
                chosen.is_some() || ctx.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Text);
            if !text || !own_choices || n > MAX_BOUND_CHOICES || live_choices.is_some() {
                return Err(Error::Unsupported(
                    "<choiceInput selectMultiple bindValueTo> of what is no text, with its choices copied or in a <conditionalContent>, or of more than 30 choices"
                        .into(),
                ));
            }
            let of_input = chosen.is_some();
            let text = match chosen {
                Some(chosen) => chosen,
                None => crate::components::values::text::text_of(ctx, &mut wiring, p),
            };
            let mut args = vec![wiring.hidden(text)];
            args.extend(texts.iter().copied());
            // A shuffle's order, in which a choice made writes them.
            if permuted {
                args.extend(order_ports.iter().copied());
            }
            Source::computed(
                OpSpec::Sym(crate::program::SymKind::TextItemsNamed {
                    n: byte(n),
                    ordered: permuted,
                    chosen: of_input,
                }),
                args,
            )
            .into()
        }
        _ => Wire::absent(),
    };
    wiring.set_sequence("choiceTexts", shown_texts);
    // Its choices' maths in the order shown, as their texts are: each its
    // choice's math, a blank where it holds none.
    let shown_maths: Vec<Wire> = if own_choices {
        let maths: Vec<Port> = choices
            .iter()
            .map(|c| wiring.hidden(c.port(super::choice::Props::PORTS.math)))
            .collect();
        if permuted {
            order_ports
                .iter()
                .map(|&k| {
                    let mut args = vec![k];
                    args.extend(maths.iter().copied());
                    Source::computed(OpSpec::Vec(VecOp::Choose { n: byte(n) }), args).into()
                })
                .collect()
        } else {
            maths.into_iter().map(Wire::own).collect()
        }
    } else {
        (0..n).map(|_| Wire::absent()).collect()
    };
    wiring.set_sequence("choiceMaths", shown_maths);
    // Its choices' feedbacks: each empty, and none counted, but the
    // submitted one's (#2993). A copy whose choices are its referent's
    // has none to read; past what a join reads, none either.
    let (feedbacks, feedback_entries, num_feedbacks) = if own_choices && n <= 64 {
        let counts: Vec<Port> = choices
            .iter()
            .map(|c| wiring.hidden(c.port(super::choice::Props::PORTS.numFeedbacks)))
            .collect();
        // Told apart where the document reads them, and joined from those.
        let (all, entries) = if crate::compile::reads_name("feedbacks") {
            let each: Vec<Port> = choices
                .iter()
                .map(|c| wiring.hidden(c.port(super::choice::Props::PORTS.feedbackEntries)))
                .collect();
            (
                Source::computed(
                    crate::program::texts::words_joined(1),
                    vec![Props::PORTS.feedbackEntries],
                ),
                Wire::from(Source::computed(
                    crate::program::texts::entries_joined(n),
                    each,
                )),
            )
        } else {
            let each: Vec<Port> = choices
                .iter()
                .map(|c| wiring.hidden(c.port(super::choice::Props::PORTS.feedbacks)))
                .collect();
            (
                Source::computed(crate::program::texts::words_joined(n), each),
                Wire::absent(),
            )
        };
        (
            Wire::from(all),
            entries,
            Wire::from(Source::vector(
                VecOp::Reduce {
                    op: crate::program::Reduction::Sum,
                    n: byte(n),
                },
                counts,
            )),
        )
    } else {
        (
            Wire::from(Source::Leaf(Leaf::GivenText(Some(ctx.intern(""))))),
            Wire::absent(),
            Wire::constant(0.0),
        )
    };
    wiring.set_planned(Planned {
        feedbacks,
        feedbackEntries: feedback_entries,
        numFeedbacks: num_feedbacks,
        valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
        focused: Wire::param(param::FOCUSED, 0.0),
        boundChosen: bound_chosen,
        liveRanks: live_ranks,
        preselected: preselected_choice,
        preliminaryIndex: match bound {
            _ if multiple => Wire::constant(0.0),
            Some(bound) => bound,
            None => start,
        },
        selectedIndex: first,
        selectedChoice: selected_choice.into(),
        submittedChoice: submitted_choice.into(),
        selectedValue: selected_value.into(),
        responseValue: response_value.into(),
        submittedValue: submitted_value.into(),
        responseValues: response_values.into(),
        submittedValues: submitted_values.into(),
        selectMultiple: Wire::constant(if multiple { 1.0 } else { 0.0 }),
        numSelectedIndices: count,
        numChoices: live_choices.map_or_else(|| Wire::constant(n as f64), Wire::own),
        inline: Wire::constant(if inline { 1.0 } else { 0.0 }),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "choice_input.spec.rs"]
mod spec;
