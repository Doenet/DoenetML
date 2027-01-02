//! `<cardSort>`: an open card sort (CORE-REQUESTS row 101, #3349). A
//! student sorts a shuffled pool of `<card>`s into unlabeled piles of
//! their own making, so that the cards in each pile belong together. The
//! author writes the correct sorting with `<pile>`s; a card outside any
//! pile belongs alone. Graded as the current core's `calculateCardSortCredit`
//! ([`Reduction::CardSort`]): the student's piles are paired with the
//! key's to keep as many cards in place as can be.
//!
//! What a student sorted is the card sort's own state: per card, in the
//! order written, the number of its pile (0 for the pool), `matchState`,
//! which `setMatch`, `setMatchWith` and `clearMatches` write. A new pile
//! takes the smallest number no card uses, a pile keeps its number while
//! it has a card, and nothing is renumbered. Drawn by `<matching>`'s
//! renderer in its open mode (`view/matching.rs`).

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::document::ActionView;
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::card_sort::CardSortOut;
use crate::program::{Reduction, VecOp};
use crate::tick::Request;

use super::matching::{ItemFeedbackOf, closed_after, item_feedback};

/// The most cards of a `<cardSort>`: its grading reads two cells a card,
/// of at most [`crate::limits::MAX_VEC_IN`].
pub(crate) const MAX_CARDS: usize = crate::limits::MAX_VEC_IN / 2;

component! {
    /// `<cardSort>`: cards a student sorts into piles (see the module).
    /// `premiseOrder` is, for each place shown, the card shown there (from
    /// 1, in the order written); `matchState` each card's pile (0 for
    /// none); `currentResponses` the same of the cards taking part (0 for
    /// a hidden one), and `submittedResponses` those last submitted.
    tags: ["cardSort"],
    flags: [container, worked, hides_authored_order],
    needs: Label,
    scored: Item(credit, weight, justSubmitted, handGraded, responded),
    submit: Copies(creditAchievedIfSubmit, credit),
    sequence: [premiseOrder, matchState, currentResponses, submittedResponses]
        written [matchState, submittedResponses]
        live [premiseOrder: numPremises, matchState: numPremises, currentResponses: numPremises, submittedResponses: numSubmittedResponses],
    props {
        // Its label as text (INHERITANCE-1.9; `plan_label`).
        label: display { text },
        // The digits its credit shows where it is referenced (ADR 0124,
        // `credit_digits`).
        displayDigitsForCreditAchieved: echo("3"),
        numPremises: by_planner { read_by_action },
        // How many responses were submitted: none before the first
        // submission, then one per card (#4908).
        numSubmittedResponses: by_planner,
        // The cards taking part (not hidden): bit `k` for card `k + 1`,
        // in the order written.
        activeCards: by_planner { read_by_action },
        numResponses: by_planner,
        // A card sort has no responses: as a matching's with none.
        responseOrder: by_planner,
        shuffleOrder: by_planner { boolean },
        matchPartial: by_planner { boolean },
        showItemFeedback: by_planner { boolean },
        showNumPiles: by_planner { boolean, rendered },
        // The piles of the correct sorting, and those the student made.
        numKeyPiles: by_planner { rendered },
        numPilesMade: by_planner,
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
        // The current core's names.
        creditAchieved: credit,
        numCards: numPremises,
        poolLabel: premisesLabel,
        pilesLabel: responsesLabel,
    }
    // What its Check Work button says, as written.
    presentation { submitLabel }
    attributes {
        // The digits its credit shows where a reference reads it.
        displayDigitsForCreditAchieved: Written,
        // Random piles of the right sizes would earn half credit or more
        // on average: all or nothing unless told otherwise.
        matchPartial: Bool(false),
        shuffleOrder: Bool(true),
        showItemFeedback: Bool(false),
        showNumPiles: Bool(false),
        poolLabel: Text,
        pilesLabel: Text,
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
    actions {
        submitAnswer: submit,
        setMatch: set_match,
        setMatchWith: set_match_with,
        clearMatches: clear_matches,
    }
    params {
        CREDIT,
        NUM_SUBMISSIONS,
        NUM_INCORRECT_SUBMISSIONS,
        JUST_SUBMITTED,
        RESPONSE_HAS_BEEN_SUBMITTED,
    }
    planner: Plan(plan),
}

/// `<card>`: a card of a `<cardSort>`, its content shown.
pub(crate) mod card {
    use crate::compile::api::*;
    use crate::components::define::*;

    component! {
        /// A card of a `<cardSort>`: content. Planned with its card sort;
        /// `hide` takes it out of the sort.
        tags: ["card"],
        flags: [container],
        props {
            hide: display,
            // Its content's text joined, as a premise's shows.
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

/// `<pile>`: cards that belong together, in a `<cardSort>`'s key.
pub(crate) mod pile {
    use crate::components::define::*;

    component! {
        /// The cards that belong together in the correct sorting of a
        /// `<cardSort>`: looked through, its cards the card sort's. Never
        /// shown as a pile: a student makes their own.
        tags: ["pile"],
        flags: [container],
        structure: Transparent,
        // A `<response>` in it, which a card sort doesn't use, is content
        // with a warning at it (cardSort.diagnostics, #5243), not an
        // unknown tag.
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

/// What `doenet-w0244` says.
const ALONE: &str = "Every card of a `<cardSort>` belongs alone: no `<pile>` has two cards.";

/// The most ways tried to leave each pile one card.
const MAX_WAYS: usize = 256;

/// Whether no pile of `cards`, each with its key group, has two cards shown:
/// for good, by what is written, or while a reader has cards hidden
/// (cardSort.diagnostics, DIAGNOSTICS-2.9, #5856). Hidden ones are told only
/// where all cards are `counted`.
fn no_pile_of_two(ctx: &PlanCtx<'_, '_>, cards: &[(Inner, f64)], counted: bool) -> Together {
    let mut piles: Vec<(f64, Vec<Inner>)> = Vec::new();
    for &(card, key) in cards {
        match piles.iter_mut().find(|(k, _)| *k == key) {
            Some((_, pile)) => pile.push(card),
            None => piles.push((key, vec![card])),
        }
    }
    piles.retain(|(_, pile)| pile.len() > 1);
    if piles.is_empty() {
        return Together::Always;
    }
    let ways = (piles.iter()).try_fold(1usize, |n, (_, pile)| n.checked_mul(pile.len()));
    let Some(ways) = ways.filter(|&n| counted && n <= MAX_WAYS) else {
        return Together::Unknown;
    };
    // Each way to leave one card of every pile, the others hidden.
    let mut found = Together::Unknown;
    for way in 0..ways {
        let mut left = way;
        let mut hidden = Vec::new();
        for (_, pile) in &piles {
            let kept = left % pile.len();
            left /= pile.len();
            hidden.extend((pile.iter().enumerate()).filter_map(|(k, &c)| (k != kept).then_some(c)));
        }
        match ctx.hidden_together(&hidden) {
            Together::Always => return Together::Always,
            Together::Sometimes => found = Together::Sometimes,
            Together::Unknown => {}
        }
    }
    found
}

/// Its cards, read through the `<pile>`s; their key; the order they are
/// shown in, drawn at load; the student's piles; and their credit.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let through = |ty| ty == ComponentType::Pile;
    let reached = ctx.children_through(through);
    super::matching::refuse_made_items(&reached, "card")?;
    // Each card, and its key group: its innermost `<pile>`'s place, or
    // one of its own.
    let mut cards: Vec<(Inner, f64)> = Vec::new();
    // The `hide`s of the piles each card is in, which hide it too (#5877).
    let mut piles_hide: Vec<Vec<RefId>> = Vec::new();
    let mut around: Vec<Option<RefId>> = Vec::new();
    for r in &reached {
        around.truncate(r.depth);
        if r.ty == ComponentType::Pile {
            around.push(ctx.written_child_hide(r.inner.elem()));
        }
        if r.ty != ComponentType::Card {
            continue;
        }
        piles_hide.push(around.iter().copied().flatten().collect());
        let key = match r.within.filter(|_| r.depth > 0) {
            Some(g) => g as f64 + 1.0,
            None => -(cards.len() as f64) - 1.0,
        };
        cards.push((r.inner, key));
    }
    let n = cards.len();
    if n > MAX_CARDS {
        return Err(Error::Unsupported(format!(
            "<cardSort> of more than {MAX_CARDS} cards"
        )));
    }
    // A `<pile>` with nothing in it adds nothing to the key: a warning at
    // it (cardSort.warnings).
    for (i, r) in reached.iter().enumerate() {
        let empty = r.ty == ComponentType::Pile
            && reached.get(i + 1).is_none_or(|next| next.depth <= r.depth);
        if empty {
            ctx.warn_at_child(
                &r.inner,
                "doenet-w0245",
                |_| {
                    "A `<pile>` has no `<card>`s in it, so it adds nothing to the answer key."
                        .into()
                },
                &[],
            );
        }
    }
    // What a `<pile>` holds that is no card: a warning at it, one for
    // each (cardSort.diagnostics, #5243). A pile inside another makes a
    // pile of its own; a group or a repeat is looked through for cards.
    for r in reached.iter().filter(|r| r.depth > 0) {
        let (code, message) = match r.ty {
            ComponentType::Card => continue,
            ComponentType::Pile => (
                "doenet-w0247",
                "A `<pile>` is inside another `<pile>`. Its cards make a pile of their own in the answer key, not part of the outer pile.",
            ),
            ComponentType::MatchResponse => (
                "doenet-w0250",
                "A `<pile>` contains a `<response>`, which a `<cardSort>` does not use. A card sort has only `<card>`s; to match items to responses, use `<matching>`.",
            ),
            ty if ty.structure_kind().is_some() => continue,
            _ => (
                "doenet-w0246",
                "A `<pile>` contains content that is not in a `<card>`. Only cards are sorted, so that content is not shown as part of the problem; put it inside a `<card>`. Cards that a `<repeat>`, `<group>` or reference inside the pile makes do belong to the pile.",
            ),
        };
        ctx.warn_at_child(&r.inner, code, |_| message.into(), &[]);
    }
    // How many cards are written isn't all there is where a repeat may
    // make more.
    let counted = reached.iter().all(|r| {
        r.ty.structure_kind().is_none()
            || matches!(
                r.ty,
                ComponentType::Pile | ComponentType::Label | ComponentType::ShortDescription
            )
    });
    if n == 0 {
        ctx.warn("doenet-w0243", "A `<cardSort>` has no `<card>`.");
    } else {
        match no_pile_of_two(ctx, &cards, counted) {
            Together::Always => {
                ctx.warn("doenet-w0244", ALONE);
            }
            Together::Sometimes => ctx.info_at_attribute(None, "doenet-w0244", ALONE, &[]),
            Together::Unknown => {}
        }
    }

    // A text written on cards of two piles: which pile a card with it
    // belongs in can't be told by looking (as the current core warns).
    let mut piles_of_text: Vec<(String, f64)> = Vec::new();
    let mut shared = false;
    for (inner, key) in &cards {
        let Some(text) = ctx.child_literal_text(inner.elem()) else {
            continue;
        };
        if text.is_empty() {
            continue;
        }
        shared |= piles_of_text.iter().any(|(t, k)| *t == text && k != key);
        piles_of_text.push((text, *key));
    }
    if shared {
        ctx.warn(
            "doenet-w0248",
            "Two `<card>`s of the `<cardSort>` have the same text but belong in different piles. Students cannot tell these cards apart, so they may lose credit for a sorting they cannot see is wrong. Make each card distinct.",
        );
    }

    let mut wiring = ElemWiring::with_list(ComponentType::CardSort, n);

    // The order shown, shuffled when `shuffleOrder` says, by the
    // element's one draw.
    let places: Vec<Port> = (1..=n)
        .map(|k| wiring.hidden(Source::constant(k as f64)))
        .collect();
    let shuffled = attrs.shuffleOrder && n > 1;
    let order: Vec<Port> = if shuffled {
        let draw = wiring.draw(DrawOn {
            attrs: &[attr::shuffleOrder],
            children: true,
            resample: None,
        });
        let mut args = vec![draw];
        args.extend(places.iter().copied());
        wiring.hidden_vector(VecOp::Shuffle { n: byte(n) }, args)
    } else {
        places
    };

    // Whether each card takes part: not hidden.
    let active: Vec<Port> = cards
        .iter()
        .zip(piles_hide)
        .map(|((inner, _), piles)| {
            let hide = wiring.hidden(inner.port(card::Props::PORTS.hide));
            let mut hidden = wiring.hidden(Source::computed_k(OpSpec::NanTo, hide, 0.0));
            for pile in piles {
                let hide = wiring.hidden(Source::reference(pile));
                let hide = wiring.hidden(Source::computed_k(OpSpec::NanTo, hide, 0.0));
                hidden = wiring.hidden(Source::computed(OpSpec::Max, vec![hidden, hide]));
            }
            wiring.hidden(Source::op(
                OpSpec::Sub,
                vec![Arg::Const(1.0), Arg::Own(hidden)],
            ))
        })
        .collect();

    let active_mask = super::matching::active_mask(&mut wiring, &active);

    // The student's piles, and what the grading reads: a pair per card,
    // its pile (-1 for a card taking no part) and its key group.
    let at = Props::PORTS;
    let piles: Vec<Wire> = (0..n).map(|_| Source::given(0.0).into()).collect();
    wiring.set_sequence("matchState", piles);
    let pile_ports = wiring.sequence_ports("matchState");
    let mut graded = Vec::with_capacity(2 * n);
    for k in 0..n {
        let plus = wiring.hidden(Source::computed_k(OpSpec::Add, pile_ports[k], 1.0));
        let kept = wiring.hidden(Source::computed(OpSpec::Mul, vec![plus, active[k]]));
        graded.push(wiring.hidden(Source::computed_k(OpSpec::Add, kept, -1.0)));
        graded.push(wiring.hidden(Source::constant(cards[k].1)));
    }
    let reduce = |out: CardSortOut| -> Wire {
        if n == 0 {
            Wire::constant(0.0)
        } else {
            Source::vector(
                VecOp::Reduce {
                    op: Reduction::CardSort { out },
                    n: byte(2 * n),
                },
                graded.clone(),
            )
            .into()
        }
    };
    let current: Vec<Wire> = (0..n)
        .map(|k| Source::computed(OpSpec::Mul, vec![pile_ports[k], active[k]]).into())
        .collect();
    let submitted: Vec<Wire> = (0..n).map(|_| Source::given(0.0).into()).collect();
    wiring.set_sequence(
        "premiseOrder",
        order.iter().copied().map(Wire::own).collect(),
    );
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
                "<cardSort handGraded> must be a literal: it decides how the card sort is scored"
                    .into(),
            ));
        }
    };
    let text = |ctx: &mut PlanCtx<'_, '_>, t: &str| -> Wire {
        let id = ctx.intern(t);
        Source::Leaf(Leaf::GivenText(Some(id))).into()
    };
    // The cards to check after a Check Work: in a pile, and would have
    // to move.
    let show = attrs.showItemFeedback && !hand_graded;
    let check: Vec<Port> = if show {
        (0..n)
            .map(|k| {
                let flag = reduce(CardSortOut::ToMove { card: byte(k) });
                wiring.hidden_wire(flag)
            })
            .collect()
    } else {
        Vec::new()
    };
    let empty = wiring.hidden(Source::constant(0.0));
    let correctness = ctx.correctness(
        (attrs.showCorrectness, attrs.colorCorrectness),
        (at.showCorrectness, at.colorCorrectnessWritten),
    );
    let (item_feedback, num_item_feedback) = item_feedback(
        &mut wiring,
        ItemFeedbackOf {
            shows: correctness.show.clone(),
            show,
            check,
            order: shuffled.then_some(order.as_slice()),
            empty,
            num_submissions: at.numSubmissions,
            just_submitted: at.justSubmitted,
        },
    );
    let bool_wire = |b: bool| Wire::constant(if b { 1.0 } else { 0.0 });
    let closed = closed_after(
        &mut wiring,
        "cardSort",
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
        numResponses: Wire::constant(0.0),
        responseOrder: Wire::absent(),
        activeCards: active_mask,
        shuffleOrder: bool_wire(attrs.shuffleOrder),
        matchPartial: bool_wire(attrs.matchPartial),
        showItemFeedback: bool_wire(attrs.showItemFeedback),
        showNumPiles: bool_wire(attrs.showNumPiles),
        numKeyPiles: reduce(CardSortOut::KeyPiles),
        numPilesMade: reduce(CardSortOut::PilesMade),
        itemFeedback: item_feedback,
        numItemFeedback: num_item_feedback,
        premisesLabel: text(ctx, attrs.poolLabel.as_deref().unwrap_or("Cards")),
        responsesLabel: text(ctx, attrs.pilesLabel.as_deref().unwrap_or("Piles")),
        creditAchievedIfSubmit: reduce(CardSortOut::Credit {
            partial: attrs.matchPartial,
        }),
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

/// The named sequences, by place.
const MATCH_STATE: usize = 1;
const CURRENT_RESPONSES: usize = 2;
const SUBMITTED_RESPONSES: usize = 3;

/// Each card's pile, 0 for one that is no pile number (from 1 to the
/// number of cards).
fn piles(view: &ActionView<'_>) -> Vec<usize> {
    let state = view.sequence(MATCH_STATE);
    let n = state.len();
    state
        .iter()
        .map(|&x| {
            if x.fract() == 0.0 && x >= 1.0 && x <= n as f64 {
                x as usize
            } else {
                0
            }
        })
        .collect()
}

/// Whether each card takes part.
fn active(view: &ActionView<'_>) -> Vec<bool> {
    let n = view.value(Props::AT.numPremises) as usize;
    let mask = view.value(Props::AT.activeCards);
    let mask = if mask.is_finite() && mask >= 0.0 {
        mask as u64
    } else {
        0
    };
    (0..n).map(|k| k < 64 && mask & (1 << k) != 0).collect()
}

/// Card `x` (from 1, in the order written), from 0, when it takes part.
fn active_card(view: &ActionView<'_>, x: Option<&f64>) -> Option<usize> {
    let active = active(view);
    let x = *x?;
    (x.fract() == 0.0 && x >= 1.0 && x <= active.len() as f64)
        .then(|| x as usize - 1)
        .filter(|&k| active[k])
}

/// The smallest pile number no card uses, hidden or not, leaving out the
/// cards `ignore`.
fn smallest_free_pile(piles: &[usize], ignore: &[usize]) -> usize {
    (1..)
        .find(|p| {
            !piles
                .iter()
                .enumerate()
                .any(|(k, q)| q == p && !ignore.contains(&k))
        })
        .unwrap_or(1)
}

/// `setMatch(card, pile, matched)`: put card `card` (by its place
/// written, from 1) in pile `pile` (`matched` 1, the default), a pile
/// some other card taking part is in, or a new one (`pile` 0, which takes
/// the smallest number no card uses; nothing for a card already alone in
/// its pile); or back in the pool (`matched` 0). A renderer names a card
/// by its place shown, which the bridge reads back through
/// `premiseOrder`. Nothing for a card out of range or hidden, a disabled
/// card sort, or a request that changes nothing.
fn set_match(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    if view.disabled() {
        return Vec::new();
    }
    let Some(card) = active_card(view, args.first()) else {
        return Vec::new();
    };
    let piles = piles(view);
    let active = active(view);
    let shared = |pile: usize| {
        piles
            .iter()
            .enumerate()
            .any(|(k, &q)| q == pile && k != card && active[k])
    };
    let current = piles[card];
    let matched = args.get(2).is_none_or(|&x| x != 0.0);
    let Some(&pile) = args.get(1) else {
        return Vec::new();
    };
    let next = if !matched {
        0
    } else if pile == 0.0 {
        if current > 0 && !shared(current) {
            return Vec::new();
        }
        smallest_free_pile(&piles, &[card])
    } else if pile.fract() == 0.0 && pile >= 1.0 && shared(pile as usize) {
        pile as usize
    } else {
        return Vec::new();
    };
    if next == current {
        return Vec::new();
    }
    vec![view.request_sequence(MATCH_STATE, card, next as f64)]
}

/// `setMatchWith(card, onto)`: card `card` dropped on card `onto` (each
/// by its place written, from 1): into `onto`'s pile, or, when `onto` is
/// in the pool, a new pile of the two, in one step.
fn set_match_with(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    if view.disabled() {
        return Vec::new();
    }
    let (Some(card), Some(onto)) = (
        active_card(view, args.first()),
        active_card(view, args.get(1)),
    ) else {
        return Vec::new();
    };
    if card == onto {
        return Vec::new();
    }
    let piles = piles(view);
    let mut requests = Vec::new();
    let mut pile = piles[onto];
    if pile == 0 {
        pile = smallest_free_pile(&piles, &[card, onto]);
        requests.push(view.request_sequence(MATCH_STATE, onto, pile as f64));
    } else if piles[card] == pile {
        return Vec::new();
    }
    requests.push(view.request_sequence(MATCH_STATE, card, pile as f64));
    requests
}

/// `clearMatches`: every card back in the pool.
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
/// credit the piles earn (0 when hand graded) and records them, counting
/// the submission, and the incorrect ones, as the current core.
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

#[cfg(all(test, feature = "testing"))]
#[path = "card_sort.spec.rs"]
mod spec;
