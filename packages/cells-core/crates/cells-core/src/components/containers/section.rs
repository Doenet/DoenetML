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
    flags: [container, style_scope],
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
        creditAchievedForProgress: aggregate(ProgressCredit, ScoredItems),
        weight: attr(1.0),
        aggregateScores: by_planner,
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
        colorCorrectness: by_planner { boolean },
        colorCorrectnessWritten: by_planner { private, boolean },
        // What its check-work button says (answer.submit-label).
        submitLabel: by_planner { text },
        // Shown neither drawn nor in its parent's text; planned as a
        // display setting is (ADR 0071).
        hide: display,
    }
    // How its heading reads: the renderer's, from its number and title;
    // the colors its heading bar shows its progress in (the steps of a
    // cascade inside take them, ADR 0062).
    presentation {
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
        aggregateScores: LiteralFlag,
        includeParentNumber: LiteralFlag,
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
        showCorrectness: OptFlag,
        colorCorrectness: OptFlag,
    }
    actions { submitAllAnswers: submit_all }
    planner: Plan(plan),
}

/// `submitAllAnswers`: each answer in it not just submitted submits, and
/// the submission counts (ADR 0097).
fn submit_all(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    check_work::submit_all(view, Props::AT.numAttemptsLeft, Props::AT.numSubmissions)
}

/// The word a section's title shows for its `label` ("Problem").
fn title_word(label: usize) -> &'static str {
    SECTION_TAGS[label].title
}

/// Whether the tag at `label` is a titled block, numbered on the blocks'
/// counter (PROPERTIES-2.2): not a section at some depth, not `<paragraphs>`
/// or a list of problems, not a list item.
fn is_block(label: usize) -> bool {
    !matches!(
        SECTION_TAGS[label].tag,
        "section"
            | "subsection"
            | "subsubsection"
            | "paragraphs"
            | "problems"
            | "exercises"
            | "part"
            | "task"
    )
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
    SectionTag {
        tag: "section",
        title: "Section",
        word_id: "section-name.section",
        aggregates_scores: false,
        includes_parent_number: true,
        list_item: false,
        as_list: false,
    },
    SectionTag {
        tag: "subsection",
        title: "Section",
        word_id: "section-name.section",
        aggregates_scores: false,
        includes_parent_number: true,
        list_item: false,
        as_list: false,
    },
    SectionTag {
        tag: "subsubsection",
        title: "Section",
        word_id: "section-name.section",
        aggregates_scores: false,
        includes_parent_number: true,
        list_item: false,
        as_list: false,
    },
    SectionTag {
        tag: "problem",
        title: "Problem",
        word_id: "section-name.problem",
        aggregates_scores: true,
        includes_parent_number: false,
        list_item: false,
        as_list: false,
    },
    SectionTag {
        tag: "exercise",
        title: "Exercise",
        word_id: "section-name.exercise",
        aggregates_scores: true,
        includes_parent_number: false,
        list_item: false,
        as_list: false,
    },
    SectionTag {
        tag: "example",
        title: "Example",
        word_id: "section-name.example",
        aggregates_scores: false,
        includes_parent_number: false,
        list_item: false,
        as_list: false,
    },
    SectionTag {
        tag: "question",
        title: "Question",
        word_id: "section-name.question",
        aggregates_scores: true,
        includes_parent_number: false,
        list_item: false,
        as_list: false,
    },
    SectionTag {
        tag: "activity",
        title: "Activity",
        word_id: "section-name.activity",
        aggregates_scores: true,
        includes_parent_number: false,
        list_item: false,
        as_list: false,
    },
    SectionTag {
        tag: "definition",
        title: "Definition",
        word_id: "section-name.definition",
        aggregates_scores: false,
        includes_parent_number: false,
        list_item: false,
        as_list: false,
    },
    SectionTag {
        tag: "note",
        title: "Note",
        word_id: "section-name.note",
        aggregates_scores: false,
        includes_parent_number: false,
        list_item: false,
        as_list: false,
    },
    SectionTag {
        tag: "theorem",
        title: "Theorem",
        word_id: "section-name.theorem",
        aggregates_scores: false,
        includes_parent_number: false,
        list_item: false,
        as_list: false,
    },
    SectionTag {
        tag: "paragraphs",
        title: "Paragraphs",
        word_id: "section-name.paragraphs",
        aggregates_scores: false,
        includes_parent_number: false,
        list_item: false,
        as_list: false,
    },
    SectionTag {
        tag: "objectives",
        title: "Objectives",
        word_id: "section-name.objectives",
        aggregates_scores: false,
        includes_parent_number: false,
        list_item: false,
        as_list: false,
    },
    // A part or a task is numbered among its parent's list items, apart
    // from the divisions, as the current core numbers it (ADR 0054).
    SectionTag {
        tag: "part",
        title: "Part",
        word_id: "section-name.part",
        aggregates_scores: false,
        includes_parent_number: false,
        list_item: true,
        as_list: false,
    },
    SectionTag {
        tag: "task",
        title: "Task",
        word_id: "section-name.task",
        aggregates_scores: false,
        includes_parent_number: false,
        list_item: true,
        as_list: false,
    },
    SectionTag {
        tag: "problems",
        title: "Problems",
        word_id: "section-name.problems",
        aggregates_scores: false,
        includes_parent_number: false,
        list_item: false,
        as_list: true,
    },
    SectionTag {
        tag: "exercises",
        title: "Exercises",
        word_id: "section-name.exercises",
        aggregates_scores: false,
        includes_parent_number: false,
        list_item: false,
        as_list: true,
    },
];

/// The position of `creditAchieved`: the weighted credit of the answers and sections
/// inside it, when it aggregates scores.
pub const CREDIT: usize = Props::AT.creditAchieved;
/// The position of `percentCreditAchieved`: that credit as a percentage.
pub const PERCENT_CREDIT: usize = Props::AT.percentCreditAchieved;
/// The position of `weight`: how much its credit counts in an enclosing aggregate.
pub const WEIGHT: usize = Props::AT.weight;
/// The position of `aggregateScores`: 1 when it holds the credit of what is inside it.
pub const AGGREGATE: usize = Props::AT.aggregateScores;
/// The position of `number`: its 1-based count among its sibling sections.
pub const NUMBER: usize = Props::AT.number;
/// The position of `includeParentNumber`: 1 when its number shows its parent's ("2.1").
pub const INCLUDE_PARENT_NUMBER: usize = Props::AT.includeParentNumber;
/// The position of `label`: its tag's index in [`SECTION_TAGS`], which names its title.
pub const LABEL: usize = Props::AT.label;
/// The position of `listItem`: 1 when it is always an item of its parent's list.
pub const LIST_ITEM: usize = Props::AT.listItem;
/// The position of `asList`: 1 when its sectioning children are its list's items.
pub const AS_LIST: usize = Props::AT.asList;
/// The position of `sectionNumber`: the string id of its full number ("2.1").
pub const SECTION_NUMBER: usize = Props::AT.sectionNumber;
/// The position of `title`: the string id of its title.
pub const TITLE: usize = Props::AT.title;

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
        .ok_or_else(|| Error::UnsupportedTag(format!("division type=\"{tag}\"")))?;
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
    // One with section-wide check work aggregates its scores (ADR 0097).
    // A step of a cascade aggregates only when its author says so: the
    // cascade tracks its steps' progress and does not change how the
    // document is scored (ANSWERS-1.5, amended by #2808).
    let aggregate = check_work::aggregates(
        &tag,
        attrs.aggregateScores,
        section_tag.aggregates_scores,
        check.literal,
    )?;
    check_work::warn_unused_weight(ctx, aggregate);
    let include = flag(
        "includeParentNumber",
        attrs.includeParentNumber,
        section_tag.includes_parent_number,
    )?;
    let as_list = flag("asList", attrs.asList, section_tag.as_list)?;
    // Only a tag that groups divisions names itself by a word the author
    // may replace, as in the current core.
    if attrs.renameTo.is_some() && !section_tag.as_list {
        return Err(Error::Unsupported(format!(
            "'renameTo' on a <{tag}>: only a <problems> or an <exercises> takes it"
        )));
    }
    let section_number = section_number(ctx, &mut wiring, include != 0.0 && !section_tag.list_item);
    // An author's `renameTo` passes through in every language; else the
    // host's word for the document's language, else the English.
    let word = match &attrs.renameTo {
        Some(word) => word.trim().to_string(),
        None => ctx
            .host_word(section_tag.word_id)
            .unwrap_or_else(|| section_tag.title.to_string()),
    };
    let title = title(ctx, &mut wiring, &attrs, &word);
    wiring.set_planned(Planned {
        // A section that does not aggregate carries no weight: its answers
        // count on their own (ANSWERS-1.5).
        weight: if aggregate {
            attrs.weight.unwrap_or(Source::given(1.0)).into()
        } else {
            Wire::constant(0.0)
        },
        aggregateScores: Wire::constant(f64::from(aggregate)),
        includeParentNumber: Wire::constant(include),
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
        submitLabel: ctx.submit_label().into(),
        sectionWideCheckWork: check.section_wide,
        numSubmissions: check.num_submissions,
        maxNumAttempts: check.max_num_attempts,
        numAttemptsLeft: check.num_attempts_left,
        suppressAnswerSubmitButtons: check.suppress,
        createSubmitAllButton: check.create_button,
        creditAchievedForCheckWork: check.credit_for_check_work,
    });
    Ok(wiring)
}

/// A text-valued join of `n` inputs with `sep` between them (ADR 0058).
fn join_with(n: usize, sep: Sep) -> OpSpec {
    OpSpec::Sym(SymKind::JoinWith {
        n: crate::limits::byte(n),
        kinds: 0,
        sep,
    })
}

/// A section's full number as text, as `Document::section_number` composes
/// it: its `number`, after its nearest numbered ancestor's full number when
/// it includes it and is no item of its parent's list (`include`, from its
/// own literals, and its parent's `asList`, ADR 0054). Each part is a cell
/// a tick may change, so the text is made as a join is (ADR 0058).
fn section_number(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, include: bool) -> Source {
    let at = Props::PORTS;
    let own = Source::computed(join_with(1, Sep::Dot), vec![at.number]);
    if !include {
        return own;
    }
    let parent = match ctx.ancestor_prop(|ty| ty.def().numbered.is_some(), "sectionNumber") {
        None => return own,
        Some(Some(parent)) => wiring.hidden(parent),
        // A numbered ancestor that keeps no full number of its own (an
        // `<aside>`): the number is not one this core composes.
        Some(None) => return Source::absent(),
    };
    let with_parent = Source::computed(join_with(2, Sep::Dot), vec![parent, at.number]);
    // Its parent (the nearest ancestor the list items do not pass through)
    // may make it a list item, which shows no parent's number.
    match ctx.ancestor_prop(|ty| !ty.passes_list_items(), "asList") {
        Some(Some(as_list)) => {
            let as_list = wiring.hidden(as_list);
            let pick = wiring.hidden(Source::computed_k(OpSpec::Add, as_list, 1.0));
            let with_parent = wiring.hidden(with_parent);
            let own = wiring.hidden(own);
            Source::vector(VecOp::Choose { n: 2 }, vec![pick, with_parent, own])
        }
        _ => with_parent,
    }
}

/// A section's title as the current core's `title` reads it: its last
/// `<title>` child's text, else its automatic title, `word` and its number
/// as its heading flags ask ("Section 2.1"), in English. A title child
/// that holds more than literal text, or a flag given by a reference,
/// makes no text here (the missing value), which ADR 0058 leaves open.
fn title(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, attrs: &Attrs, word: &str) -> Source {
    let at = Props::PORTS;
    let text =
        |ctx: &mut PlanCtx<'_, '_>, s: &str| Source::Leaf(Leaf::GivenText(Some(ctx.intern(s))));
    match ctx.last_child_text(ComponentType::Title) {
        Some(Some(child)) => return text(ctx, &child),
        // A title holding a reference or an element (`<title>Part
        // $v</title>`): its text joined in the tick, as text.
        Some(None) => {
            return match ctx.last_child(ComponentType::Title) {
                Some(title) => title.port(super::title::VALUE),
                None => Source::absent(),
            };
        }
        None => {}
    }
    let flags = [
        attrs.includeAutoName,
        attrs.includeAutoNumber,
        attrs.includeAutoNameIfNoTitle,
        attrs.includeAutoNumberIfNoTitle,
        attrs.noAutoTitle,
    ];
    if flags.contains(&Some(None)) {
        return Source::absent();
    }
    let flag = |f: Option<Option<bool>>, default: bool| f.flatten().unwrap_or(default);
    let no_auto = flag(attrs.noAutoTitle, false);
    let with_name = (flag(attrs.includeAutoName, false)
        || (flag(attrs.includeAutoNameIfNoTitle, true) && !no_auto))
        && !word.is_empty();
    let with_number = flag(attrs.includeAutoNumber, false)
        || (flag(attrs.includeAutoNumberIfNoTitle, true) && !no_auto);
    // In another language the host's template orders and punctuates the
    // name and the number (`section-title-prefix`, `crate::words`).
    let parts = match (with_name, with_number) {
        (false, false) => None,
        (true, false) => Some("section-title-prefix[name]"),
        (false, true) => Some("section-title-prefix[number]"),
        (true, true) => Some("section-title-prefix[name-number]"),
    };
    if let Some(template) = parts.and_then(|id| ctx.host_word(id)) {
        return from_template(ctx, wiring, &template, word, at.sectionNumber);
    }
    match (with_name, with_number) {
        (false, false) => text(ctx, ""),
        (true, false) => text(ctx, word),
        (false, true) => Source::own(at.sectionNumber),
        (true, true) => {
            let word = wiring.hidden(text(ctx, word));
            Source::computed(join_with(2, Sep::Space), vec![word, at.sectionNumber])
        }
    }
}

/// A title from a host's `template` (`crate::words`): its text as given,
/// `word` for the name and the section's number for the number, joined.
fn from_template(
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
