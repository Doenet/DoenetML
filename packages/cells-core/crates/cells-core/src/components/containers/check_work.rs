//! Section-wide check work (ADR 0097): a container with
//! `sectionWideCheckWork` (a section, the document, a `<p>`, `<div>`,
//! `<span>`, `<ol>`, `<ul>` or `<li>`) shows one button that submits every
//! answer under it (`submitAllAnswers`) and counts its submissions, and the
//! answers under it delegate their check work to it. Here: what each such
//! container plans alike, its action, and the paragraphs, blocks and lists
//! that hold it, which are scored containers as a section is.

use crate::compile::api::*;
use crate::components::define::*;
use crate::components::prop::answer;
use crate::components::{AggOp, Aggregate, Collection, ListItemRole};
use crate::document::ActionView;
use crate::error::Result;
use crate::program::{OpSpec, VecOp};
use crate::tick::Request;

/// The ports of a container's check-work props.
pub(crate) struct Ports {
    pub(crate) section_wide: Port,
    pub(crate) num_submissions: Port,
    pub(crate) max_num_attempts: Port,
    pub(crate) suppress: Port,
    pub(crate) show_correctness: Port,
}

/// A container's check-work wires.
pub(crate) struct Wired {
    pub(crate) section_wide: Wire,
    pub(crate) num_submissions: Wire,
    pub(crate) max_num_attempts: Wire,
    pub(crate) num_attempts_left: Wire,
    pub(crate) suppress: Wire,
    pub(crate) create_button: Wire,
    pub(crate) credit_for_check_work: Wire,
    /// Whether its button says how a submission did
    /// (answer.show-correctness, #5846), and its heading's color how far it
    /// is: its `showCorrectness`, kept for the page only where it may have a
    /// button or, for a heading ([`Wired::heading`]), may be off.
    pub(crate) draws_correctness: Wire,
    /// `sectionWideCheckWork` when written as a literal (absent is false);
    /// None for a reference.
    pub(crate) literal: Option<bool>,
}

impl Wired {
    /// These, of a container with a heading, which its credit colors only
    /// where correctness is shown: `show` is its `showCorrectness`, at `at`.
    pub(crate) fn heading(mut self, show: &Source, at: Port) -> Self {
        let on = matches!(show, Source::Leaf(Leaf::Const(v)) if *v != 0.0);
        if self.literal == Some(false) && !on {
            self.draws_correctness = Wire::own(at);
        }
        self
    }
}

/// A `maxNumAttempts` a write may change (#3678): a literal, or, not
/// written, no limit, held in a hidden given that saved state names by
/// the attribute, read rounded as the current core's `Math.round`, so a
/// write is stored rounded. One written as a reference is its referent.
pub(crate) fn stored_max(wiring: &mut ElemWiring, max: Option<Source>) -> Source {
    let v = match max {
        Some(Source::Leaf(Leaf::Given(v, _))) => v,
        None => f64::INFINITY,
        Some(other) => return other,
    };
    let id = GivenId::Attr(Attr::declared("maxNumAttempts", u8::MAX), 0);
    let given = wiring.hidden_wire(Wire::given(id, v));
    Source::computed(OpSpec::Round, vec![given])
}

/// A `maxNumAttempts`, the author's (`max`, None when not written), under
/// the host's cap (`HostSettings::max_num_attempts`, #2498): the smaller of
/// the two, so a cap only lowers a limit. The cap alone when the author
/// wrote none, or wrote no number.
pub(crate) fn capped_max(
    wiring: &mut ElemWiring,
    max: Option<Source>,
    cap: Option<f64>,
) -> Option<Source> {
    match (max, cap) {
        (max, None) => max,
        (None, Some(cap)) => Some(Source::constant(cap)),
        (Some(max), Some(cap)) => {
            let max = wiring.hidden(max);
            let number = wiring.hidden(Source::op(
                OpSpec::NanTo,
                vec![Arg::Own(max), Arg::Const(cap)],
            ));
            Some(Source::computed_k(OpSpec::Min, number, cap))
        }
    }
}

/// What a container plans of its check work, from its
/// `sectionWideCheckWork` and `maxNumAttempts` as given: the nearest
/// enclosing container that may hold check work is the one it is under
/// (ADR 0097). Under one that suppresses its answers' buttons it makes no
/// button of its own, suppresses its answers' too, and its attempts left
/// are that one's; else it makes the button when it has check work, and
/// its attempts left are its `maxNumAttempts` less its submissions. A
/// container with neither `sectionWideCheckWork` nor `maxNumAttempts`
/// written counts no submission, and its attempts left are the enclosing
/// one's: it holds no check work, and passes on what it is under.
pub(crate) fn plan(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    ports: Ports,
    section_wide: Option<Source>,
    max_num_attempts: Option<Source>,
) -> Wired {
    let literal = match &section_wide {
        None => Some(false),
        Some(Source::Leaf(Leaf::Given(v, _))) => Some(*v != 0.0),
        Some(_) => None,
    };
    let num_submissions = if section_wide.is_some() || max_num_attempts.is_some() {
        Wire::from(Source::given(0.0))
    } else {
        Wire::constant(0.0)
    };
    let given_max = max_num_attempts.is_some();
    // With check work of its own, a write to its limit is stored, where
    // the document may write one (#3678).
    let max_num_attempts = if (section_wide.is_some() || given_max) && ctx.attempts_may_be_written()
    {
        Some(stored_max(wiring, max_num_attempts))
    } else {
        max_num_attempts
    };
    // The host's cap holds where the container has section-wide check
    // work; any other keeps its limit (#2498).
    let max_num_attempts = match (literal, ctx.host_attempts_cap()) {
        (_, None) | (Some(false), _) => max_num_attempts,
        (Some(true), cap) => capped_max(wiring, max_num_attempts, cap),
        (None, cap) => {
            let own = max_num_attempts.unwrap_or(Source::constant(f64::INFINITY));
            let own = wiring.hidden(own);
            let capped = capped_max(wiring, Some(Source::own(own)), cap).expect("a cap is given");
            let capped = wiring.hidden(capped);
            let pick = wiring.hidden(Source::computed_k(OpSpec::Add, ports.section_wide, 1.0));
            Some(Source::vector(
                VecOp::Choose { n: 2 },
                vec![pick, own, capped],
            ))
        }
    };
    let max = match max_num_attempts {
        Some(m) => Wire::from(m),
        None => Wire::constant(f64::INFINITY),
    };
    let section_wide_wire = match (literal, section_wide) {
        (Some(on), _) => Wire::constant(f64::from(on)),
        (None, Some(s)) => Wire::from(s),
        (None, None) => unreachable!("a reference is given"),
    };
    let under = ctx
        .check_work_ancestor("suppressAnswerSubmitButtons")
        .map(|s| wiring.hidden(s));
    let left = ctx
        .check_work_ancestor("numAttemptsLeft")
        .map(|s| wiring.hidden(s));
    // The credit its button reports, which the build makes.
    let credit_for_check_work = Wire::from(Source::aggregate(Aggregate {
        op: AggOp::CheckWorkCredit {
            suppress: ports.suppress.index() as u8,
        },
        over: Collection::ScoredItems,
    }));
    // A container with no check work of its own passes its ancestor's on;
    // with none above it (the document), its button reports nothing.
    if literal == Some(false) && !given_max {
        let credit_for_check_work = if under.is_none() {
            Wire::absent()
        } else {
            credit_for_check_work
        };
        return Wired {
            section_wide: section_wide_wire,
            num_submissions,
            max_num_attempts: max,
            num_attempts_left: left.map_or(Wire::constant(f64::INFINITY), Wire::own),
            suppress: under.map_or(Wire::constant(0.0), Wire::own),
            create_button: Wire::constant(0.0),
            credit_for_check_work,
            draws_correctness: Wire::absent(),
            literal,
        };
    }
    let less = wiring.hidden(Source::computed(
        OpSpec::Sub,
        vec![ports.max_num_attempts, ports.num_submissions],
    ));
    let own = Source::computed_k(OpSpec::Max, less, 0.0);
    let num_attempts_left = match (under, left) {
        (Some(under), Some(left)) => {
            let own = wiring.hidden(own);
            let pick = wiring.hidden(Source::computed_k(OpSpec::Add, under, 1.0));
            Wire::from(Source::vector(
                VecOp::Choose { n: 2 },
                vec![pick, own, left],
            ))
        }
        _ => Wire::from(own),
    };
    let (suppress, create_button) = match (literal, under) {
        (Some(true), Some(under)) => (
            Wire::constant(1.0),
            Wire::from(Source::computed(OpSpec::Not, vec![under])),
        ),
        (Some(true), None) => (Wire::constant(1.0), Wire::constant(1.0)),
        (Some(false), Some(under)) => (Wire::own(under), Wire::constant(0.0)),
        (Some(false), None) => (Wire::constant(0.0), Wire::constant(0.0)),
        (None, Some(under)) => (
            Wire::from(Source::computed(
                OpSpec::Max,
                vec![under, ports.section_wide],
            )),
            Wire::from(Source::computed(
                OpSpec::Lt,
                vec![under, ports.section_wide],
            )),
        ),
        (None, None) => (Wire::own(ports.section_wide), Wire::own(ports.section_wide)),
    };
    Wired {
        section_wide: section_wide_wire,
        num_submissions,
        max_num_attempts: max,
        num_attempts_left,
        suppress,
        create_button,
        credit_for_check_work,
        draws_correctness: if literal == Some(false) {
            Wire::absent()
        } else {
            Wire::own(ports.show_correctness)
        },
        literal,
    }
}

/// Whether a container aggregates the scores under it: its
/// `aggregateScores` as written, else `by_default`, or its section-wide
/// check work, which is at port `section_wide` where `wide`, its literal,
/// is none (#3010).
pub(crate) fn aggregates(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    aggregate_scores: Option<Source>,
    by_default: bool,
    wide: Option<bool>,
    section_wide: Port,
) -> Aggregating {
    let own = match aggregate_scores {
        None => Ok(by_default),
        Some(Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v))) => Ok(v != 0.0),
        Some(live) => Err(live),
    };
    match (own, wide) {
        (Ok(true), _) | (_, Some(true)) => Aggregating::Fixed(true),
        (Ok(false), Some(false)) => {
            warn_unused_weight(ctx);
            Aggregating::Fixed(false)
        }
        (own, wide) => {
            let own = own.err();
            if let (Some(own), Some(_)) = (&own, wide) {
                ctx.weight_unused_while_zero(own);
            }
            let own = own.map(|own| wiring.hidden(own));
            let on = match (own, wide) {
                (Some(own), Some(_)) => own,
                (Some(own), None) => {
                    wiring.hidden(Source::computed(OpSpec::Max, vec![own, section_wide]))
                }
                (None, _) => section_wide,
            };
            // Off while it gives nothing, so no credit is `NaN`.
            Aggregating::While(Source::computed_k(OpSpec::NanTo, on, 0.0))
        }
    }
}

/// Whether a container aggregates scores, and the flag that says so.
pub(crate) enum Aggregating {
    /// Decided by the DoenetML.
    Fixed(bool),
    /// While a value is on.
    While(Source),
}

impl Aggregating {
    /// The container's `aggregateScores` and `weightWritten`, its flag at
    /// port `flag`: the weight it carries, 1 when it writes none, and none
    /// while it does not aggregate (ANSWERS-1.5).
    pub(crate) fn wires(
        self,
        wiring: &mut ElemWiring,
        flag: Port,
        weight: Option<Source>,
    ) -> (Wire, Wire) {
        // Written or not, a value an action may set.
        let weight = wiring.held_weight(weight.unwrap_or(Source::given(1.0)));
        match self {
            Aggregating::Fixed(false) => (Wire::constant(0.0), Wire::constant(0.0)),
            Aggregating::Fixed(true) => (Wire::constant(1.0), weight.into()),
            Aggregating::While(on) => {
                // The weight while on, else 0: what sets it leaves the flag.
                let off = wiring.hidden(Source::constant(2.0));
                let pick = wiring.hidden(Source::computed(OpSpec::Sub, vec![off, flag]));
                let weight = wiring.hidden(weight);
                let none = wiring.hidden(Source::constant(0.0));
                let carried = Source::vector(VecOp::Choose { n: 2 }, vec![pick, weight, none]);
                (on.into(), carried.into())
            }
        }
    }
}

/// What `doenet-w0254` says.
pub(crate) const UNUSED_WEIGHT: &str = "This `weight` is ignored: the answers inside count individually, because scores are not aggregated here. To count them together as one part with this weight, add `aggregateScores`, or use a `<problem>`, which aggregates by default.";

/// A `weight` the container writes while it does not aggregate scores is
/// ignored: a warning at it (`doenet-w0254`), as the current core's.
fn warn_unused_weight(ctx: &mut PlanCtx<'_, '_>) {
    if ctx.written_attr_nodes("weight").is_some() {
        ctx.warn("doenet-w0254", UNUSED_WEIGHT);
    }
}

/// `submitAllAnswers` of a container whose `numAttemptsLeft` and
/// `numSubmissions` are at `left` and `count`: with an attempt left, each
/// answer under it (nested containers' too) that was not just submitted
/// submits, and the submission is counted, in one tick (ADR 0042). An
/// answer and an extend of it in the container are one answer, which
/// submits once (REFERENCES-1.9, #5154).
pub(crate) fn submit_all(view: &ActionView<'_>, left: usize, count: usize) -> Vec<Request> {
    if view.value(left) < 1.0 {
        return Vec::new();
    }
    let mut requests = Vec::new();
    let answers = view.descendants_acting("submitAnswer");
    // Its `justSubmitted`, where its type scores it: an answer's, a
    // pretzel's; the cell an extend shares with its source.
    let just = |a: crate::CompIdx| match view.type_of(a).scored() {
        Some(crate::components::Scored::Item { just_submitted, .. }) => just_submitted,
        _ => answer::Props::AT.justSubmitted,
    };
    let state = |a: crate::CompIdx| view.cell_of(a, just(a));
    // Of those sharing one state, the one that submits: the source, which
    // a host knows the answer by (its number and its name), when it is
    // among them; else the first.
    let submits = |a: crate::CompIdx| {
        let mine = state(a);
        let sharing = || answers.iter().copied().filter(|&b| state(b) == mine);
        match sharing().find(|&b| view.referent_of(b).is_none()) {
            Some(source) => source == a,
            None => sharing().next() == Some(a),
        }
    };
    for &a in &answers {
        if view.value_of(a, just(a)) == 1.0 || !submits(a) {
            continue;
        }
        requests.extend(view.act(a, "submitAnswer"));
    }
    requests.push(view.request(count, view.value(count) + 1.0));
    requests
}

/// The attributes a renderer reads of a container with check work: how it
/// colors its answers' inputs, and its button's labels.
const PRESENTATION: [&str; 3] = [
    "colorAnswersSeparately",
    "submitLabel",
    "submitLabelNoCorrectness",
];

/// What a sectioning component that is no section (an `<aside>`, a
/// `<proof>`) plans of its scoring and check work, as a scored container
/// does: its check work's wires, its correctness flags, and whether it
/// aggregates scores (off unless written, or with section-wide check
/// work), with the weight it writes. Its props are those of
/// `scored_container!`'s, by the same names.
macro_rules! sectioning_scoring {
    ($ctx:expr, $wiring:expr, $attrs:expr, $at:expr) => {{
        use $crate::components::containers::check_work as cw;
        let w = cw::plan(
            $ctx,
            $wiring,
            cw::Ports {
                section_wide: $at.sectionWideCheckWork,
                num_submissions: $at.numSubmissions,
                max_num_attempts: $at.maxNumAttempts,
                suppress: $at.suppressAnswerSubmitButtons,
                show_correctness: $at.showCorrectness,
            },
            $attrs.sectionWideCheckWork.clone(),
            $attrs.maxNumAttempts.clone(),
        );
        let correctness = $ctx.correctness(
            (
                $attrs.showCorrectness.clone(),
                $attrs.colorCorrectness.clone(),
            ),
            ($at.showCorrectness, $at.colorCorrectnessWritten),
        );
        let w = w.heading(&correctness.show, $at.showCorrectness);
        let aggregating = cw::aggregates(
            $ctx,
            $wiring,
            $attrs.aggregateScores.clone(),
            false,
            w.literal,
            $at.sectionWideCheckWork,
        );
        let (aggregate, weight_written) =
            aggregating.wires($wiring, $at.aggregateScores, $attrs.weight.clone());
        (w, correctness, aggregate, weight_written)
    }};
}
pub(crate) use sectioning_scoring;

/// The bullets a `<ul>`'s `marker` names, in the order lists nest.
pub(crate) const BULLETS: [&str; 3] = ["disc", "circle", "square"];

/// A bulleted list's `marker` that names no bullet is an error at it, and
/// the list keeps its level's (`ul.marker`, ATTRIBUTES-1.1).
fn check_marker(ctx: &mut PlanCtx<'_, '_>) {
    if ctx.component_type().tag() == "ul"
        && let Some(text) = ctx.written_attr_text("marker")
        && !text.trim().is_empty()
        && !BULLETS.iter().any(|b| text.trim().eq_ignore_ascii_case(b))
    {
        ctx.error_not_boxing(&crate::Error::BadKeyword {
            attr: "marker".into(),
            text: text.trim().into(),
            allowed: BULLETS.join(", "),
        });
    }
}

/// A paragraph, block or list's own: its scoring and check work.
macro_rules! scored_container {
    ($(#[$doc:meta])* $module:ident: { $($rows:tt)* } $({ $($props:tt)* })? $(text: $text:ident)?) => {
        pub(crate) mod $module {
            use super::*;

            component! {
                $(#[$doc])*
                tags { $($rows)* }
                flags: [container, gathered_whole],
                scored: Aggregates(weight, aggregateScores),
                props {
                    // As a section's, when it aggregates scores (ADR 0097).
                    creditAchieved: aggregate(Credit, ScoredItems) { score },
                    percentCreditAchieved: aggregate(PercentCredit, ScoredItems),
                    creditAchievedForProgress: aggregate(ProgressCredit, ScoredItems),
                    // The digits its credit shows where it is referenced,
                    // as a section's (ADR 0124, `credit_digits`).
                    displayDigitsForCreditAchieved: echo("3"),
                    // The weight it carries, as a section's (#3703).
                    weight: aggregate(CarriedWeight, ScoredItems),
                    weightWritten: by_planner { private },
                    aggregateScores: by_planner { boolean },
                    sectionWideCheckWork: by_planner { boolean },
                    numSubmissions: by_planner { written_by_action, read_by_action, rendered },
                    maxNumAttempts: by_planner,
                    numAttemptsLeft: by_planner { read_by_action, rendered },
                    suppressAnswerSubmitButtons: by_planner { rendered, boolean },
                    createSubmitAllButton: by_planner { rendered, boolean },
                    justSubmitted: aggregate(JustSubmitted, ScoredItems) { rendered, boolean },
                    creditAchievedForCheckWork: by_planner { rendered },
                    // Whether the answers in it show correctness and color
                    // their inputs (answer.show-correctness,
                    // answer.color-correctness): its own, else its
                    // container's (INHERITANCE-1.5).
                    showCorrectness: by_planner { boolean },
                    drawsCorrectness: by_planner { private, rendered, boolean },
                    colorCorrectness: by_planner { boolean },
                    colorCorrectnessWritten: by_planner { private, boolean },
                    // What its check-work button says (answer.submit-label).
                    submitLabel: by_planner { text, derived },
                    $($($props)*)?
                }
                presentation {
                    colorAnswersSeparately,
                    submitLabel,
                    submitLabelNoCorrectness,
                }
                attributes {
                    weight: Value,
                    aggregateScores: OptFlag,
                    // The digits its credit shows where a reference reads it.
                    displayDigitsForCreditAchieved: Written,
                    sectionWideCheckWork: OptFlag,
                    maxNumAttempts: Value,
                    // Read by the answers in it (`nearest_attr`, #3221).
                    disableAfterCorrect: LiteralFlag,
                    showCorrectness: OptFlag,
                    colorCorrectness: OptFlag,
                }
                actions { submitAllAnswers: submit_all }
                planner: Plan(plan),
            }

            fn submit_all(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
                super::submit_all(view, Props::AT.numAttemptsLeft, Props::AT.numSubmissions)
            }

            /// Its scoring and check work: it aggregates scores with
            /// `aggregateScores` or `sectionWideCheckWork`.
            fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
                let attrs = Attrs::of(ctx.record());
                let at = Props::PORTS;
                let mut wiring = ElemWiring::of(ctx.component_type());
                super::check_marker(ctx);
                let w = super::plan(
                    ctx,
                    &mut wiring,
                    Ports {
                        section_wide: at.sectionWideCheckWork,
                        num_submissions: at.numSubmissions,
                        max_num_attempts: at.maxNumAttempts,
                        suppress: at.suppressAnswerSubmitButtons,
                        show_correctness: at.showCorrectness,
                    },
                    attrs.sectionWideCheckWork,
                    attrs.maxNumAttempts,
                );
                let correctness = ctx.correctness(
                    (attrs.showCorrectness, attrs.colorCorrectness),
                    (at.showCorrectness, at.colorCorrectnessWritten),
                );
                let aggregating = aggregates(
                    ctx,
                    &mut wiring,
                    attrs.aggregateScores,
                    false,
                    w.literal,
                    at.sectionWideCheckWork,
                );
                let (aggregate, weight_written) =
                    aggregating.wires(&mut wiring, at.aggregateScores, attrs.weight);
                $(let text = super::$text(ctx, &mut wiring)?;)?
let submit_label = crate::components::containers::section::submit_label_if_read(ctx, &mut wiring);
                wiring.set_planned(Planned {
                    $(text: { let _ = stringify!($text); text },)?
                    weightWritten: weight_written,
                    aggregateScores: aggregate,
                    showCorrectness: correctness.show.into(),
                    colorCorrectness: correctness.color.into(),
                    colorCorrectnessWritten: correctness.color_written.into(),
                    submitLabel: submit_label,
                    sectionWideCheckWork: w.section_wide,
                    numSubmissions: w.num_submissions,
                    maxNumAttempts: w.max_num_attempts,
                    numAttemptsLeft: w.num_attempts_left,
                    suppressAnswerSubmitButtons: w.suppress,
                    createSubmitAllButton: w.create_button,
                    creditAchievedForCheckWork: w.credit_for_check_work,
                    drawsCorrectness: w.draws_correctness,
                });
                Ok(wiring)
            }
        }
    };
}

scored_container! {
    /// `<p>`: a rendered container; `hide` is planned as a display setting
    /// is (ADR 0071). It holds the credit of what is in it, and a
    /// section-wide check work, as a section does (ADR 0097).
    p: {
        /// `<p>`, in its line of a list item (ADR 0084).
        "p" => .list_item(ListItemRole::Baseline),
        /// `<cascadeMessage>`: a `<p>` a cascade shows for a gap between
        /// its steps (`cascade.rs`).
        "cascadeMessage",
    } {
        hide: display,
        // Its content's text, as it shows (#3837).
        text: by_planner { text, derived },
    } text: rendered_text
}

/// What a renderer reads of a list: its marker, its level (which marker
/// it takes without one, #3350), and its check work's.
const LIST_PRESENTATION: [&str; 5] = [
    "marker",
    "level",
    PRESENTATION[0],
    PRESENTATION[1],
    PRESENTATION[2],
];

scored_container! {
    /// A block, inline container or list that may hold section-wide check
    /// work (ADR 0097). Its `hide` is planned as a `<p>`'s.
    block: {
        /// `<div>`: a block with no look of its own. The divisions inside
        /// it are numbered among the divisions around it, as the current
        /// core's `<div>` passes their sequence through (ADR 0054); a list
        /// item's lead is in it.
        "div" => .list_item(ListItemRole::Wrapper).passes_divisions(),
        /// `<span>`: an inline container with no look of its own.
        "span",
        /// `<ul>`: the marker the renderer draws.
        "ul" => .presentation(&LIST_PRESENTATION),
        /// `<ol>`: an `<ul>` whose items are numbered, which is the
        /// renderer's.
        "ol" => .presentation(&LIST_PRESENTATION),
        /// `<introduction>`: the opening block of a division, a `<div>`
        /// as the current core's is: a section inside it is numbered
        /// among the sections around it (ADR 0054).
        "introduction" => .passes_divisions(),
        /// `<conclusion>`: the closing block of a division, a `<div>`.
        "conclusion" => .passes_divisions(),
        /// `<statement>`: the statement of a problem or a theorem, a
        /// `<div>`.
        "statement" => .passes_divisions(),
    } {
        hide: display,
    }
}

scored_container! {
    /// `<li>`: an item of its list (ADR 0084), which may hold section-wide
    /// check work (ADR 0097). Its `hide` is planned as a `<p>`'s.
    list_item: {
        /// `<li>`: an item of its list (ADR 0084).
        "li" => .list_item(ListItemRole::Item),
    } {
        hide: display,
        // Its content's text, as it shows (#3837).
        text: by_planner { text, derived },
    } text: rendered_text
}

/// A `<p>`'s or an `<li>`'s `text`: its content as it shows in text
/// (#3837), absent where only a build knows it (a choice or an input
/// among its content, a `hide` that is a reference), with a warning where
/// a reference's path names it (`$p.text`, a sort by `text`).
fn rendered_text(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring) -> Result<Wire> {
    // Not read: not made (ADR 0127), nor warned about.
    if !ctx.reads_prop("text") {
        return Ok(Wire::absent());
    }
    if let Some(text) = ctx.rendered_text(wiring)? {
        return Ok(Wire::from(text));
    }
    // Planned for what the document's tags imply alone (a `<text>` of a
    // reference beside a display setting): nothing names it, so nothing
    // reads what is missing. Nor does anything read one no name leads to.
    if !crate::compile::name_in_path("text") || !ctx.can_be_named() {
        return Ok(Wire::absent());
    }
    let tag = ctx.component_type().tag();
    ctx.warn(
        "cells-unsupported",
        &format!(
            "this <{tag}>'s text is not known: its content holds what only the document's build shows (a choice, an input, a list, or a hide that is a reference)"
        ),
    );
    Ok(Wire::absent())
}

#[cfg(all(test, feature = "testing"))]
#[path = "check_work.spec.rs"]
mod spec;

#[cfg(all(test, feature = "testing"))]
#[path = "p.spec.rs"]
mod p_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "unordered_list.spec.rs"]
mod unordered_list_spec;

#[cfg(all(test, feature = "testing"))]
#[path = "list_item.spec.rs"]
mod list_item_spec;
