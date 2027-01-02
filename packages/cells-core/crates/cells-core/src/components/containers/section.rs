//! `<section>` and the tags that make one: its definition and its planner.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::document::ActionView;
use crate::error::{Error, Result};
use crate::program::{OpSpec, SymKind, VecOp, texts::Sep};
use crate::tick::Request;

use super::check_work;

component! {
    /// `<section>`, `<subsection>`, `<subsubsection>`, `<problem>`,
    /// `<exercise>`, `<example>` and the other divisions [`SECTION_TAGS`]
    /// lists (`<theorem>`, `<part>`, `<problems>`, ...): a rendered container
    /// that is numbered among its sibling sections, whatever their tag, and,
    /// when it aggregates scores, holds the weighted credit of the answers
    /// and sections inside it, both aggregates. The parser writes
    /// `<section>` as `<division type="section">` (and `<part>` and
    /// `<paragraphs>` the same way).
    tags: [
        "section",
        "division",
        "subsection",
        "subsubsection",
        "problem",
        "exercise",
        "example",
        "question",
        "activity",
        "definition",
        "note",
        "theorem",
        "paragraphs",
        "objectives",
        "part",
        "task",
        "problems",
        "exercises",
    ],
    flags: [container, style_scope, navigation, gathered_whole],
    list_item: Section,
    scored: Aggregates(weight, aggregateScores),
    numbered: Titled(includeParentNumber, label, title_word, listItem, asList, is_block),
    props {
        // `creditAchieved`, `percentCreditAchieved` and `number` are
        // aggregates over the tree; the flags are literals the builder
        // reads, since they decide the wiring.
        creditAchieved: aggregate(Credit, ScoredItems) { score },
        percentCreditAchieved: aggregate(PercentCredit, ScoredItems),
        // Its credit, but a hand-graded answer's 1 once answered: what a
        // `<cascade>` reads of it as a step (ADR 0062).
        creditAchievedForProgress: aggregate(ProgressCredit, ScoredItems) { rendered },
        // The weight it carries (ANSWERS-1.5, #3703): the weight written
        // while what it holds weighs anything, else 0, and 0 when it does
        // not aggregate.
        weight: aggregate(CarriedWeight, ScoredItems),
        weightWritten: by_planner { private },
        aggregateScores: by_planner { rendered },
        number: aggregate(Count, SectionsThrough) { rendered },
        // Its own place among its siblings, `number`, as the current core
        // names it; `sectionNumber` is the full number shown (#2994).
        ownNumber: computed(OpSpec::Copy, [number]),
        includeParentNumber: by_planner { rendered },
        label: by_planner { rendered },
        // Whether it is an item of its parent's list, always (a part), and
        // whether its sectioning children are the items of its list (ADR
        // 0054): literals, since they decide how it is numbered.
        listItem: by_planner { rendered },
        asList: by_planner { rendered },
        // Its full number ("2.1") and its title, as text a reference
        // reads (`$sec.title`), made as a join is when a count changes
        // (ADR 0058). The renderer composes the heading itself.
        sectionNumber: by_planner { text },
        title: by_planner { text },
        // Whether the reader may collapse it, and whether it is open: its
        // own state (`startOpen` at first, ADR 0084) while collapsible,
        // else always.
        collapsible: by_planner { rendered },
        openState: by_planner { interactive, rendered },
        notCollapsible: computed(OpSpec::Not, [collapsible]),
        open: computed(OpSpec::Max, [notCollapsible, openState]),
        // Its section-wide check work (ADR 0097, `check_work.rs`).
        sectionWideCheckWork: by_planner { boolean },
        numSubmissions: by_planner { written_by_action, read_by_action, rendered },
        maxNumAttempts: by_planner,
        numAttemptsLeft: by_planner { read_by_action, rendered },
        suppressAnswerSubmitButtons: by_planner { rendered, boolean },
        createSubmitAllButton: by_planner { rendered, boolean },
        justSubmitted: aggregate(JustSubmitted, ScoredItems) { rendered, boolean },
        creditAchievedForCheckWork: by_planner { rendered },
        // Whether the answers in it show correctness and color their
        // inputs (answer.show-correctness, answer.color-correctness): its
        // own, else its container's (INHERITANCE-1.5).
        showCorrectness: by_planner { boolean },
        drawsCorrectness: by_planner { private, rendered, boolean },
        colorCorrectness: by_planner { boolean },
        colorCorrectnessWritten: by_planner { private, boolean },
        // What its check-work button says (answer.submit-label).
        submitLabel: by_planner { text },
        // Whether its heading bar shows its credit rather than its
        // progress: its own, else the nearest section's around it.
        completedColorRequiresCredit: by_planner { boolean, derived },
        // Shown neither drawn nor in its parent's text; planned as a
        // display setting is (ADR 0071).
        hide: display,
        // Attributes read back as the current core shows them (ADR 0124).
        displayDigitsForCreditAchieved: echo("3"),
        includeAutoName: echo("false"),
        includeAutoNumber: echo("false"),
        noAutoTitle: echo("false"),
        includeAutoNameIfNoTitle: echo("true"),
        includeAutoNumberIfNoTitle: echo("true"),
        // Whether it is drawn in a box: as written, else its cascade's
        // `boxAll`, else on for `<objectives>` alone (the planner's).
        boxed: echo("false"),
    }
    // How its heading reads: the renderer's, from its number and title;
    // the colors its heading bar shows its progress in (the steps of a
    // cascade inside take them, ADR 0062).
    presentation {
        // Its heading's depth (section.depth).
        level,
        boxed,
        completedColor,
        inProgressColor,
        notStartedColor,
        completedColorRequiresCredit,
        completedColorDarkMode,
        inProgressColorDarkMode,
        notStartedColorDarkMode,
        // How its section-wide check work shows (ADR 0097).
        colorAnswersSeparately,
        submitLabel,
        submitLabelNoCorrectness,
    }
    attributes {
        weight: Value,
        r#type: Text,
        // The digits its credit shows where a reference reads it.
        displayDigitsForCreditAchieved: Written,
        aggregateScores: OptFlag,
        includeParentNumber: OptFlag,
        asList: LiteralFlag,
        renameTo: Text,
        // Which words its title shows (ADR 0058); the renderer reads them
        // for its heading too.
        includeAutoName: LiteralFlag,
        includeAutoNumber: LiteralFlag,
        includeAutoNameIfNoTitle: LiteralFlag,
        includeAutoNumberIfNoTitle: LiteralFlag,
        noAutoTitle: LiteralFlag,
        collapsible: Flag(false),
        startOpen: Flag(true),
        sectionWideCheckWork: OptFlag,
        maxNumAttempts: Value,
        // Read by the answers in it (`nearest_attr`, #3221).
        disableAfterCorrect: LiteralFlag,
        showCorrectness: OptFlag,
        colorCorrectness: OptFlag,
        // Whether it is a distractor of the `<pretzel>` it is in, which
        // reads it there; accepted on any division, as the current core
        // accepts it on a problem, an exercise, a question or an activity.
        isDistractor: Bool(false),
    }
    actions { submitAllAnswers: submit_all }
    planner: Plan(plan),
}

/// `submitAllAnswers`: each answer in it not just submitted submits, and
/// the submission counts (ADR 0097).
fn submit_all(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    check_work::submit_all(view, Props::AT.numAttemptsLeft, Props::AT.numSubmissions)
}

/// What its check-work button says (`submitLabel`) where a reference reads
/// it, else not made (ADR 0127): a container's whose button the renderer
/// labels from the attribute itself.
pub(crate) fn submit_label_if_read(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring) -> Wire {
    if ctx.reads_prop("submitLabel") {
        ctx.submit_label(wiring).into()
    } else {
        Wire::absent()
    }
}

/// Whether its heading bar shows its credit rather than its progress
/// (`completedColorRequiresCredit`): as written, else as the nearest
/// section around it writes it, else false. Made only where a reference
/// reads it (ADR 0127).
pub(crate) fn completed_color_requires_credit(ctx: &PlanCtx<'_, '_>) -> Wire {
    if !ctx.reads_prop("completedColorRequiresCredit") {
        return Wire::absent();
    }
    Wire::constant(f64::from(
        ctx.inherited_flag("completedColorRequiresCredit") == Some(true),
    ))
}

/// The word a section's title shows for its `label` ("Problem").
fn title_word(label: usize) -> &'static str {
    SECTION_TAGS[label].title
}

/// Whether the tag at `label` is a titled block, numbered on the blocks'
/// counter (PROPERTIES-2.2): not a section at some depth, not `<paragraphs>`
/// or a list of problems. A `<part>` or a `<task>` is one, which matters
/// where it isn't in a list: a section after two of them is Section 1, as in
/// the current core (#4091).
fn is_block(label: usize) -> bool {
    !matches!(
        SECTION_TAGS[label].tag,
        "section" | "subsection" | "subsubsection" | "paragraphs" | "problems" | "exercises"
    )
}

/// How many the document's counters start past, for the numbers a host
/// starts them at (`LoadOptions::initialize_counters`), each by the tag of
/// a numbered division: the sections', the titled blocks' and the list
/// items'. The first entry for a counter is the one taken, as in the
/// current core; a tag that is no numbered division counts for nothing.
pub(crate) fn counters_start(given: &[(String, f64)]) -> CountersStart {
    let mut start = [None; 3];
    for (tag, first) in given {
        let label = SECTION_TAGS.iter().position(|s| s.tag == tag);
        let block = match label {
            Some(label) => is_block(label),
            None if tag == "aside" => true,
            None => continue,
        };
        if !first.is_finite() {
            continue;
        }
        for counter in [usize::from(block), 2] {
            start[counter].get_or_insert(first - 1.0);
        }
    }
    let [sections, blocks, items] = start.map(|n| n.unwrap_or(0.0));
    CountersStart {
        sections,
        blocks,
        items,
    }
}

/// Where the document's own counters of divisions start ([`counters_start`]):
/// how many each has counted before its first.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct CountersStart {
    pub(crate) sections: f64,
    pub(crate) blocks: f64,
    pub(crate) items: f64,
}

/// A tag that makes a `Section`, and its defaults.
pub struct SectionTag {
    /// The tag, or a `<division>`'s `type`: `problem`.
    pub tag: &'static str,
    /// The word its automatic title shows: "Problem 3", in English.
    pub title: &'static str,
    /// The catalog message of that word in `@doenet/i18n`
    /// (`section-name.problem`), whose rendering for the document's
    /// language a host gives the load (`crate::words`, #2945).
    pub word_id: &'static str,
    /// Whether it holds the weighted credit of what is inside it, unless
    /// `aggregateScores` says otherwise.
    pub aggregates_scores: bool,
    /// Whether its number includes its parent section's ("2.1"), unless
    /// `includeParentNumber` says otherwise.
    pub includes_parent_number: bool,
    /// Whether it is always an item of its parent's list, numbered among
    /// the list items (ADR 0054).
    pub list_item: bool,
    /// Whether its sectioning children are the items of its list, unless
    /// `asList` says otherwise; such a tag also takes `renameTo`.
    pub as_list: bool,
}

/// The tags that make a `Section`, in the order of its `label` cell, which
/// renderers read by position, so a new tag goes at the end. The defaults
/// are the current core's (`Sectioning.js`): a section at any depth shows
/// its parent's number, and the scored divisions aggregate scores.
pub const SECTION_TAGS: [SectionTag; 17] = [
    SectionTag::new("section", "Section", "section-name.section").parent_numbered(),
    SectionTag::new("subsection", "Section", "section-name.section").parent_numbered(),
    SectionTag::new("subsubsection", "Section", "section-name.section").parent_numbered(),
    SectionTag::new("problem", "Problem", "section-name.problem").scored(),
    SectionTag::new("exercise", "Exercise", "section-name.exercise").scored(),
    SectionTag::new("example", "Example", "section-name.example"),
    SectionTag::new("question", "Question", "section-name.question").scored(),
    SectionTag::new("activity", "Activity", "section-name.activity").scored(),
    SectionTag::new("definition", "Definition", "section-name.definition"),
    SectionTag::new("note", "Note", "section-name.note"),
    SectionTag::new("theorem", "Theorem", "section-name.theorem"),
    SectionTag::new("paragraphs", "Paragraphs", "section-name.paragraphs"),
    SectionTag::new("objectives", "Objectives", "section-name.objectives"),
    // A part or a task is numbered among its parent's list items, apart
    // from the divisions, as the current core numbers it (ADR 0054).
    SectionTag::new("part", "Part", "section-name.part").in_list(),
    SectionTag::new("task", "Task", "section-name.task").in_list(),
    SectionTag::new("problems", "Problems", "section-name.problems").listing(),
    SectionTag::new("exercises", "Exercises", "section-name.exercises").listing(),
];

impl SectionTag {
    /// A tag that holds no credit, shows no parent number and is in no list.
    const fn new(tag: &'static str, title: &'static str, word_id: &'static str) -> SectionTag {
        SectionTag {
            tag,
            title,
            word_id,
            aggregates_scores: false,
            includes_parent_number: false,
            list_item: false,
            as_list: false,
        }
    }
    const fn scored(self) -> SectionTag {
        SectionTag {
            aggregates_scores: true,
            ..self
        }
    }
    const fn parent_numbered(self) -> SectionTag {
        SectionTag {
            includes_parent_number: true,
            ..self
        }
    }
    const fn in_list(self) -> SectionTag {
        SectionTag {
            list_item: true,
            ..self
        }
    }
    const fn listing(self) -> SectionTag {
        SectionTag {
            as_list: true,
            ..self
        }
    }
}

/// The position of `creditAchieved`: the weighted credit of the answers and sections
/// inside it, when it aggregates scores.
pub const CREDIT: usize = Props::AT.creditAchieved;
/// The prop that holds a numbered section's full number ("2.1").
pub(crate) const FULL_NUMBER: &str = "sectionNumber";

/// The position of `number`: its 1-based count among its sibling sections.
pub const NUMBER: usize = Props::AT.number;

/// A section's `aggregateScores`, `includeParentNumber` and `label`:
/// literals, defaulted by tag.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let tag = match ctx.record().tag() {
        "division" => attrs
            .r#type
            .as_deref()
            .unwrap_or_default()
            .trim()
            .to_string(),
        tag => tag.to_string(),
    };
    let (label, section_tag) = SECTION_TAGS
        .iter()
        .enumerate()
        .find(|(_, s)| s.tag == tag)
        .ok_or_else(|| {
            // Named as written: one with no `type` has none in the message.
            Error::UnsupportedTag(match ctx.written_attr_nodes("type") {
                None => "division".into(),
                Some(_) => format!("division type=\"{tag}\""),
            })
        })?;
    let flag = |name: &str, value: Option<Option<bool>>, default: bool| -> Result<f64> {
        match value {
            None => Ok(f64::from(default)),
            Some(Some(on)) => Ok(f64::from(on)),
            Some(None) => Err(Error::Unsupported(format!(
                "'{name}' on a <{tag}> must be a literal: it decides how the section is wired"
            ))),
        }
    };
    let mut wiring = ElemWiring::of(ComponentType::Section);
    let at = Props::PORTS;
    let check = check_work::plan(
        ctx,
        &mut wiring,
        check_work::Ports {
            section_wide: at.sectionWideCheckWork,
            num_submissions: at.numSubmissions,
            max_num_attempts: at.maxNumAttempts,
            suppress: at.suppressAnswerSubmitButtons,
            show_correctness: at.showCorrectness,
        },
        attrs.sectionWideCheckWork.clone(),
        attrs.maxNumAttempts.clone(),
    );
    let correctness = ctx.correctness(
        (
            attrs.showCorrectness.clone(),
            attrs.colorCorrectness.clone(),
        ),
        (at.showCorrectness, at.colorCorrectnessWritten),
    );
    let check = check.heading(&correctness.show, at.showCorrectness);
    // One with section-wide check work aggregates its scores (ADR 0097).
    // A step of a cascade aggregates only when its author says so: the
    // cascade tracks its steps' progress and does not change how the
    // document is scored (ANSWERS-1.5, amended by #2808).
    let aggregating = check_work::aggregates(
        ctx,
        &mut wiring,
        attrs.aggregateScores.clone(),
        section_tag.aggregates_scores,
        check.literal,
        at.sectionWideCheckWork,
    );
    let included = f64::from(section_tag.includes_parent_number);
    let include = ctx
        .or_default(attrs.includeParentNumber.clone(), Arg::Const(included))
        .unwrap_or_else(|| Source::constant(included));
    let as_list = flag("asList", attrs.asList, section_tag.as_list)?;
    if as_list != 0.0 {
        ctx.warn_beside_list_items()?;
    }
    // Only a tag that groups divisions names itself by a word the author
    // may replace, as in the current core. Elsewhere it is an error at the
    // attribute, and the division is made without it (DIAGNOSTICS-2.8).
    let rename_to = match &attrs.renameTo {
        Some(_) if !section_tag.as_list => {
            ctx.error_not_boxing(
                &Error::UnsupportedFor {
                    reason: "renameTo",
                    message: format!(
                        "'renameTo' on a <{tag}>: only a <problems> or an <exercises> takes it"
                    ),
                }
                .at_attr("renameTo"),
            );
            None
        }
        r => r.as_ref(),
    };
    let section_number = section_number(
        ctx,
        &mut wiring,
        at.number,
        match section_tag.list_item {
            true => IncludeParent::Told(false),
            false => IncludeParent::of(&include, at.includeParentNumber),
        },
    );
    // An author's `renameTo` passes through in every language; else the
    // host's word for the document's language, else the English.
    let word = match rename_to {
        Some(word) => word.trim().to_string(),
        None => ctx
            .host_word(section_tag.word_id)
            .unwrap_or_else(|| section_tag.title.to_string()),
    };
    let title = title(ctx, &mut wiring, &attrs, &word);
    if let Some(boxed) = unwritten_boxed(ctx, &mut wiring, &tag, tag == "objectives")? {
        wiring.replace(at.boxed, boxed);
    }
    // A section that does not aggregate carries no weight: its answers
    // count on their own (ANSWERS-1.5).
    let (aggregate, weight_written) =
        aggregating.wires(&mut wiring, at.aggregateScores, attrs.weight.clone());
    let submit_label = ctx.submit_label(&mut wiring);
    wiring.set_planned(Planned {
        weightWritten: weight_written,
        aggregateScores: aggregate,
        includeParentNumber: include.into(),
        label: Wire::constant(label as f64),
        listItem: Wire::constant(f64::from(section_tag.list_item)),
        asList: Wire::constant(as_list),
        sectionNumber: section_number.into(),
        title: title.into(),
        collapsible: Wire::scalar(attrs.collapsible, GivenId::Attr(attr::collapsible, 0)),
        openState: Wire::scalar(attrs.startOpen, GivenId::Attr(attr::startOpen, 0)),
        showCorrectness: correctness.show.into(),
        colorCorrectness: correctness.color.into(),
        colorCorrectnessWritten: correctness.color_written.into(),
        submitLabel: submit_label.into(),
        completedColorRequiresCredit: completed_color_requires_credit(ctx),
        sectionWideCheckWork: check.section_wide,
        numSubmissions: check.num_submissions,
        maxNumAttempts: check.max_num_attempts,
        numAttemptsLeft: check.num_attempts_left,
        suppressAnswerSubmitButtons: check.suppress,
        createSubmitAllButton: check.create_button,
        creditAchievedForCheckWork: check.credit_for_check_work,
        drawsCorrectness: check.draws_correctness,
    });
    Ok(wiring)
}

/// What `boxed` is where a division (a section, an aside, a proof) does not
/// write it, in a document that reads it: the `boxAll` of the cascade it is
/// a step of, when written, else `on` (an `<objectives>`'s), as the current
/// core's `SectioningComponent` has it. None where it writes `boxed` (an echo, ADR
/// 0124), where it takes it from the referent it extends or copies, or
/// where nothing reads it (ADR 0127). A `boxAll` a reference gives is
/// followed by a step written in the cascade, and refused of one in a
/// repeat or a case there.
pub(crate) fn unwritten_boxed(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    tag: &str,
    on: bool,
) -> Result<Option<Source>> {
    if !ctx.reads_prop("boxed") || ctx.written_attr_nodes("boxed").is_some() || ctx.extends() {
        return Ok(None);
    }
    let default = f64::from(on);
    match ctx.enclosing_attr(|ty| ty == ComponentType::Cascade, "boxAll") {
        None => Ok(Some(Source::constant(default))),
        Some(Some(text)) => {
            let on = matches!(text.trim().to_ascii_lowercase().as_str(), "" | "true");
            Ok(Some(Source::constant(f64::from(on))))
        }
        // One a reference gives, followed by a step written in the cascade.
        Some(None) if let Some(nodes) = ctx.parent_attr_nodes("boxAll") => {
            Ok(Some(Source::own(ctx.condition(&nodes, wiring)?)))
        }
        Some(None) => Err(Error::Unsupported(format!(
            "the 'boxAll' of the <cascade> a <{tag}> is a step of, read as its 'boxed', must be a literal"
        ))),
    }
}

/// Whether a division written as `tag` takes a `renameTo`: only one that
/// groups divisions (`<problems>`, `<exercises>`), as in the current
/// core. On any other the attribute is an error, and the division is made
/// without it (DIAGNOSTICS-2.8, CORE-REQUESTS rows 179 and 207): its
/// heading the view draws included.
pub(crate) fn takes_rename_to(tag: &str) -> bool {
    SECTION_TAGS.iter().any(|s| s.tag == tag && s.as_list)
}

/// An `asList` on a division whose sections inside this core numbers
/// among themselves, never as a list's items (an `<aside>`, a `<proof>`):
/// off is accepted, on or a reference refused rather than ignored.
pub(crate) fn refuse_as_list(as_list: Option<Option<bool>>, tag: &str) -> Result<()> {
    match as_list {
        None | Some(Some(false)) => Ok(()),
        Some(_) => Err(Error::Unsupported(format!(
            "'asList' on a <{tag}>: the sections inside it are not made the items of a list"
        ))),
    }
}

/// A text-valued join of `n` inputs with `sep` between them (ADR 0058).
pub(crate) fn join_with(n: usize, sep: Sep) -> OpSpec {
    OpSpec::Sym(SymKind::JoinWith {
        n: crate::limits::byte(n),
        kinds: 0,
        sep,
    })
}

/// Whether a section's full number includes its parent's.
pub(in crate::components::containers) enum IncludeParent {
    /// As its tag or a literal says.
    Told(bool),
    /// As the value at a port of its own says at the moment
    /// (ATTRIBUTES-1.2, #5348).
    Reads(Port),
}

impl IncludeParent {
    /// What `source`, an `includeParentNumber` held at `port`, says.
    pub(super) fn of(source: &Source, port: Port) -> Self {
        match source {
            Source::Leaf(Leaf::Const(v) | Leaf::Given(v, _)) => IncludeParent::Told(*v != 0.0),
            _ => IncludeParent::Reads(port),
        }
    }
}

/// A section's full number as text, as `Document::section_number` composes
/// it: its `number`, after its nearest numbered ancestor's full number when
/// it includes it and is no item of its parent's list (`include`, from its
/// own literals, and its parent's `asList`, ADR 0054). Each part is a cell
/// a tick may change, so the text is made as a join is (ADR 0058).
pub(super) fn section_number(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    number: Port,
    include: IncludeParent,
) -> Source {
    let own = Source::computed(join_with(1, Sep::Dot), vec![number]);
    let included = match include {
        IncludeParent::Told(false) => return own,
        IncludeParent::Told(true) => None,
        IncludeParent::Reads(port) => Some(port),
    };
    let parent = match ctx.ancestor_prop(|ty| ty.def().numbered.is_some(), "sectionNumber") {
        None => return own,
        Some(Some(parent)) => wiring.hidden(parent),
        // A numbered ancestor that keeps no full number of its own: the
        // number is not one this core composes.
        Some(None) => return Source::absent(),
    };
    let with_parent = Source::computed(join_with(2, Sep::Dot), vec![parent, number]);
    // Its parent (the nearest ancestor the list items do not pass through)
    // may make it a list item, which shows no parent's number. A parent
    // whose `asList` only reads back as written (an `<aside>`'s echo,
    // ADR 0124) makes no list.
    let parent_ty = std::cell::Cell::new(None);
    let as_list = ctx.ancestor_prop(
        |ty| {
            let hit = !ty.passes_list_items();
            if hit {
                parent_ty.set(Some(ty));
            }
            hit
        },
        "asList",
    );
    let echo = parent_ty.get().is_some_and(|ty: ComponentType| {
        ty.prop_index("asList")
            .is_some_and(|i| ty.prop_defs()[i].derived)
    });
    let with_parent = match as_list {
        Some(Some(as_list)) if !echo => {
            let as_list = wiring.hidden(as_list);
            let pick = wiring.hidden(Source::computed_k(OpSpec::Add, as_list, 1.0));
            let with_parent = wiring.hidden(with_parent);
            let own = wiring.hidden(own.clone());
            Source::vector(VecOp::Choose { n: 2 }, vec![pick, with_parent, own])
        }
        _ => with_parent,
    };
    let Some(included) = included else {
        return with_parent;
    };
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, included, 1.0));
    let own = wiring.hidden(own);
    let with_parent = wiring.hidden(with_parent);
    Source::vector(VecOp::Choose { n: 2 }, vec![pick, own, with_parent])
}

/// A section's title as the current core's `title` reads it: its last
/// `<title>` child's text, else its automatic title, `word` and its number
/// as its heading flags ask ("Section 2.1"), in English. A title child
/// that holds more than literal text has its text joined in the tick.
fn title(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, attrs: &Attrs, word: &str) -> Source {
    let at = Props::PORTS;
    let text =
        |ctx: &mut PlanCtx<'_, '_>, s: &str| Source::Leaf(Leaf::GivenText(Some(ctx.intern(s))));
    match ctx.kept_child_text(ComponentType::Title) {
        Some(Some(child)) => return text(ctx, &child),
        // A title holding a reference or an element (`<title>Part
        // $v</title>`): its text joined in the tick, as text.
        Some(None) => {
            return match ctx.kept_child(ComponentType::Title) {
                Some(title) => title.port(super::title::VALUE),
                None => Source::absent(),
            };
        }
        None => {}
    }
    auto_title(
        ctx,
        wiring,
        word,
        [
            (attrs.includeAutoName, at.includeAutoName, false),
            (
                attrs.includeAutoNameIfNoTitle,
                at.includeAutoNameIfNoTitle,
                true,
            ),
            (attrs.noAutoTitle, at.noAutoTitle, false),
        ],
        Some((
            at.sectionNumber,
            [
                (attrs.includeAutoNumber, at.includeAutoNumber, false),
                (
                    attrs.includeAutoNumberIfNoTitle,
                    at.includeAutoNumberIfNoTitle,
                    true,
                ),
            ],
        )),
    )
}

/// A flag of a division's automatic title: as written (`LiteralFlag`), the
/// port that holds what it is as the document runs, and its default.
pub(super) type TitleFlag = (Option<Option<bool>>, Port, bool);

/// The automatic title of an untitled division: `word`, unless it is empty
/// or its flags `names` (`includeAutoName`, `includeAutoNameIfNoTitle`,
/// `noAutoTitle`) leave it out, and its `number`, where it takes one, by
/// its own two flags and `noAutoTitle`, in the order and with the
/// punctuation of the document's language (`section-title-prefix`,
/// `crate::words`). One a flag written with a reference decides is
/// followed (ATTRIBUTES-1.2).
pub(super) fn auto_title(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    word: &str,
    names: [TitleFlag; 3],
    number: Option<(Port, [TitleFlag; 2])>,
) -> Source {
    let written = |(written, port, default): TitleFlag| match written {
        None => Arg::Const(f64::from(default)),
        Some(Some(on)) => Arg::Const(f64::from(on)),
        Some(None) => Arg::Own(port),
    };
    // Whether a word shows: told to, or by default, unless `off`.
    let shows = |wiring: &mut ElemWiring, told: Arg, by_default: Arg, off: Arg| {
        if let (Arg::Const(told), Arg::Const(by_default), Arg::Const(off)) = (told, by_default, off)
        {
            return Arg::Const(f64::from(told == 1.0 || by_default == 1.0 && off == 0.0));
        }
        let on = wiring.hidden(Source::op(OpSpec::Not, vec![off]));
        let by_default = wiring.hidden(Source::op(OpSpec::Mul, vec![by_default, Arg::Own(on)]));
        Arg::Own(wiring.hidden(Source::op(OpSpec::Max, vec![told, Arg::Own(by_default)])))
    };
    let [told, by_default, off] = names.map(written);
    let named = match word {
        "" => Arg::Const(0.0),
        _ => shows(wiring, told, by_default, off),
    };
    let numbered = match number {
        Some((_, flags)) => {
            let [told, by_default] = flags.map(written);
            shows(wiring, told, by_default, off)
        }
        None => Arg::Const(0.0),
    };
    let port = number.map(|(port, _)| port);
    // One that takes no number (a proof) is called by its word alone.
    let templated = number.is_some();
    if let (Arg::Const(named), Arg::Const(numbered)) = (named, numbered) {
        return titled(
            ctx,
            wiring,
            (word, templated),
            named == 1.0,
            port.filter(|_| numbered == 1.0),
        );
    }
    // Of the four titles, by place: 1, one more where named, two more
    // where numbered.
    let place = wiring.hidden(Source::op(OpSpec::Add, vec![Arg::Const(1.0), named]));
    let twice = wiring.hidden(Source::op(OpSpec::Add, vec![numbered, numbered]));
    let place = Source::op(OpSpec::Add, vec![Arg::Own(place), Arg::Own(twice)]);
    let mut args = vec![wiring.hidden(place)];
    for (named, numbered) in [(false, false), (true, false), (false, true), (true, true)] {
        let title = titled(
            ctx,
            wiring,
            (word, templated),
            named,
            port.filter(|_| numbered),
        );
        args.push(wiring.hidden(title));
    }
    Source::vector(VecOp::Choose { n: 4 }, args)
}

/// An automatic title of `word`, where `named`, and `number`, as the host's
/// template puts them where it is `templated`.
fn titled(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    (word, templated): (&str, bool),
    named: bool,
    number: Option<Port>,
) -> Source {
    let text =
        |ctx: &mut PlanCtx<'_, '_>, s: &str| Source::Leaf(Leaf::GivenText(Some(ctx.intern(s))));
    let (id, port) = match (named, number) {
        (false, None) => return text(ctx, ""),
        (true, None) => ("section-title-prefix[name]", Props::PORTS.sectionNumber),
        (false, Some(port)) => ("section-title-prefix[number]", port),
        (true, Some(port)) => ("section-title-prefix[name-number]", port),
    };
    if let Some(template) = ctx.host_word(id).filter(|_| templated) {
        return from_template(ctx, wiring, &template, word, port);
    }
    match (named, number) {
        (_, None) => text(ctx, word),
        (false, Some(port)) => Source::own(port),
        (true, Some(port)) => {
            let word = wiring.hidden(text(ctx, word));
            Source::computed(join_with(2, Sep::Space), vec![word, port])
        }
    }
}

/// A title from a host's `template` (`crate::words`): its text as given,
/// `word` for the name and the section's number for the number, joined.
pub(super) fn from_template(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    template: &str,
    word: &str,
    number: Port,
) -> Source {
    use crate::words::{Piece, pieces};
    let pieces = pieces(template);
    let text =
        |ctx: &mut PlanCtx<'_, '_>, s: &str| Source::Leaf(Leaf::GivenText(Some(ctx.intern(s))));
    match pieces.as_slice() {
        [] => return text(ctx, ""),
        [Piece::Number] => return Source::own(number),
        _ => {}
    }
    let inputs: Vec<_> = pieces
        .iter()
        .map(|p| match p {
            Piece::Text(t) => wiring.hidden(text(ctx, t)),
            Piece::Name => wiring.hidden(text(ctx, word)),
            Piece::Number => number,
        })
        .collect();
    Source::computed(join_with(inputs.len(), Sep::Empty), inputs)
}

#[cfg(all(test, feature = "testing"))]
#[path = "section.spec.rs"]
mod spec;
