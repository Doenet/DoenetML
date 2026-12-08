//! `<choiceInput>`: its definition and its planner.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::document::{ActionView, CompIdx};
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::VecOp;
use crate::tick::Request;

component! {
    /// `<choiceInput>`: `selectedIndex` is the 1-based position of the
    /// chosen `<choice>` as shown, the missing value for none (ADR 0046,
    /// ADR 0088). The input's own state is `preliminaryIndex`, and
    /// `selectedIndex` is it when it names a choice, else missing, so a
    /// request for another index (0, NaN, a fraction, out of range)
    /// chooses none. The choices are shown in `choiceOrder`, a
    /// second public sequence over its own ports (ADR 0053), one cell a
    /// choice: entry `k` is the 1-based position among its `<choice>`
    /// children of the choice shown `k`-th. That is document order, or
    /// with `shuffleOrder` an order drawn at load from the seed (ADR 0037),
    /// the last choice kept last with `preserveLastChoice`.
    ///
    /// With `selectMultiple` (its own, or the answer's whose `<choice>`s
    /// it is made of), each `<choice>` holds whether it is chosen, an
    /// essential flag a student's selection writes, and the input derives
    /// the rest from them (ADR 0077, amended). `selectedIndices` and
    /// `selectedValues` are two more named sequences, one cell a choice: a
    /// capped list (ADR 0041 decision 2) of the chosen places as shown,
    /// in the order shown (increasing), and their texts, the first
    /// `numSelectedIndices` live and the rest missing. `selectedIndex`
    /// and `selectedValue` are the first. A bare `$ci` is the text of its
    /// choice, `selectedValue`, as the current core's `selectedValues`.
    tags: ["choiceInput"],
    flags: [copyable],
    reads_as: Text,
    roles: [ImplicitChoiceInput],
    response: Index(selectedIndex),
    needs: Label,
    list_item: Choices,
    default_prop: selectedValue,
    sequence: [choiceOrder, selectedIndices, selectedValues] quiet [selectedValues],
    props {
        preliminaryIndex: attr(0.0) { attribute: selectedIndex },
        // `ChoiceIndex` over `preliminaryIndex`, with the number of choices;
        // with `selectMultiple` the first place chosen.
        selectedIndex: by_planner { interactive, rendered },
        // The place among its choices, from 1, of the one chosen (the one
        // `choiceOrder` names at `selectedIndex`), 0 for none (ADR 0077).
        selectedChoice: by_planner,
        // The chosen choice's text, empty for none (ADR 0077).
        selectedValue: by_planner { text },
        // Whether a student changed it: the bridge writes 1 with a
        // student's write (ADR 0094).
        valueChanged: by_planner { interactive },
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::INPUT_LABEL_POSITIONS) { rendered },
        // Whether several may be chosen (ADR 0077, amended).
        selectMultiple: by_planner { boolean, rendered },
        // How many are chosen: the live length of `selectedIndices` and
        // `selectedValues`.
        numSelectedIndices: by_planner { rendered },
        // The places chosen as one number, the sum of `2^(k-1)` over each
        // place `k` (as shown) chosen: what an answer records of a
        // `selectMultiple` input.
        selectedPlaces: by_planner,
    }
    alternate_names {
        immediateValueChanged: valueChanged,
        numValues: numSelectedIndices,
        values: selectedValues,
    }
    // Whether a renderer shows it as a dropdown.
    presentation { inline }
    attributes {
        selectedIndex: Value,
        selectMultiple: On,
        matchPartial: On,
        shuffleOrder: On,
        preserveLastChoice: On,
    }
    actions { updateSelectedIndices: select }
    params { VALUE_CHANGED }
    // Its choices are built as components, and counted here.
    children: Rendered {
        choices: [Choice],
    },
    planner: Plan(plan),
}

/// The position of `selectedIndex`: the 1-based position of the chosen
/// `<choice>` as shown, missing for none.
pub const SELECTED_INDEX: usize = Props::AT.selectedIndex;
/// The position of `selectedPlaces`: the places chosen as one number,
/// what an answer reads of an input that selects several.
pub const SELECTED_PLACES: usize = Props::AT.selectedPlaces;

/// `updateSelectedIndices`: a student's choice of the places `args` (as
/// shown, from 1), which marks the input changed (ADR 0094). Of an input
/// that selects several, each `<choice>` child's flag is requested, set
/// when its place is among `args` (a place that names none is ignored);
/// else `selectedIndex` is requested the first place, 0 (none) for none.
fn select(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let changed = view.request(Props::AT.valueChanged, 1.0);
    if view.value(Props::AT.selectMultiple) != 1.0 {
        let first = args.first().copied().unwrap_or(0.0);
        return vec![view.request(SELECTED_INDEX, first), changed];
    }
    let choices: Vec<CompIdx> = view
        .children()
        .filter(|&k| view.type_of(k) == ComponentType::Choice)
        .collect();
    let order = view.sequence(0);
    let mut chosen = vec![false; choices.len()];
    for &place in args {
        if place.fract() != 0.0 || place < 1.0 || place > order.len() as f64 {
            continue;
        }
        let j = order[place as usize - 1];
        if j.fract() == 0.0 && j >= 1.0 && j <= choices.len() as f64 {
            chosen[j as usize - 1] = true;
        }
    }
    let mut out: Vec<Request> = choices
        .iter()
        .zip(chosen)
        .map(|(&k, on)| view.request_of(k, super::choice::SELECTED_FLAG, f64::from(u8::from(on))))
        .collect();
    out.push(changed);
    out
}

/// Whether a choice input of record `record` selects several: its own
/// `selectMultiple`, or, for the input an answer makes of its
/// `<choice>`s, the answer's, which its record reads (ADR 0088).
pub(crate) fn selects_multiple(record: &Record) -> bool {
    Attrs::of(record).selectMultiple
}

/// Whether a choice input of record `record` gives partial credit with
/// `selectMultiple`: its own `matchPartial` (an answer's is the answer's
/// to read).
pub(crate) fn matches_partial(record: &Record) -> bool {
    Attrs::of(record).matchPartial
}

/// Its choices must be `<choice>` elements. `choiceOrder` is the
/// positions in order, or a shuffle of them by a draw (of all but the
/// last, with `preserveLastChoice`). With `selectMultiple`, what is
/// chosen is its choices' flags.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let multiple = attrs.selectMultiple;
    if multiple && attrs.selectedIndex.is_some() {
        return Err(Error::Unsupported(
            "<choiceInput selectMultiple selectedIndex>: choose with each <choice>".into(),
        ));
    }
    let n = attrs.choices.len();
    let at = Props::PORTS;
    let mut wiring = ElemWiring::with_list(ComponentType::ChoiceInput, n);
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
        });
        let mut args = vec![draw];
        args.extend((1..=shuffled).map(|k| wiring.hidden(Source::constant(k as f64))));
        let ports = wiring.hidden_vector(VecOp::Shuffle { n: byte(shuffled) }, args);
        shuffled_ports.extend(ports.iter().copied());
        order.extend(ports.into_iter().map(Wire::own));
    }
    order.extend((order.len() + 1..=n).map(|k| Wire::constant(k as f64)));
    // The order as ports: what is shown at each place, among the choices.
    let mut order_ports: Vec<Port> = shuffled_ports.clone();
    for k in shuffled_ports.len() + 1..=n {
        order_ports.push(wiring.hidden(Source::constant(k as f64)));
    }
    // The choice at place `place` (as shown), by its place among the
    // choices: `choiceOrder` there; missing for no place.
    let choice_at = |wiring: &mut ElemWiring, place: Port| -> Port {
        if shuffled > 1 {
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
    // The places chosen, as shown, and how many: with `selectMultiple`
    // from the choices' flags, else the one `selectedIndex` names.
    let (first, indices, count, places): (Wire, Vec<Port>, Wire, Wire) = if multiple && own_choices
    {
        let flags: Vec<Port> = choices
            .iter()
            .map(|c| wiring.hidden(c.port(super::choice::Props::PORTS.selected)))
            .collect();
        // The flag of the choice shown at each place.
        let shown: Vec<Port> = (1..=n)
            .map(|j| {
                if shuffled > 1 {
                    let mut args = vec![order_ports[j - 1]];
                    args.extend(flags.iter().copied());
                    wiring.hidden(Source::computed(
                        OpSpec::Vec(VecOp::Choose { n: byte(n) }),
                        args,
                    ))
                } else {
                    flags[j - 1]
                }
            })
            .collect();
        // Each place where its choice is chosen, else past every place
        // (`j / 0`), sorted: the places chosen first, in order.
        let keys: Vec<Port> = shown
            .iter()
            .enumerate()
            .map(|(j, &f)| {
                wiring.hidden(Source::op(
                    OpSpec::Div,
                    vec![Arg::Const((j + 1) as f64), Arg::Own(f)],
                ))
            })
            .collect();
        let sorted = wiring.hidden_vector(
            VecOp::Sort {
                n: byte(n),
                decreasing: false,
            },
            keys,
        );
        let indices: Vec<Port> = sorted
            .iter()
            .map(|&k| wiring.hidden(Source::computed_k(OpSpec::ChoiceIndex, k, n as f64)))
            .collect();
        let count = Source::vector(
            VecOp::Reduce {
                op: crate::program::Reduction::Sum,
                n: byte(n),
            },
            shown.clone(),
        );
        let weighted: Vec<Port> = shown
            .iter()
            .enumerate()
            .map(|(j, &f)| wiring.hidden(Source::computed_k(OpSpec::Mul, f, 2f64.powi(j as i32))))
            .collect();
        let places = Source::vector(
            VecOp::Reduce {
                op: crate::program::Reduction::Sum,
                n: byte(n),
            },
            weighted,
        );
        (Wire::own(indices[0]), indices, count.into(), places.into())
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
        (Wire::absent(), none, Wire::absent(), Wire::absent())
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
        let power = wiring.hidden(Source::computed_k(OpSpec::Sub, at.selectedIndex, 1.0));
        let weight = wiring.hidden(Source::op(
            OpSpec::Pow,
            vec![Arg::Const(2.0), Arg::Own(power)],
        ));
        let places = Source::computed_k(OpSpec::NanTo, weight, 0.0);
        (one.into(), indices, Wire::own(chosen), places.into())
    };
    // The choice chosen first, by its place among the choices, 0 for
    // none (a missing index chooses none).
    let first_place = match indices.first() {
        Some(&k) if multiple => k,
        _ => at.selectedIndex,
    };
    let first_choice = choice_at(&mut wiring, first_place);
    let selected_choice = Source::computed_k(OpSpec::NanTo, first_choice, 0.0);
    // Its text, the empty text for none (the first branch).
    let selected_value = if texts.is_empty() {
        Source::absent()
    } else {
        let mut args = vec![wiring.hidden(Source::computed_k(OpSpec::Add, at.selectedChoice, 1.0))];
        args.push(wiring.hidden(Source::Leaf(Leaf::GivenText(Some(ctx.intern(""))))));
        args.extend(texts.iter().copied());
        Source::computed(OpSpec::Vec(VecOp::Choose { n: byte(n + 1) }), args)
    };
    // The first is the choice chosen first's.
    let values: Vec<Wire> = indices
        .iter()
        .enumerate()
        .map(|(i, &k)| {
            let choice = if i == 0 {
                first_choice
            } else {
                choice_at(&mut wiring, k)
            };
            text_of(choice)
        })
        .collect();
    wiring.set_sequence("choiceOrder", order);
    wiring.set_sequence(
        "selectedIndices",
        indices.into_iter().map(Wire::own).collect(),
    );
    wiring.set_sequence("selectedValues", values);
    wiring.set_planned(Planned {
        valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
        preliminaryIndex: if multiple {
            Wire::constant(0.0)
        } else {
            attrs.selectedIndex.unwrap_or(Source::given(0.0)).into()
        },
        selectedIndex: first,
        selectedChoice: selected_choice.into(),
        selectedValue: selected_value.into(),
        selectMultiple: Wire::constant(if multiple { 1.0 } else { 0.0 }),
        numSelectedIndices: count,
        selectedPlaces: places,
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "choice_input.spec.rs"]
mod spec;
