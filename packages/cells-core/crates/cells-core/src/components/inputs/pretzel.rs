//! `<pretzel>`: problems whose statements and answers are shuffled apart,
//! each statement shown beside the answer of another problem, which a
//! student puts back in order by numbering them.
//!
//! The parser writes a pretzel's children into one `<_pretzelArranger>`
//! and each problem's `<answer>` as a `<givenAnswer>` (its content shown,
//! never graded). Here the arranger is looked through and each
//! `<problem>` under it is a [`pretzel problem`](problem), which owns the
//! box a student types its number (or `x`, for a distractor) into: the
//! response is the problem's own state, as a block's row is a
//! `<parsons>`'s. The pretzel reads its problems' responses and grades
//! them with [`Reduction::PretzelCredit`]; where each problem is shown
//! (`problemOrder`, drawn at load from the seed) and whose answer sits
//! beside it (`answerProblems`) are numbers a renderer lays out, so no
//! component moves. Like an `<answer>`, a pretzel is a scored item: its
//! `submitAnswer` takes the credit the responses earn, and counts the
//! submission.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::document::ActionView;
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::{Reduction, SymKind, VecOp};
use crate::tick::Request;

/// The most problems of a `<pretzel>`: its credit reads three cells a
/// problem, of at most [`crate::limits::MAX_VEC_IN`]; and an element has
/// fewer than 256 ports (`Port`), of which each problem takes about a
/// dozen (its four lists' entries, its place drawn, its pair, its
/// response and the three its credit reads), so 21 shuffled problems
/// overflow them.
pub(crate) const MAX_PROBLEMS: usize = 20;

/// The modes of a `<pretzel>`, the first its default.
const MODES: &[&str] = &["pretzel", "circuit"];

component! {
    /// `<pretzel>`: problems a student numbers (see the module).
    /// `problemOrder` is, for each place shown, the problem shown there
    /// (from 1, in the order written), drawn at load from the seed; in
    /// `mode="circuit"` the first problem stays first. `answerProblems` is,
    /// for each place, the problem whose answer is shown there: a
    /// distractor's own, else the problem's before it that is no
    /// distractor, wrapping around. `currentResponses` are the responses
    /// typed, by place shown, and `submittedResponses` those last
    /// submitted. `creditAchievedIfSubmit` is 1 when the responses number
    /// the problems that are no distractor in a consistent order (each
    /// one after the one whose answer it shows; in a circuit, one more
    /// than the number its answer's problem was given, wrapping) and
    /// mark each distractor `x`, else 0; `credit` is what the last submit
    /// took of it (0 when hand graded).
    tags: ["pretzel"],
    flags: [container, worked],
    scored: Item(credit, weight, justSubmitted, handGraded, responded),
    submit: Copies(creditAchievedIfSubmit, credit),
    sequence: [problemOrder, answerProblems, currentResponses, submittedResponses]
        written [submittedResponses]
        // One entry per problem (#4908).
        // Those submitted, none before the first submission (#5561, #5502).
        live [problemOrder: numProblems, answerProblems: numProblems, currentResponses: numProblems, submittedResponses: numSubmittedResponses],
    props {
        numProblems: by_planner,
        // How many responses the last submission recorded: none before
        // the first, then one per problem, as a matching's.
        numSubmittedResponses: by_planner,
        mode: by_planner { text, rendered },
        maxNumColumns: by_planner { rendered },
        creditAchievedIfSubmit: by_planner { read_by_action },
        credit: by_planner { written_by_action, rendered, score },
        weight: by_planner,
        numSubmissions: by_planner { written_by_action, rendered, read_by_action },
        numIncorrectSubmissions: by_planner { written_by_action, read_by_action },
        justSubmitted: by_planner { written_by_action, rendered, read_by_action, boolean },
        responseHasBeenSubmitted: by_planner { written_by_action, boolean },
        maxNumAttempts: by_planner { infinite },
        numAttemptsLeft: by_planner { rendered, infinite },
        // Whether it takes no more submissions: none left, or, with
        // `disableAfterCorrect`, a submission earned full credit. Its
        // `disabled` holds this too (ADR 0122).
        closed: by_planner { boolean },
        handGraded: by_planner { boolean, read_by_action },
        responded: by_planner { boolean },
        // Whether it shows its correctness and colors it
        // (answer.show-correctness, answer.color-correctness): its own,
        // else its container's (INHERITANCE-1.5), as a matching's.
        showCorrectness: by_planner { boolean, rendered },
        colorCorrectness: by_planner { boolean, rendered },
        colorCorrectnessWritten: by_planner { private, boolean },
        // Attributes read back as the current core shows them (ADR 0124).
        matchPartial: echo("false"),
        disableAfterCorrect: echo("false"),
        displayDigitsForResponses: echo("10"),
        displayDigitsForCreditAchieved: echo("3"),
        // What its check-work button says (answer.submit-label).
        submitLabel: by_planner { text, derived },
    }
    alternate_names {
        // The current core's name for `credit`.
        creditAchieved: credit,
    }
    // What its submit button says: the renderer reads it as written.
    presentation { submitLabel }
    attributes {
        mode: Choice(MODES),
        weight: Value,
        // The digits its credit shows where a reference reads it.
        displayDigitsForCreditAchieved: Written,
        maxNumAttempts: Value,
        maxNumColumns: Value,
        handGraded: Flag(false),
        showCorrectness: OptFlag,
        colorCorrectness: OptFlag,
        // Whether a fully correct submission closes it
        // (`matching::closed_after`).
        disableAfterCorrect: LiteralFlag,
        // Read back as written, and scoring nothing, as the current
        // core's (its credit is each problem's).
        matchPartial: Text,
        displayDigitsForResponses: Text,
    }
    actions { submitAnswer: submit }
    params {
        CREDIT,
        NUM_SUBMISSIONS,
        NUM_INCORRECT_SUBMISSIONS,
        JUST_SUBMITTED,
        RESPONSE_HAS_BEEN_SUBMITTED,
    }
    planner: Plan(plan),
}

/// `_pretzelArranger`: what the parser wraps a pretzel's children in,
/// given its `mode`. Looked through; a `<problem>` in it is a pretzel
/// problem.
pub(crate) mod arranger {
    use super::MODES;
    use crate::compile::api::*;
    use crate::components::ComponentType;
    use crate::components::define::*;
    use crate::error::Result;

    component! {
        /// A container looked through, whose `<problem>`s are a pretzel's.
        tags: ["_pretzelArranger"],
        flags: [container],
        structure: Transparent,
        child_types { problem: PretzelProblem }
        props {
            mode: by_planner { text },
        }
        attributes {
            mode: Choice(MODES),
        }
        planner: Plan(plan),
    }

    /// Its mode, `pretzel` unless `circuit`.
    pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let attrs = Attrs::of(ctx.record());
        let mode = ctx.intern(attrs.mode.unwrap_or(MODES[0]));
        let mut wiring = ElemWiring::of(ComponentType::PretzelArranger);
        wiring.set_planned(Planned {
            mode: Source::Leaf(Leaf::GivenText(Some(mode))).into(),
        });
        Ok(wiring)
    }
}

/// `<problem>` in a pretzel: its statement and given answer, and the box
/// a student types its number into.
pub(crate) mod problem {
    use super::response::Props as BoxProps;
    use crate::compile::api::*;
    use crate::components::define::*;
    use crate::components::{ComponentType, Role};
    use crate::error::Result;

    component! {
        /// One problem of a `<pretzel>`, a container of its `<statement>`
        /// and its given answer. `isDistractor` says it belongs in no
        /// order; `response` is what a student typed in its box.
        tags: ["pretzelProblem"],
        flags: [container, internal],
        roles: [PretzelProblem],
        props {
            isDistractor: by_planner { boolean },
            response: by_planner { text },
        }
        attributes {
            isDistractor: Bool(false),
        }
        inner { box: PretzelResponse }
        planner: Plan(plan),
    }

    /// Its box: an essential text a student types into, blank at first;
    /// in a circuit, the first problem's holds 1, and is disabled, and its
    /// response is 1.
    pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let attrs = Attrs::of(ctx.record());
        // The mode written on its pretzel, or on the one it is a copy of,
        // or else the one its arranger has (#5501).
        let circuit = match ctx.enclosing_copied_attr("mode") {
            Some(mode) => mode.as_deref() == Some("circuit"),
            None => ctx
                .parent_record()
                .is_some_and(|r| super::arranger::Attrs::of(r).mode == Some("circuit")),
        };
        let first = ctx.place_among(Role::PretzelProblem) == Some(1);
        let fixed = circuit && first;
        let id = ctx.intern(if fixed { "1" } else { "" });
        let at = BoxProps::PORTS;
        let mut boxed = ElemWiring::of(ComponentType::PretzelResponse);
        boxed.set_public(BoxProps {
            value: Wire::given_text(GivenId::Children(0), id),
            closed: Wire::constant(if fixed { 1.0 } else { 0.0 }),
        });
        let inner = ctx.inner(0)?;
        ctx.plan_inner(inner, boxed)?;
        let mut wiring = ElemWiring::of(ComponentType::PretzelProblem);
        wiring.set_planned(Planned {
            isDistractor: Wire::constant(if attrs.isDistractor { 1.0 } else { 0.0 }),
            // A circuit's first response is 1 whatever its box is sent.
            response: if fixed {
                Source::Leaf(Leaf::GivenText(Some(id))).into()
            } else {
                inner.port(at.value).into()
            },
        });
        Ok(wiring)
    }
}

/// `_pretzelResponse`: the box of a pretzel's problem.
pub(crate) mod response {
    use crate::components::define::*;

    component! {
        /// The box a student types a problem's number into, or `x`: a
        /// text input its problem plans.
        tags: ["_pretzelResponse"],
        flags: [owned, worked],
        props {
            value: by_planner { text, interactive, rendered },
            // A circuit's first box, which takes nothing: its `disabled`
            // holds this too (ADR 0122).
            closed: by_planner { boolean },
        }
        owner: PretzelProblem,
    }
}

use problem::Props as ProblemProps;

/// What one problem is to its pretzel, as compiled.
struct ProblemInfo {
    /// Its ports.
    inner: Inner,
    /// Whether it is a distractor.
    distractor: bool,
    /// Whether it has a `<statement>` and a given answer.
    whole: bool,
}

/// Its problems, read through the arranger; the order they are shown in,
/// drawn at load; whose answer each shows; and the credit of their
/// responses.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let circuit = attrs.mode == Some("circuit");
    let through = |ty| ty == ComponentType::PretzelArranger || ty == ComponentType::PretzelProblem;
    let reached = ctx.children_through(through);
    // Each problem, and what it holds: the children looked through are
    // numbered in document order, the arranger first.
    let mut problems: Vec<(usize, ProblemInfo)> = Vec::new();
    let mut parts: Vec<(usize, ComponentType, Inner)> = Vec::new();
    let mut wrappers = 0;
    for r in &reached {
        if through(r.ty) {
            wrappers += 1;
        }
        if r.ty == ComponentType::PretzelProblem && r.depth == 1 {
            let distractor = r
                .record
                .as_ref()
                .is_some_and(|rec| problem::Attrs::of(rec).isDistractor);
            problems.push((
                wrappers,
                ProblemInfo {
                    inner: r.inner,
                    distractor,
                    whole: false,
                },
            ));
        } else if r.depth == 2
            && let Some(w) = r.within
        {
            parts.push((w, r.ty, r.inner));
        }
    }
    let problems: Vec<ProblemInfo> = problems
        .into_iter()
        .map(|(w, mut p)| {
            let has = |ty| parts.iter().any(|&(pw, pt, _)| pw == w && pt == ty);
            p.whole = has(ComponentType::Statement) && has(ComponentType::GivenAnswer);
            p
        })
        .collect();
    let n = problems.len();
    if n > MAX_PROBLEMS {
        return Err(Error::Unsupported(format!(
            "<pretzel> of more than {MAX_PROBLEMS} problems"
        )));
    }
    // What a problem holds beside its statement and its answer isn't
    // shown: a warning at each (#5558).
    for (_, ty, inner) in &parts {
        if matches!(
            ty,
            ComponentType::Statement | ComponentType::GivenAnswer | ComponentType::PretzelResponse
        ) {
            continue;
        }
        let child = format!("`<{}>`", ty.tag());
        ctx.warn_at_child(
            inner,
            "doenet-w0107",
            |_| format!("Invalid children for `<problem>`: Found invalid children: {child}"),
            &[
                ("componentType", "problem".to_string()),
                ("children", child.clone()),
                ("rowOfTabular", "false".to_string()),
            ],
        );
    }
    // At each problem without its statement or its answer (#5497).
    for p in problems.iter().filter(|p| !p.whole) {
        ctx.warn_at_child(
            &p.inner,
            "doenet-w0076",
            |_| {
                "Invalid pretzel: each `<problem>` must contain one `<statement>` and one `<answer>`."
                    .to_string()
            },
            &[],
        );
    }
    // At the first problem's `isDistractor` (#5497).
    if circuit && let Some(first) = problems.first().filter(|p| p.distractor) {
        ctx.error_at_child_attribute(
            &first.inner,
            "isDistractor",
            "doenet-e0001",
            "Invalid pretzel: in mode=\"circuit\", the first `<problem>` cannot be a distractor.",
            &[],
        );
    }

    let mut wiring = ElemWiring::with_list(ComponentType::Pretzel, n);

    // The order shown: drawn, all of it, or, in a circuit, all but the
    // first problem, which stays first.
    let fixed = if circuit { n.min(1) } else { 0 };
    let mut order: Vec<Port> = (1..=fixed)
        .map(|k| wiring.hidden(Source::constant(k as f64)))
        .collect();
    let drawn = n - fixed;
    if drawn > 1 {
        let draw = wiring.draw(DrawOn {
            attrs: &[attr::mode],
            children: true,
            resample: None,
        });
        let mut args = vec![draw];
        args.extend((fixed + 1..=n).map(|k| wiring.hidden(Source::constant(k as f64))));
        order.extend(wiring.hidden_vector(VecOp::Shuffle { n: byte(drawn) }, args));
    } else {
        order.extend((fixed + 1..=n).map(|k| wiring.hidden(Source::constant(k as f64))));
    }

    // Whose answer each problem shows: a distractor's own, else the one
    // before it that is no distractor, wrapping.
    let paired: Vec<Port> = (0..n)
        .map(|k| {
            let own = if problems[k].distractor {
                k
            } else {
                (1..=n)
                    .map(|back| (k + n - back) % n)
                    .find(|&j| !problems[j].distractor)
                    .unwrap_or(k)
            };
            wiring.hidden(Source::constant((own + 1) as f64))
        })
        .collect();

    // Each problem's response, and the credit of them all.
    let responses: Vec<Port> = problems
        .iter()
        .map(|p| wiring.hidden(p.inner.port(ProblemProps::PORTS.response)))
        .collect();
    let x = ctx.intern("x");
    let x = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(x))));
    let mut credit_args = Vec::with_capacity(3 * n);
    for (p, &response) in problems.iter().zip(&responses) {
        credit_args.push(wiring.hidden(Source::constant(if p.distractor { 1.0 } else { 0.0 })));
        credit_args.push(wiring.hidden(Source::computed(
            OpSpec::Sym(SymKind::TextEquals {
                case_insensitive: true,
                matching: crate::program::TextMatch::Answer,
                blanks: true,
            }),
            vec![response, x],
        )));
        credit_args.push(wiring.hidden(Source::computed(
            OpSpec::Sym(SymKind::TextNumber),
            vec![response],
        )));
    }
    let credit_if_submit: Wire = if n == 0 {
        Wire::constant(0.0)
    } else {
        Source::vector(
            VecOp::Reduce {
                op: Reduction::PretzelCredit { circuit },
                n: byte(3 * n),
            },
            credit_args,
        )
        .into()
    };

    // What is shown at each place, of the problem there.
    let at_place = |place: Port, of: &[Port]| -> Wire {
        let mut args = vec![place];
        args.extend(of.iter().copied());
        Source::computed(OpSpec::Vec(VecOp::Choose { n: byte(n) }), args).into()
    };
    let answer_problems: Vec<Wire> = order
        .iter()
        .map(|&place| at_place(place, &paired))
        .collect();
    let current: Vec<Wire> = order
        .iter()
        .map(|&place| at_place(place, &responses))
        .collect();
    // None submitted is a blank, until a submission writes them
    // (SAVING-2.1, #5502).
    let submitted: Vec<Wire> = (0..n)
        .map(|_| Source::Leaf(Leaf::missing_text()).into())
        .collect();

    // At most four columns, and at least one.
    let max_columns: Wire = match attrs.maxNumColumns {
        Some(source) => {
            let given = wiring.hidden(source);
            let rounded = wiring.hidden(Source::computed(OpSpec::Round, vec![given]));
            let capped = wiring.hidden(Source::computed_k(OpSpec::Min, rounded, 4.0));
            Source::computed_k(OpSpec::Max, capped, 1.0).into()
        }
        None => Wire::constant(2.0),
    };

    let at = Props::PORTS;
    let mode = ctx.intern(if circuit { "circuit" } else { "pretzel" });
    wiring.set_sequence(
        "problemOrder",
        order.iter().copied().map(Wire::own).collect(),
    );
    wiring.set_sequence("answerProblems", answer_problems);
    wiring.set_sequence("currentResponses", current);
    wiring.set_sequence("submittedResponses", submitted);
    // Its attempts left: its own, or, under a section-wide check work,
    // the container's (ADR 0097).
    let less = wiring.hidden(Source::computed(
        OpSpec::Sub,
        vec![at.maxNumAttempts, at.numSubmissions],
    ));
    let own_left = Source::computed_k(OpSpec::Max, less, 0.0);
    let under = ctx.check_work_ancestor("suppressAnswerSubmitButtons");
    let left = ctx.check_work_ancestor("numAttemptsLeft");
    let num_attempts_left = match (under, left) {
        (Some(under), Some(left)) => {
            let own = wiring.hidden(own_left);
            let left = wiring.hidden(left);
            let under = wiring.hidden(under);
            let pick = wiring.hidden(Source::computed_k(OpSpec::Add, under, 1.0));
            Source::vector(VecOp::Choose { n: 2 }, vec![pick, own, left])
        }
        _ => own_left,
    };
    let out_of_attempts = wiring.hidden(Source::computed_k(OpSpec::Lt, at.numAttemptsLeft, 1.0));
    let hand_graded = match attrs.handGraded {
        Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) => v != 0.0,
        _ => {
            return Err(Error::Unsupported(
                "<pretzel handGraded> must be a literal: it decides how the pretzel is scored"
                    .into(),
            ));
        }
    };
    let correctness = ctx.correctness(
        (attrs.showCorrectness, attrs.colorCorrectness),
        (at.showCorrectness, at.colorCorrectnessWritten),
    );
    // Under the host's cap, as an answer's is (#2498).
    let max_num_attempts = crate::components::containers::check_work::capped_max(
        &mut wiring,
        attrs.maxNumAttempts,
        ctx.host_attempts_cap(),
    )
    .unwrap_or(Source::constant(f64::INFINITY));
    let closed = super::matching::closed_after(
        &mut wiring,
        "pretzel",
        attrs.disableAfterCorrect,
        out_of_attempts,
        at.credit,
    )?;
    let submitted_once = wiring.hidden(Source::computed_k(OpSpec::Min, at.numSubmissions, 1.0));
    let submit_label =
        crate::components::containers::section::submit_label_if_read(ctx, &mut wiring);
    wiring.set_planned(Planned {
        submitLabel: submit_label,
        numProblems: Wire::constant(n as f64),
        numSubmittedResponses: Source::computed_k(OpSpec::Mul, submitted_once, n as f64).into(),
        mode: Source::Leaf(Leaf::GivenText(Some(mode))).into(),
        maxNumColumns: max_columns,
        creditAchievedIfSubmit: credit_if_submit,
        weight: attrs.weight.unwrap_or(Source::given(1.0)).into(),
        maxNumAttempts: max_num_attempts.into(),
        credit: Wire::param(param::CREDIT, 0.0),
        numSubmissions: Wire::param(param::NUM_SUBMISSIONS, 0.0),
        numIncorrectSubmissions: Wire::param(param::NUM_INCORRECT_SUBMISSIONS, 0.0),
        justSubmitted: Wire::param(param::JUST_SUBMITTED, 0.0),
        responseHasBeenSubmitted: Wire::param(param::RESPONSE_HAS_BEEN_SUBMITTED, 0.0),
        numAttemptsLeft: num_attempts_left.into(),
        closed,
        handGraded: Wire::constant(if hand_graded { 1.0 } else { 0.0 }),
        responded: Wire::own(at.responseHasBeenSubmitted),
        showCorrectness: correctness.show.into(),
        colorCorrectness: correctness.color.into(),
        colorCorrectnessWritten: correctness.color_written.into(),
    });
    Ok(wiring)
}

/// `submitAnswer`: with an attempt left and not disabled, takes the
/// credit the responses earn (0 when hand graded) and records them,
/// counting the submission, and the incorrect ones, as the current core.
fn submit(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    if view.disabled() {
        return Vec::new();
    }
    let credit = if view.value(at.handGraded) == 1.0 {
        0.0
    } else {
        view.value(at.creditAchievedIfSubmit)
    };
    let mut requests = vec![
        view.request(at.credit, credit),
        view.request(at.responseHasBeenSubmitted, 1.0),
    ];
    requests.extend(view.copy_sequence(CURRENT_RESPONSES, SUBMITTED_RESPONSES));
    requests.push(view.request(at.justSubmitted, 1.0));
    requests.push(view.request(at.numSubmissions, view.value(at.numSubmissions) + 1.0));
    if credit < 1.0 {
        requests.push(view.request(
            at.numIncorrectSubmissions,
            view.value(at.numIncorrectSubmissions) + 1.0,
        ));
    }
    requests
}

/// The named sequence of the responses typed, by place shown.
const CURRENT_RESPONSES: usize = 2;
/// The named sequence of the responses last submitted.
const SUBMITTED_RESPONSES: usize = 3;

#[cfg(all(test, feature = "testing"))]
#[path = "pretzel.spec.rs"]
mod spec;
