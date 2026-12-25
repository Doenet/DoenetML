//! `<aside>`: a collapsible block, numbered among the divisions around it
//! as the current core numbers it ("Aside 2"; `Sectioning.js`, an aside is a
//! division numbered with its siblings).

use super::section::join_with;
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;
use crate::program::texts::Sep;

component! {
    /// `<aside>`: a collapsible block whose `<title>` is the summary,
    /// numbered among its sibling sections, whatever their tag, as a
    /// section is (`number`, an aggregate). The renderer reads
    /// `startOpen`; the parser, `postponeRendering`.
    tags: ["aside"],
    flags: [container, style_scope, collapsible],
    list_item: Section,
    scored: Aggregates(weight, aggregateScores),
    numbered: Titled(includeParentNumber, label, title_word),
    props {
        number: aggregate(Count, SectionsThrough) { rendered },
        // Its own place among its siblings, `number`, as a section's.
        ownNumber: computed(OpSpec::Copy, [number]),
        includeParentNumber: by_planner { rendered },
        // Its full number shown, after its parent's under
        // `includeParentNumber`, as a section's.
        sectionNumber: by_planner { text },
        label: by_planner,
        // Collapsible and closed unless it says otherwise (ADR 0084).
        collapsible: by_planner { rendered },
        openState: by_planner { interactive, rendered },
        notCollapsible: computed(OpSpec::Not, [collapsible]),
        open: computed(OpSpec::Max, [notCollapsible, openState]),
        // Attributes read back as the current core shows them (ADR 0124).
        displayDigitsForCreditAchieved: echo("3"),
        includeAutoName: echo("false"),
        includeAutoNumber: echo("false"),
        noAutoTitle: echo("false"),
        includeAutoNameIfNoTitle: echo("true"),
        includeAutoNumberIfNoTitle: echo("true"),
        asList: echo("false"),
        // As written, else its cascade's `boxAll` (the planner's).
        boxed: echo("false"),
        // Its last `<title>` child's text, else "Aside" and its number,
        // as the current core's default title (CORE-REQUESTS 106).
        title: by_planner { text, derived },
        // Its scoring and check work, as a `<div>`'s (`check_work.rs`):
        // it aggregates scores only when told to (ADR 0097).
        creditAchieved: aggregate(Credit, ScoredItems) { score },
        percentCreditAchieved: aggregate(PercentCredit, ScoredItems),
        creditAchievedForProgress: aggregate(ProgressCredit, ScoredItems) { rendered },
        weight: aggregate(CarriedWeight, ScoredItems),
        weightWritten: by_planner { private },
        aggregateScores: by_planner { boolean, rendered },
        sectionWideCheckWork: by_planner { boolean },
        numSubmissions: by_planner { written_by_action, read_by_action, rendered },
        maxNumAttempts: by_planner,
        numAttemptsLeft: by_planner { read_by_action, rendered },
        suppressAnswerSubmitButtons: by_planner { rendered, boolean },
        createSubmitAllButton: by_planner { rendered, boolean },
        justSubmitted: aggregate(JustSubmitted, ScoredItems) { rendered, boolean },
        creditAchievedForCheckWork: by_planner { rendered },
        showCorrectness: by_planner { boolean },
        colorCorrectness: by_planner { boolean },
        colorCorrectnessWritten: by_planner { private, boolean },
        // What its check-work button says (answer.submit-label).
        submitLabel: by_planner { text, derived },
        // Whether its heading bar shows its credit rather than its
        // progress: its own, else the nearest section's around it.
        completedColorRequiresCredit: by_planner { boolean, derived },
    }
    presentation {
        postponeRendering,
        // Whether its heading bar shows its credit rather than its progress.
        completedColorRequiresCredit,
        colorAnswersSeparately,
        submitLabel,
        submitLabelNoCorrectness,
    }
    attributes {
        // Its heading's depth, as written (aside.depth); the view reads it.
        level: Text,
        // The digits its credit shows where a reference reads it.
        displayDigitsForCreditAchieved: Text,
        includeParentNumber: LiteralFlag,
        // Which words its untitled heading shows (ADR 0058), as a
        // section's: the view composes the heading from them too.
        includeAutoName: LiteralFlag,
        includeAutoNumber: LiteralFlag,
        includeAutoNameIfNoTitle: LiteralFlag,
        includeAutoNumberIfNoTitle: LiteralFlag,
        noAutoTitle: LiteralFlag,
        collapsible: Flag(true),
        startOpen: Flag(false),
        // Off unless written: the sections inside it are no list's items
        // (a literal on is refused, the planner's).
        asList: LiteralFlag,
        weight: Value,
        aggregateScores: LiteralFlag,
        sectionWideCheckWork: OptFlag,
        maxNumAttempts: Value,
        // Read by the answers in it (`passed_disable_after_correct`).
        disableAfterCorrect: LiteralFlag,
        showCorrectness: OptFlag,
        colorCorrectness: OptFlag,
    }
    actions { submitAllAnswers: submit_all }
    planner: Plan(plan),
}

fn submit_all(view: &crate::document::ActionView<'_>, _args: &[f64]) -> Vec<crate::tick::Request> {
    super::check_work::submit_all(view, Props::AT.numAttemptsLeft, Props::AT.numSubmissions)
}

/// The word an aside's title shows.
fn title_word(_label: usize) -> &'static str {
    "Aside"
}

/// An aside's `includeParentNumber`, a literal (off unless given), and its
/// `label`, which has one word.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let include = match attrs.includeParentNumber {
        None => 0.0,
        Some(Some(on)) => f64::from(on),
        Some(None) => {
            return Err(crate::error::Error::Unsupported(
                "'includeParentNumber' on an <aside> must be a literal: it decides how it is numbered"
                    .into(),
            ));
        }
    };
    super::section::refuse_as_list(attrs.asList, "aside")?;
    let mut wiring = ElemWiring::of(ComponentType::Aside);
    if let Some(boxed) = super::section::unwritten_boxed(ctx, "aside", false)? {
        wiring.replace(Props::PORTS.boxed, Source::constant(boxed));
    }
    let words = [
        attrs.includeAutoName,
        attrs.includeAutoNumber,
        attrs.includeAutoNameIfNoTitle,
        attrs.includeAutoNumberIfNoTitle,
        attrs.noAutoTitle,
    ];
    let at = Props::PORTS;
    let (w, correctness, aggregate, weight_written) =
        super::check_work::sectioning_scoring!(ctx, &mut wiring, attrs, at);
    let section_number =
        super::section::section_number(ctx, &mut wiring, at.number, include != 0.0);
    let title = title(ctx, &mut wiring, words);
    wiring.set_planned(Planned {
        sectionNumber: section_number.into(),
        weightWritten: weight_written,
        aggregateScores: Wire::constant(f64::from(aggregate)),
        showCorrectness: correctness.show.into(),
        colorCorrectness: correctness.color.into(),
        colorCorrectnessWritten: correctness.color_written.into(),
        submitLabel: super::section::submit_label_if_read(ctx),
        completedColorRequiresCredit: super::section::completed_color_requires_credit(ctx),
        sectionWideCheckWork: w.section_wide,
        numSubmissions: w.num_submissions,
        maxNumAttempts: w.max_num_attempts,
        numAttemptsLeft: w.num_attempts_left,
        suppressAnswerSubmitButtons: w.suppress,
        createSubmitAllButton: w.create_button,
        creditAchievedForCheckWork: w.credit_for_check_work,

        title: title.into(),
        includeParentNumber: Wire::constant(include),
        label: Wire::constant(0.0),
        collapsible: Wire::scalar(attrs.collapsible, GivenId::Attr(attr::collapsible, 0)),
        openState: Wire::scalar(attrs.startOpen, GivenId::Attr(attr::startOpen, 0)),
    });
    Ok(wiring)
}

/// An aside's title, where the document reads it: its last `<title>` child's text (joined in the tick
/// when it holds more than text), else its word and its number in the
/// host's order, "Aside 2" in English, its number its `sectionNumber`.
fn title(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    words: [Option<Option<bool>>; 5],
) -> Source {
    // Not read: not made (ADR 0127).
    if !ctx.reads_prop("title") {
        return Source::absent();
    }
    let at = Props::PORTS;
    let text =
        |ctx: &mut PlanCtx<'_, '_>, s: &str| Source::Leaf(Leaf::GivenText(Some(ctx.intern(s))));
    match ctx.kept_child_text(ComponentType::Title) {
        Some(Some(child)) => return text(ctx, &child),
        Some(None) => {
            return match ctx.kept_child(ComponentType::Title) {
                Some(title) => title.port(super::title::VALUE),
                None => Source::absent(),
            };
        }
        None => {}
    }
    // A flag written with a reference decides nothing here: no title.
    if words.contains(&Some(None)) {
        return Source::absent();
    }
    // Its name and its number unless its flags say otherwise, as a
    // section's untitled heading (`includeAutoNameIfNoTitle`, ...).
    let [name, number_on, name_if, number_if, no_auto] = words;
    let flag = |f: Option<Option<bool>>, default: bool| f.flatten().unwrap_or(default);
    let no_auto = flag(no_auto, false);
    let with_name = flag(name, false) || (flag(name_if, true) && !no_auto);
    let with_number = flag(number_on, false) || (flag(number_if, true) && !no_auto);
    let number = at.sectionNumber;
    let word = ctx
        .host_word("section-name.aside")
        .unwrap_or_else(|| "Aside".to_string());
    let parts = match (with_name, with_number) {
        (false, false) => return text(ctx, ""),
        (true, false) => "section-title-prefix[name]",
        (false, true) => "section-title-prefix[number]",
        (true, true) => "section-title-prefix[name-number]",
    };
    if let Some(template) = ctx.host_word(parts) {
        return super::section::from_template(ctx, wiring, &template, &word, number);
    }
    match (with_name, with_number) {
        (true, false) => text(ctx, &word),
        (false, true) => Source::own(number),
        _ => {
            let word = wiring.hidden(text(ctx, &word));
            Source::computed(join_with(2, Sep::Space), vec![word, number])
        }
    }
}

#[cfg(all(test, feature = "testing"))]
#[path = "aside.spec.rs"]
mod spec;
