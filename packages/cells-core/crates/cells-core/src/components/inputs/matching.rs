//! `<matching>`: a matching problem. A student matches each `<premise>`
//! to one response (or, with `allowMultipleMatches`, several) among the
//! `<response>`s. A `<match>` groups premises with the response they
//! match; a premise's `matches` names its correct responses too.
//!
//! What a student matched is the matching's own state: per premise, in
//! the order written, a mask of the responses (bit `r - 1` for response
//! `r`, in the order written), `matchState`, which `setMatch` and
//! `clearMatches` write. The order the premises and the responses are
//! shown in is drawn at load (`shuffleOrder`), and a renderer names them
//! by their place shown, which the actions read back. Like an
//! `<answer>`, a matching is a scored item: its `submitAnswer` takes the
//! credit the matches earn ([`Reduction::MatchingCredit`]) and records
//! them.

use crate::compile::api::*;
use crate::compile::ir::ElemId;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::document::ActionView;
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::{Reduction, SymKind, VecOp};
use crate::tick::Request;

/// The most responses of a `<matching>`: a premise's matches are a mask
/// held exactly by one number.
pub(crate) const MAX_RESPONSES: usize = 52;

/// The most premises of a `<matching>`: its credit reads three cells a
/// premise, of at most [`crate::limits::MAX_VEC_IN`].
pub(crate) const MAX_PREMISES: usize = crate::limits::MAX_VEC_IN / 3;

component! {
    /// `<matching>`: premises a student matches to responses (see the
    /// module). `premiseOrder` is, for each place shown, the premise shown
    /// there (from 1, in the order written); `responseOrder`, a list, the
    /// same of the responses. `currentResponses` is, for each premise in
    /// the order written, the list of the responses it is matched to (by
    /// their place written), and `submittedResponses` those last
    /// submitted. `creditAchievedIfSubmit` is the credit the matches earn;
    /// `credit` what the last submit took of it (0 when hand graded).
    tags: ["matching"],
    flags: [container, worked, hides_authored_order],
    needs: Label,
    scored: Item(credit, weight, justSubmitted, handGraded, responded),
    child_types { response: MatchResponse }
    submit: Copies(creditAchievedIfSubmit, credit),
    sequence: [premiseOrder, matchState, currentResponses, submittedResponses, currentState, submittedState]
        quiet [currentState, submittedState]
        unnamed [currentState, submittedState]
        written [matchState, submittedState]
        // One entry per premise (#4908).
        live [premiseOrder: numPremises],
    props {
        // Its label as text (INHERITANCE-1.9; `plan_label`).
        label: display { text },
        // The digits its credit shows where it is referenced (ADR 0124,
        // `credit_digits`).
        displayDigitsForCreditAchieved: echo("3"),
        numPremises: by_planner,
        // How many premises were submitted: none before the first
        // submission, then one per premise (#5245).
        numSubmittedResponses: by_planner,
        numResponses: by_planner { read_by_action },
        // The premises and the responses taking part (not hidden): bit `k`
        // for item `k + 1`, in the order written.
        activePremises: by_planner { read_by_action, unnamed },
        activeResponses: by_planner { read_by_action, unnamed },
        // Rendered: a renderer names a response by its place shown, which
        // the bridge reads back through it (#3349).
        responseOrder: by_planner { rendered },
        allowMultipleMatches: by_planner { boolean, rendered, read_by_action },
        shuffleOrder: by_planner { boolean },
        matchPartial: by_planner { boolean },
        showItemFeedback: by_planner { boolean },
        // The places shown of the premises to check after a submission,
        // and how many (#3349).
        itemFeedback: by_planner { rendered },
        numItemFeedback: by_planner { rendered },
        premisesLabel: by_planner { text, rendered },
        responsesLabel: by_planner { text, rendered },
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
        closed: by_planner { boolean, unnamed },
        handGraded: by_planner { boolean, read_by_action },
        responded: by_planner { boolean },
        // Whether it shows its correctness and colors it
        // (answer.show-correctness, answer.color-correctness): its own,
        // else its container's (INHERITANCE-1.5).
        showCorrectness: by_planner { boolean, rendered },
        colorCorrectness: by_planner { boolean, rendered },
        colorCorrectnessWritten: by_planner { private, boolean },
        // What its check-work button says (answer.submit-label).
        submitLabel: by_planner { text, derived },
    }
    alternate_names {
        // The current core's name for `credit`.
        creditAchieved: credit,
    }
    // What its Check Work button says, as written.
    presentation { submitLabel }
    attributes {
        // The digits its credit shows where a reference reads it.
        displayDigitsForCreditAchieved: Text,
        matchPartial: Bool(true),
        shuffleOrder: Bool(true),
        allowMultipleMatches: Bool(false),
        showItemFeedback: Bool(false),
        premisesLabel: Text,
        responsesLabel: Text,
        weight: Value,
        maxNumAttempts: Value,
        handGraded: Flag(false),
        showCorrectness: OptFlag,
        colorCorrectness: OptFlag,
        // Whether a fully correct submission closes it (`closed_after`).
        disableAfterCorrect: LiteralFlag,
        // How its responses show, read back as written (`displayDigitsForResponses`).
        displayDigitsForResponses: Text,
    }
    actions { submitAnswer: submit, setMatch: set_match, clearMatches: clear_matches }
    params {
        CREDIT,
        NUM_SUBMISSIONS,
        NUM_INCORRECT_SUBMISSIONS,
        JUST_SUBMITTED,
        RESPONSE_HAS_BEEN_SUBMITTED,
    }
    planner: Plan(plan),
}

/// `<premise>`: an item a student matches, its content shown.
pub(crate) mod premise {
    use crate::compile::api::*;
    use crate::components::define::*;

    component! {
        /// A premise of a `<matching>`: content, and the responses
        /// `matches` names as its correct ones. Planned with its
        /// matching, which reads `matches`; `hide` takes it out of the
        /// problem.
        tags: ["premise"],
        flags: [container],
        props {
            hide: display,
            // Its content's text joined, as its slot names it.
            text: by_planner { text, derived },
        }
        attributes {
            matches: Entries,
        }
        planner: Plan(plan),
    }

    /// Its text, its content's joined, where the document reads it (ADR 0127).
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        let text = if ctx.reads_prop("text") {
            ctx.children_joined(&mut wiring)?
                .unwrap_or(Source::Leaf(Leaf::GivenText(None)))
                .into()
        } else {
            Wire::absent()
        };
        wiring.set_planned(Planned { text });
        Ok(wiring)
    }
}

/// `<response>`: what a premise is matched to, its content shown.
pub(crate) mod response {
    use crate::compile::api::*;
    use crate::components::define::*;

    component! {
        /// A response of a `<matching>`: content; `hide` takes it out of
        /// the problem. Written `<response>` in a `<matching>` or a
        /// `<match>`, whose `child_types` say so.
        tags: ["matchResponse"],
        flags: [container, internal],
        props {
            hide: display,
            // Its content's text joined, as a premise's.
            text: by_planner { text, derived },
        }
        planner: Plan(plan),
    }

    /// Its text, its content's joined, where the document reads it (ADR 0127).
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        let text = if ctx.reads_prop("text") {
            ctx.children_joined(&mut wiring)?
                .unwrap_or(Source::Leaf(Leaf::GivenText(None)))
                .into()
        } else {
            Wire::absent()
        };
        wiring.set_planned(Planned { text });
        Ok(wiring)
    }
}

/// `<match>`: premises and the response they match, written together.
pub(crate) mod group {
    use crate::components::define::*;

    component! {
        /// Premises and the one response they match, in a `<matching>`:
        /// looked through, its items the matching's. A response past its
        /// first is a distractor.
        tags: ["match"],
        flags: [container],
        structure: Transparent,
        child_types { response: MatchResponse }
        props {
            hide: display,
            // Attributes read back as the current core shows them (ADR 0124).
            rendered: echo("true"),
            asList: echo("true"),
        }
        presentation { rendered, asList }
    }
}

/// What one item (a premise or a response) is to its matching.
struct Item {
    /// Its ports.
    inner: Inner,
    /// The `<match>` it is in, by place, if any.
    group: Option<usize>,
    /// For a premise, the references its `matches` names.
    matches: Vec<RefId>,
    /// Its element, which a premise's `matches` names.
    elem: Option<ElemId>,
}

/// Its premises and responses, read through the `<match>`es; their correct
/// matches; the orders they are shown in, drawn at load; the student's
/// matches; and their credit.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let through = |ty| ty == ComponentType::Match;
    let reached = ctx.children_through(through);
    let mut premises: Vec<Item> = Vec::new();
    let mut responses: Vec<Item> = Vec::new();
    // Each `<match>`, by place (the group its items name, from 1).
    let mut groups: Vec<Inner> = Vec::new();
    for r in &reached {
        if through(r.ty) {
            groups.push(r.inner);
            // One inside another: its items go together apart from the
            // outer one's (matching.warnings).
            if r.depth > 0 {
                ctx.warn_at_child(
                    &r.inner,
                    "doenet-w0240",
                    |_| "A `<match>` is inside another `<match>`. The premises and response in the inner one go together, apart from the outer one's.".into(),
                    &[],
                );
            }
            continue;
        }
        let group = r.within.filter(|_| r.depth > 0);
        if r.ty == ComponentType::Premise {
            let matches = r
                .record
                .as_ref()
                .map(|rec| premise::Attrs::of(rec).matches.clone())
                .unwrap_or_default()
                .into_iter()
                .filter_map(|piece| match piece {
                    ListPiece::Reference(p) => Some(p),
                    _ => None,
                })
                .collect();
            premises.push(Item {
                inner: r.inner,
                group,
                matches,
                elem: None,
            });
        } else if r.ty == ComponentType::MatchResponse {
            responses.push(Item {
                inner: r.inner,
                group,
                matches: Vec::new(),
                elem: Some(r.inner.elem()),
            });
        }
    }
    let (n, m) = (premises.len(), responses.len());
    if n > MAX_PREMISES || m > MAX_RESPONSES {
        return Err(Error::Unsupported(format!(
            "<matching> of more than {MAX_PREMISES} premises or {MAX_RESPONSES} responses"
        )));
    }
    if n == 0 {
        ctx.warn("doenet-w0242", "A `<matching>` has no `<premise>`.");
    }
    if m == 0 {
        ctx.warn("doenet-w0228", "A `<matching>` has no `<response>`.");
    }
    say_premises_hidden(ctx, &premises, &reached);

    // A `<match>`'s response: its first; any other is a distractor.
    // One with more than one is a warning at that `<match>`
    // (matching.warnings).
    let mut group_response: Vec<(usize, usize)> = Vec::new();
    let mut extra: Vec<usize> = Vec::new();
    for (k, r) in responses.iter().enumerate() {
        if let Some(g) = r.group {
            if group_response.iter().any(|&(gg, _)| gg == g) {
                if !extra.contains(&g) {
                    extra.push(g);
                }
            } else {
                group_response.push((g, k));
            }
        }
    }
    for g in extra {
        if let Some(inner) = groups.get(g - 1) {
            ctx.warn_at_child(
                inner,
                "doenet-w0231",
                |_| "A `<match>` has more than one `<response>`; only the first is the match for its premises, and the rest are distractors.".into(),
                &[],
            );
        }
    }
    // Each premise's correct responses, as a mask.
    let mut correct: Vec<u64> = Vec::with_capacity(n);
    for p in &premises {
        let mut mask = 0u64;
        if let Some(g) = p.group
            && let Some(&(_, k)) = group_response.iter().find(|&&(gg, _)| gg == g)
        {
            mask |= 1 << k;
        }
        let mut unknown = false;
        for &q in &p.matches {
            match ctx
                .target_elem(q)
                .and_then(|x| responses.iter().position(|r| r.elem == Some(x)))
            {
                Some(k) => mask |= 1 << k,
                None => unknown = true,
            }
        }
        // At the premise's `matches`: one naming no response can't be
        // used, an error (DIAGNOSTICS-2.8, #5234); several without
        // `allowMultipleMatches`, a warning (#4909).
        if unknown {
            ctx.error_at_child_attribute(
                &p.inner,
                "matches",
                "doenet-w0229",
                "A `<premise>`'s `matches` names something that is no `<response>` of its `<matching>`.",
                &[],
            );
        }
        if mask.count_ones() > 1 && !attrs.allowMultipleMatches {
            let _ = ctx.warn_at_child_attribute(
                &p.inner,
                "matches",
                "doenet-w0230",
                "A `<premise>` has more than one correct response, but `allowMultipleMatches` is not set: only the first is correct.",
                &[],
            );
            mask &= mask.wrapping_neg();
        }
        correct.push(mask);
    }

    let mut wiring = ElemWiring::with_list(ComponentType::Matching, n);

    // The orders shown, each shuffled when `shuffleOrder` says: by the
    // element's one draw, the responses by a second number made from it.
    let shuffled = attrs.shuffleOrder && (n > 1 || m > 1);
    let draws = shuffled.then(|| {
        let draw = wiring.draw(DrawOn {
            attrs: &[attr::shuffleOrder],
            children: true,
            resample: None,
        });
        let scaled = wiring.hidden(Source::computed_k(OpSpec::Mul, draw, 7919.0));
        let whole = wiring.hidden(Source::computed(OpSpec::Floor, vec![scaled]));
        let drawn = wiring.hidden(Source::computed(OpSpec::Sub, vec![scaled, whole]));
        // A draw the variant names (below 0, ADR 0085) names the
        // premises' order, then the responses' past every premises' order
        // (`n^n`): the second is that, `-(1 + floor((-draw - 1) / n^n))`.
        // Above 0 it is 0, so the two are added, each where it applies.
        let past = (n as f64).powi(n as i32);
        let code = wiring.hidden(Source::op(
            OpSpec::Sub,
            vec![Arg::Const(-1.0), Arg::Own(draw)],
        ));
        let over = wiring.hidden(Source::computed_k(OpSpec::Div, code, past));
        let higher = wiring.hidden(Source::computed(OpSpec::Floor, vec![over]));
        let named = wiring.hidden(Source::op(
            OpSpec::Sub,
            vec![Arg::Const(-1.0), Arg::Own(higher)],
        ));
        let is_named = wiring.hidden(Source::computed_k(OpSpec::Lt, draw, 0.0));
        let named = wiring.hidden(Source::computed(OpSpec::Mul, vec![named, is_named]));
        let not_named = wiring.hidden(Source::op(
            OpSpec::Sub,
            vec![Arg::Const(1.0), Arg::Own(is_named)],
        ));
        let drawn = wiring.hidden(Source::computed(OpSpec::Mul, vec![drawn, not_named]));
        let second = wiring.hidden(Source::computed(OpSpec::Add, vec![named, drawn]));
        (draw, second)
    });
    let order = |wiring: &mut ElemWiring, count: usize, draw: Option<Port>| -> Vec<Port> {
        let places: Vec<Port> = (1..=count)
            .map(|k| wiring.hidden(Source::constant(k as f64)))
            .collect();
        match draw {
            Some(draw) if count > 1 => {
                let mut args = vec![draw];
                args.extend(places);
                wiring.hidden_vector(VecOp::Shuffle { n: byte(count) }, args)
            }
            _ => places,
        }
    };
    let premise_order = order(&mut wiring, n, draws.map(|d| d.0));
    let response_order = order(&mut wiring, m, draws.map(|d| d.1));

    // Whether each item takes part: not hidden.
    let hide_of = |item: &Item, port: Port| item.inner.port(port);
    let active = |wiring: &mut ElemWiring, items: &[Item], hide: Port| -> Vec<Port> {
        items
            .iter()
            .map(|item| {
                // Not given is not hidden.
                let hide = wiring.hidden(hide_of(item, hide));
                let hidden = wiring.hidden(Source::computed_k(OpSpec::NanTo, hide, 0.0));
                wiring.hidden(Source::op(
                    OpSpec::Sub,
                    vec![Arg::Const(1.0), Arg::Own(hidden)],
                ))
            })
            .collect()
    };
    let premise_active = active(&mut wiring, &premises, premise::Props::PORTS.hide);
    let response_active = active(&mut wiring, &responses, response::Props::PORTS.hide);
    let active_premises = active_mask(&mut wiring, &premise_active);
    let active_responses = active_mask(&mut wiring, &response_active);

    // The student's matches, and the credit they earn.
    let at = Props::PORTS;
    let masks: Vec<Wire> = (0..n).map(|_| Source::given(0.0).into()).collect();
    wiring.set_sequence("matchState", masks);
    // Those that take part: a match to a hidden response, or of a hidden
    // premise, is none, though it is kept for when the item is shown.
    let shown: Vec<Wire> = (wiring.sequence_ports("matchState").into_iter())
        .zip(&premise_active)
        .map(|(state, &premise)| {
            Source::vector(
                VecOp::Reduce {
                    op: Reduction::MatchesShown,
                    n: 3,
                },
                vec![state, at.activeResponses, premise],
            )
            .into()
        })
        .collect();
    wiring.set_sequence("currentState", shown);
    let mask_ports = wiring.sequence_ports("currentState");
    let mut credit_args = Vec::with_capacity(3 * n);
    for k in 0..n {
        credit_args.push(mask_ports[k]);
        credit_args.push(wiring.hidden(Source::constant(correct[k] as f64)));
        credit_args.push(premise_active[k]);
    }
    let credit_if_submit: Wire = if n == 0 {
        Wire::constant(0.0)
    } else {
        Source::vector(
            VecOp::Reduce {
                op: Reduction::MatchingCredit {
                    partial: attrs.matchPartial,
                },
                n: byte(3 * n),
            },
            credit_args,
        )
        .into()
    };
    let current: Vec<Wire> = mask_ports
        .iter()
        .map(|&p| Source::computed(OpSpec::Sym(SymKind::MaskList), vec![p]).into())
        .collect();
    let empty = wiring.hidden(Source::constant(0.0));
    // The matches last submitted, each a mask as `matchState`'s is, which
    // the submit writes and `submittedResponses` lists.
    let taken: Vec<Wire> = (0..n).map(|_| Source::given(0.0).into()).collect();
    wiring.set_sequence("submittedState", taken);
    let submitted: Vec<Wire> = (wiring.sequence_ports("submittedState").into_iter())
        .map(|p| Source::computed(OpSpec::Sym(SymKind::MaskList), vec![p]).into())
        .collect();
    wiring.set_sequence(
        "premiseOrder",
        premise_order.iter().copied().map(Wire::own).collect(),
    );
    wiring.set_sequence("currentResponses", current);
    wiring.set_sequence("submittedResponses", submitted);

    // The responses' order, a list.
    let response_list: Wire = if m == 0 {
        Wire::absent()
    } else {
        let as_math: Vec<Port> = response_order
            .iter()
            .map(|&p| {
                wiring.hidden(Source::computed(
                    OpSpec::Sym(SymKind::NumberAsMath {
                        writes: false,
                        symbolic: false,
                    }),
                    vec![p],
                ))
            })
            .collect();
        Source::computed(
            OpSpec::Sym(SymKind::ListOf {
                n: byte(m),
                kinds: 0,
            }),
            as_math,
        )
        .into()
    };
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
                "<matching handGraded> must be a literal: it decides how the matching is scored"
                    .into(),
            ));
        }
    };
    let text = |ctx: &mut PlanCtx<'_, '_>, t: &str| -> Wire {
        let id = ctx.intern(t);
        Source::Leaf(Leaf::GivenText(Some(id))).into()
    };
    let check = if attrs.showItemFeedback && !hand_graded {
        wrong_matches(&mut wiring, &mask_ports, &correct, &premise_active)
    } else {
        Vec::new()
    };
    let correctness = ctx.correctness(
        (attrs.showCorrectness, attrs.colorCorrectness),
        (at.showCorrectness, at.colorCorrectnessWritten),
    );
    let (item_feedback, num_item_feedback) = item_feedback(
        &mut wiring,
        ItemFeedbackOf {
            shows: correctness.show.clone(),
            show: attrs.showItemFeedback && !hand_graded,
            check,
            order: draws.is_some().then_some(premise_order.as_slice()),
            empty,
            num_submissions: at.numSubmissions,
            just_submitted: at.justSubmitted,
        },
    );
    let bool_wire = |b: bool| Wire::constant(if b { 1.0 } else { 0.0 });
    let closed = closed_after(
        &mut wiring,
        "matching",
        attrs.disableAfterCorrect,
        out_of_attempts,
        at.credit,
    )?;
    let submitted_once = wiring.hidden(Source::computed_k(OpSpec::Min, at.numSubmissions, 1.0));
    let submit_label =
        crate::components::containers::section::submit_label_if_read(ctx, &mut wiring);
    wiring.set_planned(Planned {
        numPremises: Wire::constant(n as f64),
        numSubmittedResponses: Source::computed_k(OpSpec::Mul, submitted_once, n as f64).into(),
        numResponses: Wire::constant(m as f64),
        activePremises: active_premises,
        activeResponses: active_responses,
        responseOrder: response_list,
        allowMultipleMatches: bool_wire(attrs.allowMultipleMatches),
        shuffleOrder: bool_wire(attrs.shuffleOrder),
        matchPartial: bool_wire(attrs.matchPartial),
        showItemFeedback: bool_wire(attrs.showItemFeedback),
        itemFeedback: item_feedback,
        numItemFeedback: num_item_feedback,
        premisesLabel: text(ctx, attrs.premisesLabel.as_deref().unwrap_or("Items")),
        responsesLabel: text(ctx, attrs.responsesLabel.as_deref().unwrap_or("Matches")),
        creditAchievedIfSubmit: credit_if_submit,
        weight: attrs.weight.unwrap_or(Source::given(1.0)).into(),
        maxNumAttempts: attrs
            .maxNumAttempts
            .unwrap_or(Source::constant(f64::INFINITY))
            .into(),
        credit: Wire::param(param::CREDIT, 0.0),
        numSubmissions: Wire::param(param::NUM_SUBMISSIONS, 0.0),
        numIncorrectSubmissions: Wire::param(param::NUM_INCORRECT_SUBMISSIONS, 0.0),
        justSubmitted: Wire::param(param::JUST_SUBMITTED, 0.0),
        responseHasBeenSubmitted: Wire::param(param::RESPONSE_HAS_BEEN_SUBMITTED, 0.0),
        numAttemptsLeft: num_attempts_left.into(),
        closed,
        handGraded: bool_wire(hand_graded),
        responded: Wire::own(at.responseHasBeenSubmitted),
        showCorrectness: correctness.show.into(),
        colorCorrectness: correctness.color.into(),
        colorCorrectnessWritten: correctness.color_written.into(),
        submitLabel: submit_label,
    });
    Ok(wiring)
}

/// Says where every premise is hidden, so there is nothing to match: a
/// warning at the matching where that is so for good, and an info at load where a
/// value a reader can change decides it (matching.diagnostics,
/// DIAGNOSTICS-2.1, DIAGNOSTICS-2.9, #5869). Nothing where one always
/// shows, two are never hidden together (`$b` and `not $b`), or how many
/// premises there are isn't written (a repeat's).
fn say_premises_hidden(ctx: &mut PlanCtx<'_, '_>, premises: &[Item], reached: &[Reached]) {
    let holds_no_other = |ty| {
        matches!(
            ty,
            ComponentType::Match | ComponentType::Label | ComponentType::ShortDescription
        )
    };
    if premises.is_empty()
        || reached
            .iter()
            .any(|r| r.ty.structure_kind().is_some() && !holds_no_other(r.ty))
    {
        return;
    }
    let mut varies: Vec<String> = Vec::new();
    for premise in premises {
        match ctx.child_hiding(&premise.inner) {
            Hiding::Hidden => {}
            Hiding::Varies(written) => varies.push(written),
            Hiding::Shown | Hiding::Unknown => return,
        }
    }
    if varies.is_empty() {
        ctx.warn_with(
            "doenet-w0241",
            "Every `<premise>` in the `<matching>` is hidden, so the reader has nothing to match and can earn no credit.",
            &[("component", "matching".to_string())],
        );
    } else if !varies.iter().any(|a| varies.iter().any(|b| denies(a, b))) {
        ctx.info_at_attribute(
            None,
            "cells-matching-premises-may-hide",
            "Values that can change can hide every `<premise>` in this `<matching>`: while they are all hidden, the reader has nothing to match and can earn no credit.",
            &[],
        );
    }
}

/// Whether condition `a`, as written, is `b` denied (`not $b`, `!($b)`).
fn denies(a: &str, b: &str) -> bool {
    fn bare(text: &str) -> &str {
        let text = text.trim();
        match text.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
            Some(inner) if !inner.contains(['(', ')']) => inner.trim(),
            _ => text,
        }
    }
    let a = a.trim();
    let denied = a.strip_prefix('!').or_else(|| {
        let rest = a.strip_prefix("not")?;
        rest.starts_with([' ', '(']).then_some(rest)
    });
    // `not $a or $b` denies `$a` alone.
    denied.is_some_and(|d| {
        let one = bare(d);
        one == bare(b) && (one != d.trim() || !one.contains(char::is_whitespace))
    })
}

/// Whether a matching, a card sort or a pretzel takes no more
/// submissions (ADR 0122): none left, `out_of_attempts`, or, with
/// `disableAfterCorrect` written true, the credit it recorded at a
/// submission is full, as the current core's `disabled` (a submission
/// that earned full credit, `hasBeenCorrect`). Written with a reference,
/// it is refused: only a literal is modelled.
pub(super) fn closed_after(
    wiring: &mut ElemWiring,
    tag: &str,
    disable_after_correct: Option<Option<bool>>,
    out_of_attempts: Port,
    credit: Port,
) -> Result<Wire> {
    Ok(match disable_after_correct {
        None | Some(Some(false)) => Wire::own(out_of_attempts),
        Some(Some(true)) => {
            let full = wiring.hidden(Source::op(
                OpSpec::Le,
                vec![Arg::Const(1.0), Arg::Own(credit)],
            ));
            Source::computed(OpSpec::Max, vec![out_of_attempts, full]).into()
        }
        Some(None) => {
            return Err(Error::Unsupported(format!(
                "<{tag} disableAfterCorrect> written with a reference: only a literal is modelled"
            )));
        }
    })
}

/// The mask of the items of `active` (1 for each that takes part) that
/// take part: bit `k` for item `k + 1`.
pub(super) fn active_mask(wiring: &mut ElemWiring, active: &[Port]) -> Wire {
    let mut mask: Option<Port> = None;
    for (k, &a) in active.iter().enumerate() {
        let bit = wiring.hidden(Source::computed_k(OpSpec::Mul, a, (1u64 << k) as f64));
        mask = Some(match mask {
            None => bit,
            Some(m) => wiring.hidden(Source::computed(OpSpec::Add, vec![m, bit])),
        });
    }
    mask.map_or(Wire::constant(0.0), Wire::own)
}

/// What a matching's (or a card sort's) item feedback is made of.
pub(super) struct ItemFeedbackOf<'a> {
    /// `showItemFeedback`, and not hand graded.
    pub(super) show: bool,
    /// Whether it shows correctness (its `showCorrectness`).
    pub(super) shows: Source,
    /// Whether each premise (card), in the order written, is to be
    /// checked, once submitted.
    pub(super) check: Vec<Port>,
    /// The premise shown at each place, when the order is drawn.
    pub(super) order: Option<&'a [Port]>,
    /// A constant 0.
    pub(super) empty: Port,
    /// The component's `numSubmissions` and `justSubmitted`.
    pub(super) num_submissions: Port,
    pub(super) just_submitted: Port,
}

/// Whether each premise of a matching is to be checked: matched to other
/// than its correct responses, and matched to something (a premise
/// matched to nothing is never marked, which would tell a distractor),
/// and taking part.
fn wrong_matches(
    wiring: &mut ElemWiring,
    masks: &[Port],
    correct: &[u64],
    active: &[Port],
) -> Vec<Port> {
    (0..masks.len())
        .map(|k| {
            let mask = masks[k];
            let right = wiring.hidden(Source::computed_k(OpSpec::Eq, mask, correct[k] as f64));
            let wrong = wiring.hidden(Source::computed(OpSpec::Not, vec![right]));
            let matched = wiring.hidden(Source::op(
                OpSpec::Lt,
                vec![Arg::Const(0.0), Arg::Own(mask)],
            ));
            let both = wiring.hidden(Source::computed(OpSpec::Mul, vec![wrong, matched]));
            wiring.hidden(Source::computed(OpSpec::Mul, vec![both, active[k]]))
        })
        .collect()
}

/// A matching's item feedback (#3349), as the current core's: the places
/// shown of the premises to check (`check`), a list, and how many. Empty
/// unless `showItemFeedback`, correctness shown, not hand graded,
/// submitted, and nothing changed since (`justSubmitted`). The matches
/// are then the submitted ones.
pub(super) fn item_feedback(wiring: &mut ElemWiring, of: ItemFeedbackOf<'_>) -> (Wire, Wire) {
    let empty_list =
        || -> Wire { Source::computed(OpSpec::Sym(SymKind::MaskList), vec![of.empty]).into() };
    let n = of.check.len();
    if !of.show || n == 0 {
        return (empty_list(), Wire::constant(0.0));
    }
    let shows = of.shows;
    if matches!(shows, Source::Leaf(Leaf::Const(v)) if v == 0.0) {
        return (empty_list(), Wire::constant(0.0));
    }
    let check = of.check;
    // Whether the premise shown at each place is: bit `s` of a mask for
    // place `s + 1`.
    let mut mask = None;
    let mut count = None;
    for s in 0..n {
        let flag = match of.order {
            Some(order) => {
                let mut args = vec![order[s]];
                args.extend(check.iter().copied());
                wiring.hidden(Source::computed(
                    OpSpec::Vec(VecOp::Choose { n: byte(n) }),
                    args,
                ))
            }
            None => check[s],
        };
        let bit = wiring.hidden(Source::computed_k(OpSpec::Mul, flag, (1u64 << s) as f64));
        let add = |acc: Option<Port>, p: Port, wiring: &mut ElemWiring| {
            Some(match acc {
                None => p,
                Some(a) => wiring.hidden(Source::computed(OpSpec::Add, vec![a, p])),
            })
        };
        mask = add(mask, bit, wiring);
        count = add(count, flag, wiring);
    }
    let (Some(mask), Some(count)) = (mask, count) else {
        unreachable!("a premise");
    };
    // Shown only while correctness is, just after a submission.
    let shows = wiring.hidden(shows);
    let submitted = wiring.hidden(Source::op(
        OpSpec::Lt,
        vec![Arg::Const(0.0), Arg::Own(of.num_submissions)],
    ));
    let just = wiring.hidden(Source::computed(
        OpSpec::Mul,
        vec![submitted, of.just_submitted],
    ));
    let gate = wiring.hidden(Source::computed(OpSpec::Mul, vec![shows, just]));
    let gated = wiring.hidden(Source::computed(OpSpec::Mul, vec![mask, gate]));
    (
        Source::computed(OpSpec::Sym(SymKind::MaskList), vec![gated]).into(),
        Source::computed(OpSpec::Mul, vec![count, gate]).into(),
    )
}

/// The named sequences, by place.
const MATCH_STATE: usize = 1;
const CURRENT_STATE: usize = 4;
const SUBMITTED_STATE: usize = 5;

/// `setMatch(premise, response, matched)`: match (`matched` 1, the
/// default) or unmatch premise `premise` to response `response`, each by
/// its place written, from 1; without `allowMultipleMatches`, a match
/// replaces the premise's. A renderer names them by their places shown,
/// which the bridge reads back through `premiseOrder` and
/// `responseOrder`, so no renderer learns the order written. Nothing for
/// an index out of range, a disabled matching, or a request that changes
/// nothing.
fn set_match(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    if view.disabled() {
        return Vec::new();
    }
    let premises = view.sequence(MATCH_STATE).len();
    let index = |x: Option<&f64>, n: usize| -> Option<usize> {
        let x = *x?;
        (x.fract() == 0.0 && x >= 1.0 && x <= n as f64).then(|| x as usize - 1)
    };
    let m = view.value(at.numResponses) as usize;
    let (Some(premise), Some(response)) = (index(args.first(), premises), index(args.get(1), m))
    else {
        return Vec::new();
    };
    // A hidden item takes part in no match.
    let shown = |mask: f64, k: usize| mask as u64 & (1 << k) != 0;
    if !shown(view.value(at.activePremises), premise)
        || !shown(view.value(at.activeResponses), response)
    {
        return Vec::new();
    }
    let matched = args.get(2).is_none_or(|&x| x != 0.0);
    let current = view.sequence(CURRENT_STATE)[premise] as u64;
    let bit = 1u64 << response;
    let next = if matched {
        if current & bit != 0 {
            return Vec::new();
        }
        if view.value(at.allowMultipleMatches) == 1.0 {
            current | bit
        } else {
            bit
        }
    } else {
        if current & bit == 0 {
            return Vec::new();
        }
        current & !bit
    };
    vec![view.request_sequence(MATCH_STATE, premise, next as f64)]
}

/// `clearMatches`: every premise matched to nothing.
fn clear_matches(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    if view.disabled() {
        return Vec::new();
    }
    view.sequence(MATCH_STATE)
        .iter()
        .enumerate()
        .filter(|&(_, &m)| m != 0.0)
        .map(|(k, _)| view.request_sequence(MATCH_STATE, k, 0.0))
        .collect()
}

/// `submitAnswer`: with an attempt left and not disabled, takes the
/// credit the matches earn (0 when hand graded) and records them,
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
    requests.extend(view.copy_sequence(CURRENT_STATE, SUBMITTED_STATE));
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

#[cfg(all(test, feature = "testing"))]
#[path = "matching.spec.rs"]
mod spec;
