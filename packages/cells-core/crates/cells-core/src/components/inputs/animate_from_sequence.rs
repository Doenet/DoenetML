//! `<animateFromSequence>`: a value stepped through a sequence, one step
//! an action, which the host's clock calls: `animateTo` from the one core
//! API's `setTime` (ADR 0120, Decision 1), or `advanceAnimation` from the
//! cells worker's renderer (ADR 0116).

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::components::values::typed_sequence::{SeqKind, TypedParams, letter_run};
use crate::document::ActionView;
use crate::error::{Error, Result};
use crate::program::{OpSpec, SymKind, VecOp, sequence_values};
use crate::tick::Request;

/// The most values it excludes: more than a `<sequence>` whose count
/// follows a value (CORE-REQUESTS row 87), each a slot of its own.
const MAX_EXCLUDE: usize = 30;

/// Its `animationMode`s, the default first.
const MODES: &[&str] = &[
    "increase",
    "decrease",
    "increase once",
    "decrease once",
    "oscillate",
];

component! {
    /// `<animateFromSequence target="$n" from="1" to="10">`: `value` is
    /// the `selectedIndex`-th value of its sequence (a `<sequence>`'s:
    /// numbers, or letters from literal parameters), and each step of the
    /// animation sets it and its `target`. The core keeps no clock: the
    /// host tells it the time with `animateTo`, which steps it once each
    /// `animationInterval` milliseconds have passed since `lastStepAt`
    /// (ADR 0120, Decision 1: the time is saved, so a reload keeps it).
    /// The cells worker's renderer still calls `advanceAnimation` every
    /// `animationInterval` milliseconds while `animationOn` holds (ADR
    /// 0116), one step each call.
    /// `startAnimation`, `stopAnimation` and `toggleAnimation` turn it on
    /// and off; starting begins at the value of the sequence nearest the
    /// target's, as the current core's `changedAnimationOn` does.
    /// `selectedIndex` wraps a request into `1..numValues`, as the current
    /// core's inverse does (`tests/inverse_context.rs`); `direction` is 1
    /// while it increases, 0 while it decreases (the current core's
    /// `currentAnimationDirection`).
    ///
    /// It is rendered, though it draws nothing: the renderer is the host
    /// that keeps its clock, reading `animationOn` and `animationInterval`,
    /// which leave the core only from a rendered component (ADR 0019). The
    /// current core's has no renderer, since that core keeps the clock.
    tags: ["animateFromSequence"],
    flags: [worked],
    // `animationOn` turning on, by an input bound to it too, starts it
    // (animateFromSequence.start): its rise runs `trigger` (ADR 0042).
    triggers { when: animationOn }
    props {
        from: by_planner { read_by_action },
        step: by_planner { read_by_action },
        length: by_planner { read_by_action },
        exclude1: by_planner { read_by_action },
        exclude2: by_planner { read_by_action },
        exclude3: by_planner { read_by_action },
        exclude4: by_planner { read_by_action },
        exclude5: by_planner { read_by_action },
        exclude6: by_planner { read_by_action },
        exclude7: by_planner { read_by_action },
        exclude8: by_planner { read_by_action },
        exclude9: by_planner { read_by_action },
        exclude10: by_planner { read_by_action },
        exclude11: by_planner { read_by_action },
        exclude12: by_planner { read_by_action },
        exclude13: by_planner { read_by_action },
        exclude14: by_planner { read_by_action },
        exclude15: by_planner { read_by_action },
        exclude16: by_planner { read_by_action },
        exclude17: by_planner { read_by_action },
        exclude18: by_planner { read_by_action },
        exclude19: by_planner { read_by_action },
        exclude20: by_planner { read_by_action },
        exclude21: by_planner { read_by_action },
        exclude22: by_planner { read_by_action },
        exclude23: by_planner { read_by_action },
        exclude24: by_planner { read_by_action },
        exclude25: by_planner { read_by_action },
        exclude26: by_planner { read_by_action },
        exclude27: by_planner { read_by_action },
        exclude28: by_planner { read_by_action },
        exclude29: by_planner { read_by_action },
        exclude30: by_planner { read_by_action },
        numValues: by_planner { read_by_action },
        indexStored: by_planner,
        zeroBased: computed(OpSpec::Sub, [indexStored, (1.0)]),
        quotient: computed(OpSpec::Div, [zeroBased, numValues]),
        laps: computed(OpSpec::Floor, [quotient]),
        multiple: computed(OpSpec::Mul, [laps, numValues]),
        selectedIndex: computed(OpSpec::Sub, [indexStored, multiple]) { written_by_action, read_by_action },
        entry: by_planner,
        value: by_planner,
        // 1 when it shows letters, and whether in lower case.
        letters: by_planner { read_by_action },
        lowercase: by_planner { read_by_action },
        animationOn: by_planner { written_by_action, read_by_action, rendered, boolean },
        animationInterval: by_planner { rendered, read_by_action },
        // When it last stepped, or was first seen on, by the host's clock
        // (`setTime`, ADR 0120 Decision 1), in ms; missing while it waits
        // for the next `setTime` to say when it started. Each step is due
        // `animationInterval` after it.
        lastStepAt: by_planner { written_by_action, read_by_action },
        // Its mode, one of `MODES`: written, or a reference to a text
        // read in the tick (ADR 0089).
        animationMode: choice(MODES) { read_by_action },
        // 1 while it increases, 0 while it decreases; missing until a run
        // turns it, while it follows its mode (`currentAnimationDirection`).
        direction: by_planner { written_by_action, read_by_action },
        // The text the current core shows: `increase` or `decrease`.
        currentAnimationDirection: by_planner { text },
        allowAdjustmentsWhileRunning: by_planner { read_by_action, boolean },
        // An alias of what it animates, which each step requests, and 1
        // when it has one.
        target: by_planner { written_by_action, read_by_action },
        hasTarget: by_planner { read_by_action },
        // 1 when the author hides it. It draws nothing, so hiding it
        // changes nothing shown, and it keeps animating: the host's clock
        // steps it whatever `hide` says, as the current core's runs.
        hide: by_planner { rendered },
    }
    attributes {
        target: Value,
        from: Scalar,
        to: Scalar,
        step: Scalar,
        length: Scalar,
        exclude: Entries,
        r#type: Text,
        animationOn: Flag(false),
        animationInterval: Scalar,
        allowAdjustmentsWhileRunning: Flag(false),
        hide: Flag(false),
    }
    actions {
        startAnimation: start,
        stopAnimation: stop,
        toggleAnimation: toggle,
        advanceAnimation: advance,
        animateTo: animate_to,
        // What waits on it acts on `startAnimation`, not again on the
        // start its rise runs.
        trigger: turned_on [Edit],
    }
    clock: next_step_of,
    children: None,
    planner: Plan(plan),
}

/// Its exclude slots, in order.
fn exclude_ports() -> [Port; MAX_EXCLUDE] {
    let at = Props::PORTS;
    [
        at.exclude1,
        at.exclude2,
        at.exclude3,
        at.exclude4,
        at.exclude5,
        at.exclude6,
        at.exclude7,
        at.exclude8,
        at.exclude9,
        at.exclude10,
        at.exclude11,
        at.exclude12,
        at.exclude13,
        at.exclude14,
        at.exclude15,
        at.exclude16,
        at.exclude17,
        at.exclude18,
        at.exclude19,
        at.exclude20,
        at.exclude21,
        at.exclude22,
        at.exclude23,
        at.exclude24,
        at.exclude25,
        at.exclude26,
        at.exclude27,
        at.exclude28,
        at.exclude29,
        at.exclude30,
    ]
}

/// Its exclude slots' positions, in order.
const EXCLUDES: [usize; MAX_EXCLUDE] = {
    let at = Props::AT;
    [
        at.exclude1,
        at.exclude2,
        at.exclude3,
        at.exclude4,
        at.exclude5,
        at.exclude6,
        at.exclude7,
        at.exclude8,
        at.exclude9,
        at.exclude10,
        at.exclude11,
        at.exclude12,
        at.exclude13,
        at.exclude14,
        at.exclude15,
        at.exclude16,
        at.exclude17,
        at.exclude18,
        at.exclude19,
        at.exclude20,
        at.exclude21,
        at.exclude22,
        at.exclude23,
        at.exclude24,
        at.exclude25,
        at.exclude26,
        at.exclude27,
        at.exclude28,
        at.exclude29,
        at.exclude30,
    ]
};

/// Its sequence's parameters (`VecOp::SequenceParams`) from those given,
/// its excludes padded with the missing value, its count
/// (`VecOp::SequenceCount`) and its value, the `selectedIndex`-th left
/// (`VecOp::SequenceEntry`), as a `<sequence>` whose count follows a value
/// plans them; of letters, from literal parameters, their numbers, the
/// value their letters (`SymKind::Letters`).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut attrs = Attrs::of(ctx.record());
    let kind = SeqKind::of(attrs.r#type.as_deref());
    if kind == SeqKind::Math {
        return Err(Error::Unsupported(
            "<animateFromSequence type=\"math\">: only numbers and letters".into(),
        ));
    }
    let letters = kind == SeqKind::Letters;
    let mut wiring = ElemWiring::of(ComponentType::AnimateFromSequence);
    // An interval of 0 or less is an error as written, and wherever it
    // comes from it is read as not written (#4173).
    let interval = match attrs.animationInterval.take() {
        Some(Source::Leaf(Leaf::Given(v, _))) if v <= 0.0 => {
            ctx.error_not_boxing(&Error::BadParameter {
                attr: "animationInterval".into(),
                text: ctx
                    .written_attr_text("animationInterval")
                    .unwrap_or_default(),
                wanted: crate::error::Wanted::Positive,
            });
            Wire::attr(attr::animationInterval, Some(Source::given(1000.0)))
        }
        Some(given @ Source::Leaf(_)) => Wire::attr(attr::animationInterval, Some(given)),
        Some(read) => {
            let v = wiring.hidden(read);
            let above = wiring.hidden(Source::op(OpSpec::Lt, vec![Arg::Const(0.0), Arg::Own(v)]));
            let pick = wiring.hidden(Source::computed_k(OpSpec::Add, above, 1.0));
            let default = wiring.hidden(Source::constant(1000.0));
            Some(Wire::computed(
                OpSpec::Vec(VecOp::Choose { n: 2 }),
                vec![pick, default, v],
            ))
        }
        None => None,
    }
    .unwrap_or(Wire::constant(1000.0));
    let mut lowercase = 1.0;
    let exclude: Vec<Source> = if letters {
        let text = |ctx: &PlanCtx<'_, '_>, name: &str, s: &Option<Source>| match s {
            None => Ok(None),
            Some(s) => ctx.source_text(s).map(Some).ok_or_else(|| {
                Error::Unsupported(format!(
                    "<animateFromSequence type=\"letters\"> whose `{name}` is no literal"
                ))
            }),
        };
        let length = match &attrs.length {
            None => None,
            Some(Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v))) => Some(*v),
            Some(_) => {
                return Err(Error::Unsupported(
                    "<animateFromSequence type=\"letters\"> whose `length` is no number".into(),
                ));
            }
        };
        let exclude = ctx
            .list_entries(std::mem::take(&mut attrs.exclude), f64::INFINITY)?
            .into_iter()
            .map(|entry| match entry {
                ListEntry::Text(_, text) => Ok(text),
                _ => Err(Error::Unsupported(
                    "<animateFromSequence type=\"letters\"> excluding a value that is no literal"
                        .into(),
                )),
            })
            .collect::<Result<Vec<_>>>()?;
        let run = letter_run(&TypedParams {
            from: text(ctx, "from", &attrs.from)?,
            to: text(ctx, "to", &attrs.to)?,
            step: text(ctx, "step", &attrs.step)?,
            length,
            exclude,
        })?;
        // Every letter it may show interned, so a step finds its string.
        run.interned(ctx)?;
        lowercase = run.case();
        attrs.from = Some(Source::constant(run.from));
        attrs.to = None;
        attrs.step = Some(Source::constant(run.step));
        attrs.length = Some(Source::constant(run.length as f64));
        run.exclude.iter().map(|&v| Source::constant(v)).collect()
    } else {
        ctx.list_entries(std::mem::take(&mut attrs.exclude), f64::INFINITY)?
            .into_iter()
            .map(|entry| match entry {
                ListEntry::Text(_, text) => text
                    .trim()
                    .parse::<f64>()
                    .map(Source::constant)
                    .map_err(|_| Error::BadValue {
                        attr: "exclude".into(),
                        text,
                    }),
                ListEntry::Ref(p) => Ok(Source::reference(p)),
                _ => Err(Error::Unsupported(
                    "<animateFromSequence> excluding math".into(),
                )),
            })
            .collect::<Result<Vec<_>>>()?
    };
    if exclude.len() > MAX_EXCLUDE {
        return Err(Error::Unsupported(format!(
            "<animateFromSequence> excluding more than {MAX_EXCLUDE} values"
        )));
    }
    let given = [
        attrs.from.take(),
        attrs.to.take(),
        attrs.step.take(),
        attrs.length.take(),
    ];
    if given.iter().all(Option::is_some) {
        return Err(Error::UnsupportedFor {
            reason: "allFour",
            message: "<animateFromSequence> with from, to, step and length all given".into(),
        });
    }
    let mut mask = 0u8;
    let mut inputs = Vec::new();
    for (bit, source) in given.into_iter().enumerate() {
        if let Some(source) = source {
            mask |= 1 << bit;
            inputs.push(wiring.hidden(source));
        }
    }
    let at = Props::PORTS;
    let [from, step, length] = ElemWiring::vector(
        [at.from, at.step, at.length],
        VecOp::SequenceParams { given: mask },
        inputs,
    );
    let mut exclude = exclude.into_iter().map(|source| {
        let held = wiring.hidden(source);
        Wire::from(Source::value_of(held, held))
    });
    let [
        exclude1,
        exclude2,
        exclude3,
        exclude4,
        exclude5,
        exclude6,
        exclude7,
        exclude8,
        exclude9,
        exclude10,
        exclude11,
        exclude12,
        exclude13,
        exclude14,
        exclude15,
        exclude16,
        exclude17,
        exclude18,
        exclude19,
        exclude20,
        exclude21,
        exclude22,
        exclude23,
        exclude24,
        exclude25,
        exclude26,
        exclude27,
        exclude28,
        exclude29,
        exclude30,
    ] = std::array::from_fn(|_| exclude.next().unwrap_or_else(Wire::absent));
    let mut counted = vec![at.from, at.step, at.length];
    counted.extend(exclude_ports());
    let mut entry_args = vec![at.selectedIndex, at.from, at.step, at.length];
    entry_args.extend(exclude_ports());
    let entry_op = OpSpec::Vec(VecOp::SequenceEntry {
        n_exclude: MAX_EXCLUDE as u8,
    });
    let value = if letters {
        Wire::computed(OpSpec::Sym(SymKind::Letters), vec![at.entry, at.lowercase])
    } else {
        Wire::own(at.entry)
    };
    let current_direction = current_direction(ctx, &mut wiring);
    // A target a value may make show nothing (a `<conditionalContent>`
    // whose case an input decides): an info at load, there for good, since
    // the animation changes nothing while it shows none (#5179,
    // ACTIONS-1.5).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && ctx.ref_may_show_no_case(*p)
    {
        let reference = ctx
            .attr_ref_written("target")
            .unwrap_or_else(|| ctx.ref_shown(*p));
        ctx.info_at_attribute(
            None,
            "doenet-i0060",
            &format!(
                "this <animateFromSequence> does nothing while its target, `{reference}`, is not shown, which a value that can change decides"
            ),
            &[
                ("componentType", "animateFromSequence".to_string()),
                ("reference", reference.clone()),
            ],
        );
    }
    let has_target = attrs.target.is_some();
    let target = Wire::attr(attr::target, attrs.target).unwrap_or(Wire::absent());
    wiring.set_planned(Planned {
        from,
        step,
        length,
        exclude1,
        exclude2,
        exclude3,
        exclude4,
        exclude5,
        exclude6,
        exclude7,
        exclude8,
        exclude9,
        exclude10,
        exclude11,
        exclude12,
        exclude13,
        exclude14,
        exclude15,
        exclude16,
        exclude17,
        exclude18,
        exclude19,
        exclude20,
        exclude21,
        exclude22,
        exclude23,
        exclude24,
        exclude25,
        exclude26,
        exclude27,
        exclude28,
        exclude29,
        exclude30,
        numValues: Wire::computed(
            OpSpec::Vec(VecOp::SequenceCount {
                n_exclude: MAX_EXCLUDE as u8,
            }),
            counted,
        ),
        indexStored: Wire::from(Source::given(1.0)),
        entry: Wire::computed(entry_op, entry_args),
        value,
        letters: Wire::constant(f64::from(u8::from(letters))),
        lowercase: Wire::constant(lowercase),
        animationOn: Wire::scalar(attrs.animationOn, GivenId::Attr(attr::animationOn, 0)),
        hide: Wire::scalar(attrs.hide, GivenId::Attr(attr::hide, 0)),
        animationInterval: interval,
        lastStepAt: Wire::from(Source::given(NO_VALUE)),
        direction: Wire::from(Source::given(NO_VALUE)),
        currentAnimationDirection: current_direction,
        allowAdjustmentsWhileRunning: Wire::scalar(
            attrs.allowAdjustmentsWhileRunning,
            GivenId::Attr(attr::allowAdjustmentsWhileRunning, 0),
        ),
        target,
        hasTarget: Wire::constant(f64::from(u8::from(has_target))),
    });
    Ok(wiring)
}

/// `currentAnimationDirection`: `decrease` or `increase` as `direction`
/// is 0 or 1, and while it is missing the direction its mode starts in,
/// `decrease` for a decreasing mode (the current core's default).
fn current_direction(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring) -> Wire {
    let at = Props::PORTS;
    let mut text = |s: &str| wiring.hidden(Source::Leaf(Leaf::GivenText(Some(ctx.intern(s)))));
    let increase = text("increase");
    let decrease = text("decrease");
    let mut args = vec![at.animationMode, increase];
    for (i, &m) in MODES.iter().enumerate() {
        args.push(text(m));
        args.push(if decreasing(i as f64) {
            decrease
        } else {
            increase
        });
    }
    let follows = wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::TextChoice {
            n: MODES.len() as u8,
        }),
        args,
    ));
    // 1 while it follows its mode, then 2 or 3 for 0 or 1.
    let unset = wiring.hidden(Source::computed_k(OpSpec::NanTo, at.direction, -1.0));
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, unset, 2.0));
    Wire::from(Source::vector(
        VecOp::Choose { n: 3 },
        vec![pick, follows, decrease, increase],
    ))
}

/// The modes, by place in `MODES`.
const DECREASE: f64 = 1.0;
const INCREASE_ONCE: f64 = 2.0;
const DECREASE_ONCE: f64 = 3.0;
const OSCILLATE: f64 = 4.0;

/// Whether mode `mode` starts decreasing.
fn decreasing(mode: f64) -> bool {
    mode == DECREASE || mode == DECREASE_ONCE
}

/// Its mode, by place in `MODES` (`increase` for a text that is none).
fn mode(view: &ActionView<'_>) -> f64 {
    let text = view.text(Props::AT.animationMode);
    MODES.iter().position(|&m| m == text).unwrap_or(0) as f64
}

/// 1 while it increases, 0 while it decreases: as a run turned it, else as
/// its mode starts.
fn direction(view: &ActionView<'_>) -> f64 {
    let stored = view.value(Props::AT.direction);
    if stored.is_nan() {
        if decreasing(mode(view)) { 0.0 } else { 1.0 }
    } else {
        stored
    }
}

/// The most values it goes through, which each step lists: as many as a
/// document has components.
const MAX_VALUES: usize = crate::limits::MAX_COMPONENTS;

/// Its sequence's values, as numbers (a letter's number for letters).
fn values(view: &ActionView<'_>) -> Vec<f64> {
    let at = Props::AT;
    let ex: Vec<f64> = EXCLUDES.iter().map(|&k| view.value(k)).collect();
    sequence_values(
        view.value(at.from),
        view.value(at.step),
        view.value(at.length),
        &ex,
    )
    .take(MAX_VALUES)
    .collect()
}

/// The request setting its target to value `k` (from 1, wrapped into its
/// values) of `values`: the number, or for letters the string of its
/// letters. None without a target, or a value it cannot spell.
fn set_target(view: &ActionView<'_>, values: &[f64], k: f64) -> Option<Request> {
    let at = Props::AT;
    if values.is_empty() || view.value(at.hasTarget) != 1.0 {
        return None;
    }
    let n = values.len() as f64;
    let i = (k - 1.0).rem_euclid(n) as usize;
    let v = *values.get(i)?;
    let value = if view.value(at.letters) == 1.0 {
        let lower = view.value(at.lowercase) == 1.0;
        view.text_id(&crate::program::texts::letters(v as u64, lower))?
    } else {
        v
    };
    Some(view.request(at.target, value))
}

/// The place (from 1) of the value of its sequence its target holds, else
/// the nearest number; its `selectedIndex` when it has no target or
/// holds no value of it (the current core's `findIndexFromTarget`).
fn index_from_target(view: &ActionView<'_>, values: &[f64]) -> f64 {
    let at = Props::AT;
    let selected = view.value(at.selectedIndex);
    if view.value(at.hasTarget) != 1.0 {
        return selected;
    }
    let held = if view.value(at.letters) == 1.0 {
        match crate::program::texts::letters_number(&view.text(at.target)) {
            Some(v) => v,
            None => return selected,
        }
    } else {
        view.value(at.target)
    };
    if !held.is_finite() || values.is_empty() {
        return selected;
    }
    if let Some(i) = values.iter().position(|&v| v == held) {
        return i as f64 + 1.0;
    }
    if view.value(at.letters) == 1.0 {
        return selected;
    }
    // The first value at least the target's, else the last; the one before
    // it when that is strictly nearer.
    let mut i = values
        .iter()
        .position(|&v| v >= held)
        .unwrap_or(values.len() - 1);
    if i > 0 && (held - values[i - 1]).abs() < (held - values[i]).abs() {
        i -= 1;
    }
    i as f64 + 1.0
}

/// `startAnimation`: turns it on from the value nearest its target's,
/// turning at an end it would leave in an oscillation, and from the
/// start in a mode that runs once (the current core's
/// `changedAnimationOn`); nothing more when it is on.
fn start(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    if view.value(at.animationOn) == 1.0 {
        return Vec::new();
    }
    let mut out = begin(view);
    out.push(view.request(at.animationOn, 1.0));
    out.push(forget_last_step(view));
    out
}

/// Its steps count from the next `setTime`, not from when it last ran.
fn forget_last_step(view: &ActionView<'_>) -> Request {
    view.request(Props::AT.lastStepAt, NO_VALUE)
}

/// What starting it does besides turning it on and forgetting when it
/// last stepped: the move to the value nearest its target's and the turn
/// at an end. Done again it changes
/// nothing more: its target then holds the value it moved to.
fn begin(view: &ActionView<'_>) -> Vec<Request> {
    let at = Props::AT;
    let values = values(view);
    let n = values.len() as f64;
    let mode = mode(view);
    let mut out = Vec::new();
    let mut index = index_from_target(view, &values);
    // With one value, an oscillation has no end to turn at.
    let turns = mode == OSCILLATE && n > 1.0;
    if direction(view) == 1.0 {
        if index == n {
            if mode == INCREASE_ONCE {
                index = 1.0;
            } else if turns {
                out.push(view.request(at.direction, 0.0));
            }
        }
    } else if index == 1.0 {
        if mode == DECREASE_ONCE {
            index = n;
        } else if turns {
            out.push(view.request(at.direction, 1.0));
        }
    }
    if index != view.value(at.selectedIndex) {
        out.push(view.request(at.selectedIndex, index));
    }
    out.extend(set_target(view, &values, index));
    out
}

/// `trigger`: `animationOn` turned on, by `startAnimation` or by what it
/// is bound to (an input), so it starts (the current core's
/// `changedAnimationOn`); nothing when it is off again.
fn turned_on(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    if view.value(Props::AT.animationOn) != 1.0 {
        return Vec::new();
    }
    let mut out = begin(view);
    out.push(forget_last_step(view));
    out
}

/// `stopAnimation`: turns it off.
fn stop(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    vec![view.request(Props::AT.animationOn, 0.0)]
}

/// `toggleAnimation`: turns it off when on, else starts it.
fn toggle(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    if view.value(Props::AT.animationOn) == 1.0 {
        stop(view, args)
    } else {
        start(view, args)
    }
}

/// `advanceAnimation`: one step, while it is on: the next value in its
/// direction (from its target's, with `allowAdjustmentsWhileRunning`),
/// turning at an end in an oscillation and stopping there in a mode that
/// runs once, as the current core's `advanceAnimation` does.
fn advance(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    if view.value(at.animationOn) != 1.0 {
        return Vec::new();
    }
    let values = values(view);
    let n = values.len() as f64;
    let mode = mode(view);
    let previous = if view.value(at.allowAdjustmentsWhileRunning) == 1.0 {
        index_from_target(view, &values)
    } else {
        view.value(at.selectedIndex)
    };
    let mut out = Vec::new();
    let mut go_on = true;
    let index = if direction(view) == 0.0 {
        let index = previous - 1.0;
        if index <= 1.0 {
            if mode == DECREASE_ONCE {
                go_on = false;
            } else if mode == OSCILLATE {
                out.push(view.request(at.direction, 1.0));
            }
        }
        index
    } else {
        let index = previous + 1.0;
        if index >= n {
            if mode == INCREASE_ONCE {
                go_on = false;
            } else if mode == OSCILLATE {
                out.push(view.request(at.direction, 0.0));
            }
        }
        index
    };
    out.push(view.request(at.selectedIndex, index));
    out.extend(set_target(view, &values, index));
    if !go_on {
        out.push(view.request(at.animationOn, 0.0));
    }
    out
}

/// The most steps behind the clock it catches up, after a sleeping
/// laptop, say; further behind, it takes one step and goes on from `now`.
const MAX_CATCH_UP: f64 = 1000.0;

/// When its next step is due, by the host's clock, in ms: missing when it is
/// off or its interval is not a positive number, and `-inf` while it waits
/// to learn the time (it is on and `lastStepAt` is missing), so the host
/// says it at once.
pub(crate) fn next_step_at(on: f64, interval: f64, last_step_at: f64) -> f64 {
    if on != 1.0 || interval.is_nan() || interval <= 0.0 {
        NO_VALUE
    } else if last_step_at.is_nan() {
        f64::NEG_INFINITY
    } else {
        last_step_at + interval
    }
}

/// When component `comp`, an `<animateFromSequence>`, next wants to hear
/// the time, as [`next_step_at`] (its type's `clock`).
fn next_step_of(doc: &crate::document::Document, comp: crate::index::CompIdx) -> f64 {
    let at = Props::AT;
    let cells = doc.comp_cells(comp);
    let value = |prop: usize| cells.get(prop).map_or(NO_VALUE, |&c| doc.cells[c.index()]);
    next_step_at(
        value(at.animationOn),
        value(at.animationInterval),
        value(at.lastStepAt),
    )
}

/// `animateTo` (`now`, in ms): the host's clock says the time (ADR 0120,
/// Decision 1). While on, it learns when it started from the first, and
/// takes a step when one is due, its last step then the time that step was
/// due; the host repeats it until no step is due. Nothing when off.
fn animate_to(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    let Some(&now) = args.first() else {
        return Vec::new();
    };
    let interval = view.value(at.animationInterval);
    let due = next_step_at(
        view.value(at.animationOn),
        interval,
        view.value(at.lastStepAt),
    );
    if due.is_nan() || !now.is_finite() {
        return Vec::new();
    }
    // On at load (a written `animationOn`), it starts with the first time
    // it hears, as `startAnimation` would have (animateFromSequence.start).
    if due == f64::NEG_INFINITY {
        let mut out = begin(view);
        out.push(view.request(at.lastStepAt, now));
        return out;
    }
    if now < due {
        return Vec::new();
    }
    let stepped = if now - due >= MAX_CATCH_UP * interval {
        now
    } else {
        due
    };
    let mut out = advance(view, &[]);
    out.push(view.request(at.lastStepAt, stepped));
    out
}

#[cfg(all(test, feature = "testing"))]
#[path = "animate_from_sequence.spec.rs"]
mod spec;
