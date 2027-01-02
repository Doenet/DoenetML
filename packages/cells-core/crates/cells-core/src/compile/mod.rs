//! The compile: the source made, once per load, into what every build
//! stamps: one [`Template`] per repeat body, choice branch
//! and the document, with a *plan* for every prop and a path through the
//! template nesting for every reference. Nothing in a plan depends on which
//! iteration it will be stamped in.
//!
//! The compile runs in stages, each reading only what earlier stages made,
//! each a module of [`stages`] with one entry function:
//!
//! | Stage | Module | Makes |
//! |---|---|---|
//! | lint | [`stages::lint`] | findings from the DAST alone |
//! | outline | [`stages::outline`] | every element and template, the name table, what a reference reads of each; no plans |
//! | parse | [`stages::parse`] | every `<math>`'s text parsed, its `$ref`s planned |
//! | plan | [`stages::plan`] | every element's plans and hold, every `$ref` child's plan |
//! | link | [`stages::link`] | readers of boxed referents boxed, shared state tied |
//! | seal | [`stages::seal`] | choice interfaces, arity, keys, slot offsets, port types |
//! | share | [`stages::share`] | equal derived ports made aliases, the expression classes |
//! | check | [`stages::check`] | over the template graph: the elements that cannot be built, the cycle check, structural depth, define, port attributes and warnings |
//!
//! An element that fails is boxed (compiled as an `_error` element) where
//! it fails, and linking boxes the readers of every box to a fixpoint. A
//! failure no element can carry ends the compile at the next stage
//! boundary, and the compile is run again with that failure's node boxed.
//! This module is the driver that does so: [`compile`], the retry
//! ([`plan_and_check`]) and one attempt ([`Compiler::compile`]).
//!
//! Its submodules, in reading order:
//!
//! - [`stages`]: one module per stage, in the order they run;
//! - [`ir`]: what the stages write and the stages after them and the build
//!   read, the compile's output among it;
//! - [`read`]: reading the source, which several stages run;
//! - [`graph`]: the template graph, which the check stamps;
//! - [`api`]: what a component's planner may use, and nothing else;
//! - [`compare`]: whether an edited document may keep its saved state.

use crate::fx::{HashMap, HashSet};
use crate::order::InOrder as _;
use std::sync::{Arc, OnceLock};

use crate::components::{
    AggOp, ChildrenKind, Collection, ComponentType, EntryKind, ExtendValue, ListShape, Machinery,
    PropAt, PropFrom, PropSel, ResponseKind, Role, Settle, StructureKind, VariantDecl, prop,
};
use crate::dast::{AttrId, CopyKind, Dast, NodeId, NodeKind, StrId};
use crate::diagnostics::{Diagnostic, Kind};
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::{OpSpec, Post, SymKind, VecOp};
use crate::sym::Tree;
use ir::boxes::{Boxes, Visible};
use ir::expr::{Arena, Bracketed, Expr, ExprId, LeafShape, Token};
use ir::names::*;
use ir::record::{ChildValue, ValueChildren};
use ir::*;
use read::*;
use stages::parse::Parsed;

/// The compile chapter of the guide ([`crate::_guide`]), written here so
/// its links reach the stages' private modules.
#[doc = include_str!("../../../../docs/guide/compile.md")]
#[doc(hidden)]
pub mod guide {}

pub(crate) mod analysis;
pub(crate) mod api;
pub(crate) mod compare;
pub(crate) mod diagnostics;
pub(crate) mod graph;
mod held;
mod inputs_read;
pub(crate) mod ir;
mod loops_through_errors;
mod name_case;
mod read;
mod stages;
mod uncounted;
pub(crate) mod variants;

pub use ir::Compiled;
pub(crate) use ir::CompiledRef;
pub(crate) use read::names_responses;
pub(crate) use read::written_doenetml;
pub(crate) use stages::link::unread::language_attributes;
pub use stages::lint;
pub(crate) use stages::lint::Names;
pub(crate) use stages::plan::{constant_condition, constant_math};
pub(crate) use stages::seal::keys;

/// The reference element `n` is made from (`extend="$x"`, `copy="$x"`)
/// where it is the attribute's one reference, else `n`: where a cycle
/// through the element is marked (DIAGNOSTICS-2.5, #5233).
fn extend_reference(dast: &crate::dast::Dast, n: NodeId) -> NodeId {
    use crate::dast::NodeKind;
    if dast.kind(n) != NodeKind::Element {
        return n;
    }
    let one = |a| {
        let mut refs = dast
            .attr_children(a)
            .iter()
            .copied()
            .filter(|&k| match dast.kind(k) {
                NodeKind::Text => !dast.str(k).trim().is_empty(),
                _ => true,
            });
        match (refs.next(), refs.next()) {
            (Some(m), None) if dast.kind(m) == NodeKind::Macro => Some(m),
            _ => None,
        }
    };
    dast.attrs(n)
        .find(|&a| crate::dast::is_extend_attr(dast.attr_name(a)))
        .and_then(one)
        .unwrap_or(n)
}

/// A failed compile, check or first build: the error, and the node of the
/// element it is about when there is one. `compile` boxes that element and
/// compiles again; an error with no element fails the compile.
pub(crate) struct Failure {
    pub(crate) error: Error,
    pub(crate) node: Option<NodeId>,
}

impl From<Failure> for Error {
    fn from(f: Failure) -> Error {
        f.error
    }
}

/// A compile that planned: what it planned, the errors of the elements it
/// boxed where they failed, and the planners' warnings.
pub(in crate::compile) struct Attempt {
    pub(in crate::compile) plans: Plans,
    pub(in crate::compile) errors: Vec<Diagnostic>,
    pub(in crate::compile) warnings: Vec<Diagnostic>,
    /// The elements whose parameters their planner found unusable
    /// (`Arenas::draws_nothing`).
    pub(in crate::compile) draws_nothing: HashSet<NodeId>,
}

/// The driver: it runs the stages in order, each a function of the tables
/// the stages before it made, and puts the plans together from them. It
/// holds nothing itself: what a stage may read and write is its own
/// business, behind its entry function in [`stages`]. What boxing records
/// is a [`Boxes`], given only to the stages that box.
pub(in crate::compile) struct Compiler;

/// What a compile returns.
pub(crate) struct CompileOutput {
    /// The compile, which every build of the document stamps.
    pub(crate) compiled: Arc<Compiled>,
}

/// What a host sets at load that the planners read, its cap on
/// submissions, the document's words and whether correctness is shown:
/// the compile's one input beside
/// the source (ADR 0015, amended). The diagnostics and the version
/// comparison, which are about the source, plan without it.
#[derive(Debug, Clone)]
pub(crate) struct HostSettings {
    /// The host's `maxNumAttempts`, normalized (`LoadOptions`): each answer
    /// and each section-wide check work allows at most this many
    /// submissions; None for no cap.
    pub(crate) max_num_attempts: Option<f64>,
    /// The words the host rendered in the document's language
    /// (`LoadOptions::words`, #2945); empty for English.
    pub(crate) words: std::sync::Arc<crate::Words>,
    /// The host's `showCorrectness` flag (`LoadOptions`): false, no answer
    /// or container shows correctness, whatever its author writes, and
    /// `$a.showCorrectness` reads false (answer.show-correctness).
    pub(crate) show_correctness: bool,
    /// The host's `showFeedback` flag (`LoadOptions`): false, no award,
    /// choice, choice input or answer gives feedback (#2993).
    pub(crate) show_feedback: bool,
    /// The host's `solutionDisplayMode` (`LoadOptions`): `Displayed` and
    /// `None` fix every solution's `open` (solution.display-mode).
    pub(crate) solution_display_mode: crate::api::SolutionDisplayMode,
    /// Where the document's own counters of divisions start
    /// (`LoadOptions::initialize_counters`).
    pub(crate) counters_start: crate::components::containers::CountersStart,
    /// How many items the elements that read the first of a collection must
    /// read, where the document as it loads has more than they were
    /// compiled for (#3847).
    pub(crate) live_needs: LiveNeeds,
}

/// What a load found at the counts only the run knows, for which the
/// document is compiled again.
#[derive(Debug, Clone, Default)]
pub(crate) struct LiveNeeds {
    /// By element, how many items of a collection it reads, where that is
    /// more than
    /// [`MAX_LIVE_ITEMS`](crate::components::operators::sort::MAX_LIVE_ITEMS).
    pub(crate) items: crate::fx::HashMap<NodeId, u32>,
    /// The elements the build could not make at their counts, each with why
    /// ([`Error::TooLarge`]): errors, and the rest of the document built.
    pub(crate) too_large: Vec<(NodeId, String)>,
}

impl LiveNeeds {
    /// Whether `node` is an error for its count.
    pub(crate) fn is_too_large(&self, node: NodeId) -> bool {
        self.too_large.iter().any(|(n, _)| *n == node)
    }
}

/// Puts `found` into `needs`, each the most asked for: whether any is more
/// than before.
pub(crate) fn add_needs(
    needs: &mut LiveNeeds,
    found: impl IntoIterator<Item = (NodeId, u32)>,
) -> bool {
    let mut more = false;
    for (node, n) in found {
        let known = needs.items.entry(node).or_insert(0);
        if n > *known {
            *known = n;
            more = true;
        }
    }
    more
}

impl Default for HostSettings {
    /// No host's flags: no cap, English, correctness shown.
    fn default() -> Self {
        HostSettings {
            max_num_attempts: None,
            words: Default::default(),
            show_correctness: true,
            show_feedback: true,
            solution_display_mode: crate::api::SolutionDisplayMode::Button,
            counters_start: Default::default(),
            live_needs: Default::default(),
        }
    }
}

/// Compile `dast`: plan it, check it (`check`), and box
/// every element that fails until every element builds. The compile holds
/// the source's diagnostics. A cycle boxes the component it names; only
/// one through no component the author wrote fails it.
///
/// For tests, `check_cycles` off skips the cycle and count checks, and
/// with them the structural depth, and `classify` off makes every port
/// writable, so every value slot is essential.
///
/// An attribute found to hold a type mix is read as not written
/// (VALUES-1.4, DIAGNOSTICS-2.8): it is taken out of the source, its error
/// kept, and the document compiled again without it, so that whatever reads
/// it, a copy or the view, reads none.
pub(crate) fn compile(
    dast: Dast,
    check_cycles: bool,
    classify: bool,
    prune: bool,
    fold: bool,
    share: bool,
    host: HostSettings,
) -> Result<CompileOutput> {
    let switches = Switches {
        check_cycles,
        classify,
        prune,
        fold,
        share,
    };
    let (list, made) = compile_listing(dast, switches, host);
    let Made {
        dast,
        plans,
        styles,
    } = made?;
    // What a reference site causes is the site's, not the document's.
    let mut sites: Vec<Vec<Diagnostic>> = vec![Vec::new(); dast.sites().len()];
    let list: Vec<Diagnostic> = list
        .into_iter()
        .filter_map(|d| match d.node.and_then(|n| dast.site_of_node(n)) {
            Some(i) => {
                if let Some(site) = sites.get_mut(i) {
                    site.push(d);
                }
                None
            }
            None => Some(d),
        })
        .collect();
    Ok(CompileOutput {
        compiled: Arc::new(Compiled {
            dast,
            plans,
            diagnostics: diagnostics::Diagnostics::new(list),
            site_diagnostics: sites
                .into_iter()
                .map(diagnostics::Diagnostics::new)
                .collect(),
            styles,
        }),
    })
}

/// What a test may turn off in a [`compile`]; a load has them all on.
#[derive(Clone, Copy)]
struct Switches {
    check_cycles: bool,
    classify: bool,
    prune: bool,
    fold: bool,
    share: bool,
}

/// What a compile makes beside its diagnostics.
struct Made {
    /// The source as it was compiled.
    dast: Dast,
    plans: Plans,
    styles: Arc<crate::style::StyleTables>,
}

/// The one way from a source to its diagnostics, for a load ([`compile`])
/// and for the list alone ([`diagnose`], ADR 0013): every diagnostic, in
/// order, with what was made, or the failure that no element could carry,
/// which the list holds too.
fn compile_listing(
    mut dast: Dast,
    switches: Switches,
    host: HostSettings,
) -> (Vec<Diagnostic>, Result<Made>) {
    // What every stage reads of a reference, its first part, exists.
    if let Err(error) = dast.check_references() {
        return (vec![Diagnostic::error(None, &error)], Err(error));
    }
    // Each round but the last takes out an attribute at least.
    let (mut list, styles, made) = loop {
        let mut list = {
            let _s = crate::trace::span("lint");
            stages::lint::lint(&dast)
        };
        // Styles are settled from the source alone, before anything is
        // planned (ADR 0084).
        let styles = Arc::new(settle_styles(&dast, &mut list));
        write_as_compiled(&mut dast);
        let made = plan_and_check(
            &dast,
            &mut list,
            switches.share,
            host.clone(),
            |dast, plans| check_and_lay_out(dast, plans, switches),
        );
        let (mut plans, (warnings, written_maths)) = match made {
            Ok(made) => made,
            Err(error) => break (list, styles, Err(error)),
        };
        plans.styles = styles.clone();
        style_zero_warnings(&plans, &mut list);
        // The check's warnings are the document's: no build finds one the
        // check did not (ADR 0014). With them, the lint findings,
        // the boxes' errors and the planners' warnings, which the loop added.
        extend_with_checks(&mut list, warnings);
        if !dast.take_out_mixed(&list) {
            break (list, styles, Ok((plans, written_maths)));
        }
    };
    let _s = crate::trace::span("diagnostics");
    // What is told at an attribute taken out is told once.
    let mut told: Vec<&Diagnostic> = Vec::new();
    list.retain(|d| match dast.mixed().iter().find(|m| *m == d) {
        Some(m) if told.contains(&m) => false,
        Some(m) => {
            told.push(m);
            true
        }
        None => true,
    });
    if let Ok((plans, written_maths)) = &made {
        missing_without_case(&dast, plans, &mut list);
        made_from_what_is_typed(&dast, &mut list);
        blanks_written_to_are_infos(&dast, &mut list, written_maths);
    }
    collects_of_themselves(&dast, &mut list);
    tell_at_originals(&dast, &mut list);
    inputs_read::report(&dast, &mut list);
    cycles_at_references(&dast, &mut list);
    loops_through_errors::settle(&dast, &mut list);
    misplaced_beside_no_error(&mut list);
    refused_whatever_its_value(&mut list);
    quote_references(&dast, &mut list);
    name_case::suggest_names(&dast, &mut list);
    say_what_is_refused(&dast, &mut list);
    one_position_info_at_a_place(&dast, &mut list);
    never_working_is_an_error(&mut list);
    crate::diagnostics::sort(&mut list);
    let made = made.map(|(plans, _)| Made {
        dast,
        plans,
        styles,
    });
    (list, made)
}

/// Writes in the source what the compile reads otherwise than as the author
/// wrote it.
fn write_as_compiled(dast: &mut Dast) {
    dast.bind_to_lists_of_cases();
    if let Some(made) = dast.with_shown_items() {
        *dast = made;
    }
    dast.write_grouped_labels();
    dast.write_choice_repeats();
    dast.write_answer_values();
    dast.write_into_setups();
    dast.write_fraction_input_extends();
    dast.write_curve_functions();
    dast.write_point_lists();
    dast.write_drawn_responses();
    dast.write_joined_refs();
    dast.write_list_actions();
    write_named_refs(dast);
    dast.append_case_lists();
}

/// Checks `plans`, and lays out what the check found in them: what each
/// template's ports are, its choices' weights and how many each picks. The
/// check's warnings, and the maths a reader may write to.
fn check_and_lay_out(
    dast: &Dast,
    plans: &mut Plans,
    switches: Switches,
) -> std::result::Result<(Vec<Diagnostic>, HashSet<NodeId>), Failure> {
    plans.prune = switches.prune;
    plans.fold = switches.fold;
    let _s = crate::trace::span("check");
    let found = stages::check::check(CompiledRef { dast, plans }, switches.check_cycles)?;
    plans.structural_depth = found.structural_depth;
    let mut picks: Vec<Vec<(ElemId, PickCount)>> = vec![Vec::new(); plans.templates.len()];
    for (cid, weights) in found.weights {
        // Known a pass after what they read is, as a count is.
        plans.structural_depth += u32::from(weights.iter().any(|w| w.is_nan()));
        plans.choices[cid.index()].weights = weights;
    }
    for &(cid, n) in &found.picks {
        let (t, e) = plans.choices[cid.index()].at;
        picks[t.index()].push((e, n));
        // Its count is known a pass after what it reads is.
        plans.structural_depth += u32::from(n.varies);
    }
    let prune = plans.prune;
    for ((tpl, mut attrs), picks) in plans.templates.iter_mut().zip(found.attrs).zip(picks) {
        if !switches.classify {
            for a in &mut attrs {
                *a |= PortAttrs::WRITABLE;
            }
        }
        // A pruned build gives a port that is neither live nor
        // writable no slot (ADR 0123); an unpruned one keeps them all.
        let kept = if prune {
            Kept::lay_out(&attrs, &tpl.sealed, |e, pi| {
                let plan = tpl.plan(ElemId::from_index(e));
                Kept::is_own_value(plan.props.get(pi))
            })
        } else {
            Kept::default()
        };
        tpl.checked = Checked { attrs, picks, kept };
    }
    Ok((found.warnings, found.written_maths))
}

/// What can never work, whatever the values, is an error at load
/// (VALUES-1.4, DIAGNOSTICS-2.1, #3311): a type mismatch (`w0203`,
/// `w0204`), award content of another type than its input or compared
/// with several or none (`w0205`, `w0206`, `w0221`, and `w0207` where the
/// answer adds no input, ANSWERS-1.3). The
/// value it leaves is as before: a blank, a `false`, an attribute read as
/// not written.
fn never_working_is_an_error(list: &mut [Diagnostic]) {
    const NEVER: [&str; 5] = [
        "doenet-w0203",
        "doenet-w0204",
        "doenet-w0205",
        "doenet-w0206",
        "doenet-w0221",
    ];
    for d in list.iter_mut() {
        let with_none = || {
            d.code == "doenet-w0207"
                && (d.args.iter())
                    .any(|(k, v)| *k == "inputAdded" && v.to_string().contains("false"))
        };
        if d.kind == Kind::Warning && (NEVER.contains(&d.code) || with_none()) {
            d.kind = Kind::Error;
        }
    }
}

/// A type mix in text (`not 1`) is told at what holds the text (VALUES-1.4,
/// #4485): the tag whose content it is, or the attribute.
fn tell_at_owners(dast: &Dast, list: &mut [Diagnostic]) {
    let in_text = |d: &Diagnostic| {
        d.code == "doenet-w0203"
            && d.attribute.is_none()
            && d.node.is_some_and(|n| dast.kind(n) == NodeKind::Text)
    };
    if !list.iter().any(in_text) {
        return;
    }
    for d in list.iter_mut().filter(|d| in_text(d)) {
        let text = d.node.expect("a text");
        for n in NodeId::below(dast.len()).filter(|&n| dast.kind(n) == NodeKind::Element) {
            if dast.children(n).contains(&text) {
                d.node = Some(n);
                break;
            }
            let of = (dast.attrs(n)).find(|&a| dast.attr_children(a).contains(&text));
            if let Some(a) = of {
                d.node = Some(n);
                d.attribute = Some(dast.attr_name(a).to_string());
                break;
            }
        }
    }
}

/// Content of an answer or an award told to be of another type than is
/// compared is told so once: not again at what it holds, where that is of
/// another type than it (`<answer><booleanInput/><number>$b</number>`,
/// ANSWERS-1.3, #3665).
fn tell_content_once(dast: &Dast, list: &mut Vec<Diagnostic>) {
    let misfits: Vec<NodeId> = (list.iter())
        .filter(|d| matches!(d.code, "doenet-w0203" | "doenet-w0205"))
        .filter_map(|d| d.node)
        .collect();
    let holds_another = |n: NodeId| {
        dast.kind(n) == crate::dast::NodeKind::Element
            && dast.children(n).iter().any(|c| misfits.contains(c))
    };
    let outer: Vec<NodeId> = (misfits.iter().copied())
        .filter(|&n| holds_another(n))
        .collect();
    if outer.is_empty() {
        return;
    }
    for n in NodeId::below(dast.len()) {
        if dast.kind(n) != crate::dast::NodeKind::Element
            || !matches!(dast.str(n), "answer" | "award")
        {
            continue;
        }
        for c in dast.children(n).iter().filter(|c| outer.contains(c)) {
            list.retain(|d| {
                d.code != "doenet-w0203" || !d.node.is_some_and(|x| dast.children(*c).contains(&x))
            });
        }
    }
}

/// What is wrong with a choice a repeat gives is told at what the author
/// wrote, once for all the choices written for it; with a condition an
/// attribute is, at its element.
fn tell_at_originals(dast: &Dast, list: &mut Vec<Diagnostic>) {
    tell_content_once(dast, list);
    tell_at_owners(dast, list);
    for d in list.iter_mut() {
        let of = d.node.and_then(|n| dast.condition_owner(dast.original(n)));
        d.node = of.or(d.node);
    }
    if dast.choice_copies().is_none() {
        return;
    }
    let mut told: Vec<Diagnostic> = Vec::with_capacity(list.len());
    let mut of_copies: Vec<bool> = Vec::new();
    for mut d in std::mem::take(list) {
        let at = d.node.map(|n| dast.original(n));
        let copied = at != d.node;
        d.node = at;
        if let Some(k) = told.iter().position(|t| *t == d) {
            // Told of a copy first: the same once, whichever comes first.
            if copied || std::mem::take(&mut of_copies[k]) {
                continue;
            }
        }
        told.push(d);
        of_copies.push(copied);
    }
    *list = told;
}

/// Whether what `<choiceInput>` `input` has chosen is a tuple whatever a
/// reader chooses: one starts chosen, a reader can only choose another, and
/// every choice is a `<math>` written as a tuple (TYPES-2.1,
/// DIAGNOSTICS-2.9).
fn always_a_tuple(dast: &Dast, input: NodeId) -> bool {
    let tuple = |text: &str| {
        let Some(inner) = text
            .trim()
            .strip_prefix('(')
            .and_then(|t| t.strip_suffix(')'))
        else {
            return false;
        };
        let (mut depth, mut parts) = (0i32, 1);
        for c in inner.chars() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                ',' if depth == 0 => parts += 1,
                _ => {}
            }
            if depth < 0 {
                return false;
            }
        }
        depth == 0 && parts > 1
    };
    // Its content but what is blank, and the one element that is all of it.
    let content = |n: NodeId| {
        (dast.children(n).iter().copied())
            .filter(|&k| dast.kind(k) != NodeKind::Text || !dast.str(k).trim().is_empty())
    };
    let choices: Vec<NodeId> = content(input)
        .filter(|&k| dast.kind(k) == NodeKind::Element && dast.str(k) != "label")
        .collect();
    let literal = |n: NodeId, name: &str| {
        (dast.attr_peek(n, name)).and_then(|a| match dast.attr_children(a) {
            &[k] if dast.kind(k) == NodeKind::Text => Some(dast.str(k).trim()),
            _ => None,
        })
    };
    let starts = (literal(input, "preselectChoice"))
        .and_then(|k| k.parse::<usize>().ok())
        .is_some_and(|k| (1..=choices.len()).contains(&k))
        || (choices.iter()).any(|&c| {
            (dast.attr_peek(c, "preSelect")).is_some_and(|a| dast.attr_children(a).is_empty())
                || literal(c, "preSelect").is_some_and(|v| v.eq_ignore_ascii_case("true"))
        });
    starts
        && ["selectMultiple", "bindValueTo", "extend", "copy"]
            .iter()
            .all(|a| dast.attr_peek(input, a).is_none())
        && choices.iter().all(|&c| {
            let held: Vec<NodeId> = content(c).collect();
            dast.str(c) == "choice"
                && matches!(held[..], [m] if dast.kind(m) == NodeKind::Element
                    && dast.str(m) == "math"
                    && matches!(dast.children(m), &[k] if dast.kind(k) == NodeKind::Text
                        && tuple(dast.str(k))))
        })
}

/// An info at each tag made by an extend of what a reader types, which
/// may come to be no value of the tag's (REFERENCES-1.4, DIAGNOSTICS-2.9,
/// `doenet-i0053`): a `<number>` of a text input, or of a text, a case or
/// a group holding what one reads (`<number extend="$ti"/>`); a `<point>`,
/// a `<vector>` or an `<angle>` of a math input. One a diagnostic is at
/// already is told there.
fn made_from_what_is_typed(dast: &Dast, list: &mut Vec<Diagnostic>) {
    let mut extends: Vec<(NodeId, NodeId)> = Vec::new();
    for n in NodeId::below(dast.len()) {
        // A copy holds the value it was made with: no reader makes it
        // missing (COPIES-2.2).
        if dast.kind(n) == NodeKind::Element
            && matches!(dast.str(n), "number" | "point" | "vector" | "angle")
            && dast.copy_kind(n) == Some(CopyKind::Extend)
            && let Some(a) = dast.attr_peek(n, "extend")
            && let [m] = dast.attr_children(a)
            && dast.kind(*m) == NodeKind::Macro
            && !dast.macro_has_index(*m)
            && match dast.macro_path(*m) {
                [_] => true,
                // What a choice input has chosen, which starts as nothing.
                &[_, value] => {
                    dast.str(n) != "number" && dast.strings.get(value) == "selectedValue"
                }
                _ => false,
            }
        {
            extends.push((n, *m));
        }
    }
    // Most documents have no such extend: they pay nothing more here, not
    // even the map of names below.
    if extends.is_empty() {
        return;
    }
    let mut named: HashMap<&str, Vec<NodeId>> = HashMap::default();
    for n in NodeId::below(dast.len()) {
        if dast.kind(n) == NodeKind::Element
            && let Some(a) = dast.attr_peek(n, "name")
            && let [k] = dast.attr_children(a)
            && dast.kind(*k) == NodeKind::Text
        {
            named.entry(dast.str(*k).trim()).or_default().push(n);
        }
    }
    // Whether what `nodes` write reaches a text input, `depth` read
    // through: by its content, or a reference's.
    fn reaches_text_input(
        dast: &Dast,
        named: &HashMap<&str, Vec<NodeId>>,
        nodes: &[NodeId],
        depth: u32,
    ) -> bool {
        depth < 8
            && nodes.iter().any(|&n| match dast.kind(n) {
                NodeKind::Macro if !dast.macro_has_index(n) && dast.macro_path(n).len() == 1 => {
                    named
                        .get(dast.strings.get(dast.macro_path(n)[0]))
                        .is_some_and(|els| {
                            els.iter().any(|&e| {
                                dast.str(e) == "textInput"
                                    || (dast.str(e) == "text"
                                        && reaches_text_input(
                                            dast,
                                            named,
                                            dast.children(e),
                                            depth + 1,
                                        ))
                            })
                        })
                }
                NodeKind::Element if matches!(dast.str(n), "text" | "case" | "else" | "group") => {
                    reaches_text_input(dast, named, dast.children(n), depth + 1)
                }
                _ => false,
            })
    }
    let told: HashSet<NodeId> = list.iter().filter_map(|d| d.node).collect();
    for (n, m) in extends {
        if told.contains(&n) {
            continue;
        }
        let tag = dast.str(n);
        let Some([e]) = named
            .get(dast.strings.get(dast.macro_path(m)[0]))
            .map(Vec::as_slice)
        else {
            continue;
        };
        let source = dast.str(*e);
        if dast.macro_path(m).len() == 2 && source != "choiceInput" {
            continue;
        }
        // A fixed input takes nothing a reader types.
        let fixed = |e: NodeId| {
            dast.attr_peek(e, "fixed").is_some_and(|a| {
                !dast.attr_children(a).iter().all(|&k| {
                    dast.kind(k) == NodeKind::Text
                        && dast.str(k).trim().eq_ignore_ascii_case("false")
                }) || dast.attr_children(a).is_empty()
            })
        };
        if fixed(*e) {
            continue;
        }
        let what = match tag {
            "number"
                if source == "textInput"
                    || (matches!(source, "text" | "conditionalContent" | "group")
                        && reaches_text_input(dast, &named, dast.children(*e), 0)) =>
            {
                "no number"
            }
            "point" | "vector" if source == "choiceInput" && dast.macro_path(m).len() == 2 => {
                if always_a_tuple(dast, *e) {
                    continue;
                }
                "no tuple"
            }
            "point" | "vector" | "angle"
                if source == "mathInput" && dast.says_list(*e) != Some(true) =>
            {
                match tag {
                    "angle" => "no angle",
                    _ => "no tuple",
                }
            }
            _ => continue,
        };
        let written = dast.macro_written(m);
        list.push(Diagnostic::info(
            "doenet-i0053",
            Some(n),
            format!(
                "`${written}` holds what a reader enters: while that is {what}, this `<{tag}>` is missing"
            ),
        ));
    }
}

/// An info at each reference written in content that names what a case
/// of a `<conditionalContent>` with no `<else>` holds (`$x`, `$cc.x`): it
/// is a blank while no case is shown, decided at load (VALUES-1.2,
/// CHOICES-1.5, DIAGNOSTICS-2.9, `doenet-i0055`). One a tag is made from
/// has its own already, at the tag.
fn missing_without_case(dast: &Dast, plans: &Plans, list: &mut Vec<Diagnostic>) {
    // Only a reactive conditional can leave a reference blank: a document
    // with none (most) pays nothing here, not even the map of names below.
    if !plans.choices.iter().any(|d| d.reactive) {
        return;
    }
    let written_true = |a: AttrId| {
        let kids = dast.attr_children(a);
        !kids.is_empty()
            && kids.iter().all(|&k| dast.kind(k) == NodeKind::Text)
            && kids
                .iter()
                .map(|&k| dast.str(k))
                .collect::<String>()
                .trim()
                .eq_ignore_ascii_case("true")
    };
    // Elements by the name written on them, told by name: what a
    // condition reads, and what a reference starts from.
    let mut named: HashMap<&str, Vec<NodeId>> = HashMap::default();
    for n in NodeId::below(dast.len()) {
        if dast.kind(n) == NodeKind::Element
            && let Some(a) = dast.attr_peek(n, "name")
            && let [k] = dast.attr_children(a)
            && dast.kind(*k) == NodeKind::Text
        {
            named.entry(dast.str(*k).trim()).or_default().push(n);
        }
    }
    // Whether what `nodes` write is what a reader enters, or reads it,
    // `depth` read through.
    fn reads_input(
        dast: &Dast,
        named: &HashMap<&str, Vec<NodeId>>,
        nodes: &[NodeId],
        depth: u32,
    ) -> bool {
        depth < 8
            && nodes.iter().any(|&n| {
                if dast.kind(n) == NodeKind::Macro {
                    let first = dast.strings.get(dast.macro_path(n)[0]);
                    return named.get(first).is_some_and(|els| {
                        els.iter().any(|&e| {
                            let tag = dast.str(e);
                            tag.ends_with("Input")
                                || tag == "slider"
                                // A point's coordinate, which a drag sets.
                                || (tag == "point" && dast.macro_path(n).len() == 2)
                                || reads_input(dast, named, dast.children(e), depth + 1)
                        })
                    });
                }
                dast.kind(n) == NodeKind::Element
                    && reads_input(dast, named, dast.children(n), depth + 1)
            })
    }
    // What a `<select>` holds: a select always gives a pick, so what is
    // reached through one is never a no-else case's to tell.
    let mut in_select: HashSet<NodeId> = HashSet::default();
    for n in NodeId::below(dast.len()) {
        if dast.kind(n) == NodeKind::Element && dast.str(n) == "select" {
            let mut stack: Vec<NodeId> = dast.children(n).to_vec();
            while let Some(k) = stack.pop() {
                if in_select.insert(k) {
                    stack.extend_from_slice(dast.children(k));
                }
            }
        }
    }
    let through_select = |m: NodeId| {
        dast.macro_path(m).iter().any(|&w| {
            named.get(dast.strings.get(w)).is_some_and(|els| {
                els.iter()
                    .any(|&e| dast.str(e) == "select" || in_select.contains(&e))
            })
        })
    };
    // Whether what a reader enters may leave conditional `of` showing no
    // case.
    let may_show_none = |of: NodeId| {
        let conditions: Vec<Option<AttrId>> = std::iter::once(of)
            .filter(|&n| dast.attr_peek(n, "condition").is_some())
            .chain(
                (dast.children(of).iter().copied())
                    .filter(|&c| dast.kind(c) == NodeKind::Element && dast.str(c) == "case"),
            )
            .map(|n| dast.attr_peek(n, "condition"))
            .collect();
        !conditions.is_empty()
            && !conditions.iter().any(|c| c.is_none_or(written_true))
            && (conditions.iter().flatten())
                .any(|&a| reads_input(dast, &named, dast.attr_children(a), 0))
    };
    let mut told: HashSet<NodeId> = list.iter().filter_map(|d| d.node).collect();
    // A setting one gives is read as not written then (VALUES-1.7): an info
    // at the attribute, unless the element's planner told of it.
    for n in NodeId::below(dast.len()) {
        if dast.kind(n) != NodeKind::Element {
            continue;
        }
        for a in dast.attrs(n) {
            let &[m] = dast.attr_children(a) else {
                continue;
            };
            // As the author wrote it.
            let m = (dast.bound_to_cases(n))
                .filter(|_| dast.attr_name(a) == "bindValueTo")
                .unwrap_or(m);
            if dast.kind(m) != NodeKind::Macro || dast.macro_has_index(m) {
                continue;
            }
            let (&[of], attr) = (dast.macro_path(m), dast.attr_name(a)) else {
                continue;
            };
            let Some(&[of]) = named.get(dast.strings.get(of)).map(Vec::as_slice) else {
                continue;
            };
            if dast.str(of) != "conditionalContent"
                || dast.copy_kind(of).is_some()
                || !crate::components::attr_is_left_by_nothing(dast.str(n), attr)
                || !may_show_none(of)
                || list.iter().any(|d| {
                    d.node == Some(m)
                        || d.node == Some(n)
                            && (d.attribute.as_deref())
                                .is_some_and(|at| at.eq_ignore_ascii_case(attr))
                })
            {
                continue;
            }
            let mut info = Diagnostic::info(
                "doenet-i0055",
                Some(n),
                format!(
                    "`${}` names a `<conditionalContent>` with no `<else>`: while no case is shown, `{attr}` is read as if it weren't written.",
                    dast.macro_written(m)
                ),
            );
            info.attribute = Some(attr.to_string());
            list.push(info);
        }
    }
    // A condition beside one in it, written again with a false `<boolean>`
    // where no case is shown (VALUES-1.7, #5217).
    for n in NodeId::below(dast.len()) {
        let &[cases] = dast.children(n) else { continue };
        if dast.kind(n) != NodeKind::Element
            || dast.str(n) != "boolean"
            || dast.original(cases) == cases
            || told.contains(&n)
        {
            continue;
        }
        let of = (dast.children(cases).iter())
            .flat_map(|&case| dast.children(case))
            .flat_map(|&whole| dast.children(whole))
            .filter(|&&k| dast.str(k) == "boolean" && dast.children(k).is_empty())
            .map(|&k| dast.original(k))
            .find(|&k| dast.str(k) == "conditionalContent" && may_show_none(k));
        if of.is_some() {
            list.push(Diagnostic::info(
                "doenet-i0055",
                Some(n),
                "A `<conditionalContent>` in this `<boolean>` has no `<else>`: while no case is shown, it is read as if nothing were written there.".into(),
            ));
        }
    }
    // The attribute a reference is written in, with its element.
    let attr_of = |m: NodeId| {
        NodeId::below(dast.len())
            .filter(|&n| dast.kind(n) == NodeKind::Element)
            .find_map(|n| {
                (dast.attrs(n).find(|&a| dast.attr_children(a).contains(&m)))
                    .map(|a| (n, dast.attr_name(a)))
            })
    };
    // A list made from what a case holds, and a collect from it, whose
    // references are no plans of their own.
    let mut lists_told: Vec<String> = Vec::new();
    for n in NodeId::below(dast.len()) {
        if dast.kind(n) != NodeKind::Element || told.contains(&n) {
            continue;
        }
        let (attr, code) = match dast.str(n) {
            "collect" => ("from", "doenet-w0072"),
            "list" if dast.copy_kind(n) == Some(CopyKind::Extend) => ("extend", "doenet-i0055"),
            _ => continue,
        };
        let Some(&[m]) = dast.attr_peek(n, attr).map(|a| dast.attr_children(a)) else {
            continue;
        };
        if dast.kind(m) != NodeKind::Macro || dast.macro_has_index(m) || through_select(m) {
            continue;
        }
        let &[of, held] = dast.macro_path(m) else {
            continue;
        };
        let Some(&[of]) = named.get(dast.strings.get(of)).map(Vec::as_slice) else {
            continue;
        };
        let holds = named
            .get(dast.strings.get(held))
            .is_some_and(|els| els.iter().any(|&e| holds_node(dast, of, e)));
        if dast.str(of) != "conditionalContent" || dast.copy_kind(of).is_some() || !holds {
            continue;
        }
        if !may_show_none(of) {
            continue;
        }
        let written = dast.macro_written(m);
        // The parse reads `$l` of such a list as one more, unnamed and made
        // from the same: it is told at the list.
        if dast.attrs(n).count() == 1 && lists_told.contains(&written) {
            continue;
        }
        lists_told.push(written.clone());
        told.extend([n, m]);
        list.push(Diagnostic::info(
            code,
            Some(n),
            match code {
                "doenet-w0072" => format!(
                    "`${written}` names what a case holds: while no case is shown, this `<collect>` finds no source and gathers nothing."
                ),
                _ => format!(
                    "`${written}` names what a case holds, and the `<conditionalContent>` has no `<else>`: while no case is shown, this `<list>` holds a blank."
                ),
            },
        ));
    }
    let mut blanks: HashSet<NodeId> = HashSet::default();
    let through_names = plans.refs.iter().filter_map(|r| {
        r.steps.iter().find_map(|s| match s {
            Step::Iface(cid, path) if !path.is_empty() => Some((r.node, *cid)),
            _ => None,
        })
    });
    let shown_blank = (plans.choices.iter()).filter_map(|c| c.by_index.as_ref()?.no_case);
    for (m, cid) in through_names.chain(shown_blank) {
        if m.is_none() || dast.kind(m) != NodeKind::Macro || told.contains(&m) {
            continue;
        }
        let def = &plans.choices[cid.index()];
        // What an extend or a copy shows is its source's to tell; the
        // conditional read whole is the case shown's items, none then.
        let from_extend = named
            .get(dast.strings.get(dast.macro_path(m)[0]))
            .is_some_and(|els| {
                els.iter().any(|&e| {
                    dast.attr_peek(e, "extend").is_some()
                        || dast.attr_peek(e, "copy").is_some()
                        || (dast.macro_path(m).len() == 1 && dast.str(e) == "conditionalContent")
                })
            });
        // One the compiler wrote (`$..=31`) names no written element.
        if !named.contains_key(dast.strings.get(dast.macro_path(m)[0]))
            || !def.reactive
            || def.conditions.iter().any(|c| c.is_none_or(written_true))
            || !def
                .conditions
                .iter()
                .flatten()
                .any(|&a| reads_input(dast, &named, dast.attr_children(a), 0))
            || from_extend
            || through_select(m)
        {
            continue;
        }
        // Nor does an award's own comparison with the input a case holds.
        if dast.names_a_held_input(m) {
            continue;
        }
        let written = dast.macro_written(m);
        let at = match attr_of(m) {
            None => m,
            // What a tag is made from, at the tag; a copy holds the value
            // it was made with (COPIES-2.2). One in a case of another
            // conditional may show whenever that does.
            Some((n, "extend")) => {
                let at = plans.templates[def.at.0.index()].row(def.at.1).node;
                if NodeId::below(dast.len()).any(|c| {
                    dast.kind(c) == NodeKind::Element
                        && dast.str(c) == "conditionalContent"
                        && c != at
                        && holds_node(dast, c, at)
                }) {
                    continue;
                }
                n
            }
            // What an action does then is the action's, a repeat over none
            // makes none, and a condition is false.
            Some((_, "from" | "copy" | "copyWithState" | "bindValueTo" | "for" | "condition")) => {
                continue;
            }
            // A link leads nowhere then, which the reader sees (ref.link).
            Some((n, "to")) if dast.str(n) == "ref" => continue,
            Some((n, _)) if matches!(dast.str(n), "updateValue" | "callAction" | "triggerSet") => {
                continue;
            }
            Some(_) => m,
        };
        if !told.insert(at) {
            continue;
        }
        told.insert(m);
        list.push(Diagnostic::info(
            "doenet-i0055",
            Some(at),
            format!(
                "`${written}` names what a case holds, and the `<conditionalContent>` has no `<else>`: while no case is shown, it is a blank."
            ),
        ));
        blanks.insert(at);
    }
    // An index into the one list a select picks, which an option names so.
    for m in NodeId::below(dast.len()) {
        if dast.kind(m) != NodeKind::Macro || !dast.macro_has_index(m) || told.contains(&m) {
            continue;
        }
        let &[name] = dast.macro_path(m) else {
            continue;
        };
        let Some(&[of]) = named.get(dast.strings.get(name)).map(Vec::as_slice) else {
            continue;
        };
        let picks_it = dast.str(of) == "select"
            && dast.attr_peek(of, "numToSelect").is_none()
            && (dast.children(of).iter().flat_map(|&o| dast.children(o)))
                .any(|k| blanks.contains(k));
        if !picks_it || attr_of(m).is_some() {
            continue;
        }
        told.insert(m);
        list.push(Diagnostic::info(
            "doenet-i0055",
            Some(m),
            format!(
                "`${}` is an item of what a case holds, and the `<conditionalContent>` has no `<else>`: while no case is shown, it is a blank.",
                dast.macro_written(m)
            ),
        ));
    }
}

/// Whether `inner` is written in `n`, at any depth.
fn holds_node(dast: &Dast, n: NodeId, inner: NodeId) -> bool {
    let mut todo = dast.children(n).to_vec();
    while let Some(k) = todo.pop() {
        if k == inner {
            return true;
        }
        todo.extend_from_slice(dast.children(k));
    }
    false
}

/// The check's warnings `found` added to `list`, the planners': an index
/// that may name nothing has one info, the planners' where they gave
/// one, which says why (DIAGNOSTICS-2.4).
fn extend_with_checks(list: &mut Vec<Diagnostic>, found: Vec<Diagnostic>) {
    const MAY_NAME_NOTHING: &str = "doenet-i0054";
    let told: Vec<Option<NodeId>> = (list.iter())
        .filter(|d| d.code == MAY_NAME_NOTHING)
        .map(|d| d.node)
        .collect();
    list.extend(
        found
            .into_iter()
            .filter(|w| w.code != MAY_NAME_NOTHING || !told.contains(&w.node)),
    );
}

/// A graphical object's `styleNumber` given by a reference to a value the
/// DoenetML gives as 0, which nothing writes: decided by the DoenetML, a
/// warning at the attribute, the 0 read as if it weren't written (ADR
/// 0126, decision 5; DIAGNOSTICS-2.2). One the document can change is no
/// diagnostic.
fn style_zero_warnings(plans: &Plans, list: &mut Vec<Diagnostic>) {
    for z in &plans.style_zero {
        let Some(tpl) = plans.templates.get(z.template.index()) else {
            continue;
        };
        let Some(el) = tpl.sealed.elems.get(z.elem.index()) else {
            continue;
        };
        let attrs = tpl
            .checked
            .attrs
            .get(el.slot_off.index() + z.port)
            .copied()
            .unwrap_or_default();
        if attrs.has(PortAttrs::WRITABLE) {
            continue;
        }
        if z.weight {
            let message = crate::components::containers::check_work::UNUSED_WEIGHT;
            let d = Diagnostic::warning("doenet-w0254", Some(z.node), message.into());
            if !list.iter().any(|w| w.node == d.node && w.code == d.code) {
                list.push(d);
            }
            continue;
        }
        let mut d = Diagnostic::warning(
            "doenet-i0048",
            Some(z.node),
            "Invalid value `0` for attribute `styleNumber`, using value `1`".into(),
        );
        d.attribute = Some("styleNumber".to_string());
        d.args = crate::diagnostics::texts(vec![
            ("value", "0".to_string()),
            ("attribute", "styleNumber".to_string()),
            ("default", "1".to_string()),
        ]);
        if !list.iter().any(|w| w.node == d.node && w.code == d.code) {
            list.push(d);
        }
    }
}

/// A cycle through an element made from a reference is marked at that
/// reference, not at the element (DIAGNOSTICS-2.5, #5233), once.
fn cycles_at_references(dast: &Dast, list: &mut Vec<Diagnostic>) {
    let is_cycle = |d: &Diagnostic| d.kind == Kind::Error && d.code == "doenet-e0005";
    for d in list.iter_mut().filter(|d| is_cycle(d)) {
        if let Some(n) = d.node.filter(|&n| n != NodeId::NONE) {
            d.node = Some(extend_reference(dast, n));
        }
    }
    let mut seen = HashSet::default();
    list.retain(|d| !is_cycle(d) || d.node.is_none() || seen.insert((d.node, d.message.clone())));
}

/// A collect that gathers what shows it, read by a reference that has an
/// error of its own (an index into it the core doesn't take): an error at
/// each other reference on the way round too (NAMES-1.7, DIAGNOSTICS-2.5,
/// #5547).
fn collects_of_themselves(dast: &Dast, list: &mut Vec<Diagnostic>) {
    let mut told: HashSet<NodeId> = (list.iter())
        // A type mix is raised to an error later.
        .filter(|d| d.kind == Kind::Error || d.code == "doenet-w0203")
        .filter_map(|d| d.node)
        .collect();
    if told.is_empty() {
        return;
    }
    let collects: Vec<NodeId> = NodeId::below(dast.len())
        .filter(|&n| dast.kind(n) == NodeKind::Element && dast.str(n) == "collect")
        .collect();
    if collects.is_empty() {
        return;
    }
    // Each name the document writes once, with its element.
    let mut named: HashMap<&str, Option<NodeId>> = HashMap::default();
    for n in NodeId::below(dast.len()) {
        if dast.kind(n) == NodeKind::Element
            && let Some(a) = dast.attr_peek(n, "name")
            && let [t] = dast.attr_children(a)
            && dast.kind(*t) == NodeKind::Text
        {
            (named.entry(dast.str(*t).trim()))
                .and_modify(|e| *e = None)
                .or_insert(Some(n));
        }
    }
    let failed = told.clone();
    for n in collects {
        let Some(&[from]) = dast.attr_peek(n, "from").map(|a| dast.attr_children(a)) else {
            continue;
        };
        if dast.kind(from) != NodeKind::Macro {
            continue;
        }
        let mut way = GatheredWay {
            dast,
            named: &named,
            failed: &failed,
            to: from,
            path: vec![from],
            seen: HashSet::default(),
        };
        if !way.collect_comes_back(n, None) || !way.path.iter().any(|m| told.contains(m)) {
            continue;
        }
        let error = Error::Cycle(format!("<{}>", dast.str(n)));
        for m in way.path {
            if told.insert(m) {
                list.push(Diagnostic::error(Some(m), &error));
            }
        }
    }
}

/// The way from a collect, through what it gathers, back to its `from`.
struct GatheredWay<'a> {
    dast: &'a Dast,
    named: &'a HashMap<&'a str, Option<NodeId>>,
    /// What has an error: an element that does shows nothing, so no way
    /// goes through it (DIAGNOSTICS-2.4).
    failed: &'a HashSet<NodeId>,
    /// The reference the way starts from and comes back to.
    to: NodeId,
    path: Vec<NodeId>,
    seen: HashSet<(NodeId, Option<&'a str>)>,
}

impl<'a> GatheredWay<'a> {
    /// Whether collect `n` gathers, through the reference it writes, what
    /// comes back: of type `want` alone, where that is what is gathered from
    /// it, as deep as [`Self::PAST`] references.
    fn collect_comes_back(&mut self, n: NodeId, want: Option<&'a str>) -> bool {
        let d = self.dast;
        let reference = |name: &str| match d.attr_peek(n, name).map(|a| d.attr_children(a)) {
            Some(&[m]) if d.kind(m) == NodeKind::Macro => Some(m),
            _ => None,
        };
        let Some(from) = reference("from") else {
            return reference("extend").is_some_and(|m| self.through(m, want));
        };
        let Some(&[ty]) = d.attr_peek(n, "componentType").map(|a| d.attr_children(a)) else {
            return false;
        };
        let ty = d.str(ty).trim();
        if d.kind(from) != NodeKind::Macro || want.is_some_and(|w| !w.eq_ignore_ascii_case(ty)) {
            return false;
        }
        // The start, whose own reference is where the way ends.
        if from == self.to && self.path.len() == 1 && self.seen.is_empty() {
            return self.named_by(from, Some(ty));
        }
        self.through(from, Some(ty))
    }

    /// More references on a way than any document has.
    const PAST: usize = 64;

    /// Whether the way through reference `m` comes back, what it names
    /// gathered from for components of type `want`, or shown whole.
    fn through(&mut self, m: NodeId, want: Option<&'a str>) -> bool {
        if m == self.to {
            return true;
        }
        if self.path.len() > Self::PAST {
            return false;
        }
        self.path.push(m);
        if self.named_by(m, want) {
            return true;
        }
        self.path.pop();
        false
    }

    fn named_by(&mut self, m: NodeId, want: Option<&'a str>) -> bool {
        let &[name] = self.dast.macro_path(m) else {
            return false;
        };
        let Some(&Some(x)) = self.named.get(self.dast.strings.get(name).trim()) else {
            return false;
        };
        self.seen.insert((m, want)) && self.within(x, want)
    }

    fn within(&mut self, n: NodeId, want: Option<&'a str>) -> bool {
        let d = self.dast;
        match d.kind(n) {
            NodeKind::Macro => self.through(n, want),
            NodeKind::Element if self.failed.contains(&n) => false,
            NodeKind::Element if d.str(n) == "collect" => self.collect_comes_back(n, want),
            NodeKind::Element => {
                // A value takes a value, and holds none of what it names.
                let of_values = ComponentType::from_tag(d.str(n))
                    .is_some_and(|ty| crate::components::PropType::Is(ty).value_kind().is_some());
                if of_values && want.is_some() {
                    return false;
                }
                // One of that type is gathered with all it holds.
                let want = want.filter(|w| !w.eq_ignore_ascii_case(d.str(n)));
                let extended = d
                    .attrs(n)
                    .filter(|&a| crate::dast::is_extend_attr(d.attr_name(a)))
                    .flat_map(|a| d.attr_children(a).iter().copied());
                let held: Vec<NodeId> = extended.chain(d.children(n).iter().copied()).collect();
                held.into_iter().any(|k| self.within(k, want))
            }
            _ => false,
        }
    }
}

/// A misplaced child with an error of its own (a reference that names
/// nothing, in an `<hr>`) has that alone (DIAGNOSTICS-2.4), and one both the
/// lint and outlining find is told of once (#5991).
fn misplaced_beside_no_error(list: &mut Vec<Diagnostic>) {
    const MISPLACED: &str = "doenet-w0107";
    if !list.iter().any(|d| d.code == MISPLACED) {
        return;
    }
    let failed: Vec<Option<NodeId>> = (list.iter())
        .filter(|d| d.kind == Kind::Error && d.code != MISPLACED && d.attribute.is_none())
        .map(|d| d.node)
        .collect();
    list.retain(|d| d.code != MISPLACED || d.kind == Kind::Error || !failed.contains(&d.node));
    let mut told = crate::fx::HashSet::default();
    list.retain(|d| d.code != MISPLACED || told.insert((d.node, d.message.clone())));
}

/// An error or a warning at a reference names it as written, so an author
/// finds it (#3045): one whose message quotes only part of it (`$cc` for
/// `$cc[1]`, `$x.value` for `$cc.x.value`) is told where it is.
fn quote_references(dast: &Dast, list: &mut [Diagnostic]) {
    for d in list {
        if !matches!(d.kind, Kind::Error | Kind::Warning) {
            continue;
        }
        // A diagnostic of no node in particular (NONE) quotes nothing.
        let Some(node) = d
            .node
            .filter(|&n| n != NodeId::NONE && dast.kind(n) == NodeKind::Macro)
        else {
            continue;
        };
        let written = dast.reference_written(node);
        quote_whole(d, &written);
        if !d.message.contains(&written) {
            d.message = format!("{} (at `{written}`)", d.message.trim_end());
        }
    }
}

/// The values of a refusal this core words itself, in hundreds of places
/// (`cells-unsupported`, `cells-banned`): the catalog's entry says no more
/// than what is refused, the attribute, the reference, the copy or the tag it
/// is reported at; one with a `reason` of its own (`Error::UnsupportedFor`)
/// advises. A warning has made it all the same, with a blank.
fn say_what_is_refused(dast: &Dast, list: &mut [Diagnostic]) {
    for d in list {
        if !matches!(d.code, "cells-unsupported" | "cells-banned") {
            continue;
        }
        let given = d.args.contains_key("reason");
        if !given && !d.args.is_empty() {
            continue;
        }
        let mut args = Vec::new();
        let node = d.node.filter(|&n| n != NodeId::NONE);
        let reason = match node.map(|n| (n, dast.kind(n))) {
            Some((n, NodeKind::Macro)) => {
                args.push(("reference", dast.reference_written(n)));
                "reference"
            }
            Some((n, NodeKind::Element)) => {
                args.push(("componentType", dast.str(n).to_string()));
                let copied = dast
                    .attrs(n)
                    .filter(|&a| crate::dast::is_extend_attr(dast.attr_name(a)))
                    .flat_map(|a| dast.attr_children(a).iter().copied())
                    .find(|&c| dast.kind(c) == NodeKind::Macro);
                if let Some(attribute) = &d.attribute {
                    args.push(("attribute", attribute.clone()));
                }
                if let Some(m) = copied {
                    args.push(("reference", dast.reference_written(m)));
                }
                if d.kind == Kind::Warning {
                    "blank"
                } else if d.attribute.is_some() {
                    "attribute"
                } else if copied.is_some() {
                    "copy"
                } else {
                    "tag"
                }
            }
            _ => "other",
        };
        if !given {
            args.push(("reason", reason.to_string()));
        }
        d.args.extend(crate::diagnostics::texts(args));
    }
}

/// A blank written in a `<math>` an input or an action writes to is an
/// info, not a warning: the value can change (DIAGNOSTICS-2.2, #3509). So
/// is one at a `<number>` whose content is such a math.
fn blanks_written_to_are_infos(dast: &Dast, list: &mut [Diagnostic], written: &HashSet<NodeId>) {
    if written.is_empty() {
        return;
    }
    for d in list {
        let Some(node) = d.node else { continue };
        let at_written = match d.code {
            crate::compile::ir::expr::MISSING_OPERAND => written.contains(&node),
            crate::compile::ir::expr::NUMBER_OF_BLANK => {
                dast.children(node).iter().any(|k| written.contains(k))
            }
            crate::diagnostics::CREDIT_NOT_A_NUMBER => dast
                .attr_peek(node, "credit")
                .is_some_and(|a| written.iter().any(|&w| dast.names_alone(a, w))),
            _ => false,
        };
        if at_written && d.kind == crate::diagnostics::Kind::Warning {
            d.kind = crate::diagnostics::Kind::Info;
        }
    }
}

/// The styles of `dast`, settled from the source alone (ADR 0084), and what
/// reading them finds into `list`: the same finding read off a table and
/// the tables inheriting it is one diagnostic.
fn settle_styles(dast: &Dast, list: &mut Vec<Diagnostic>) -> crate::style::StyleTables {
    let mut found = diagnostics::Sink::new();
    let styles = crate::style::settle(dast, &Default::default(), &mut found);
    let mut seen = crate::fx::HashSet::default();
    list.extend(
        found
            .into_found()
            .into_iter()
            .filter(|d| seen.insert((d.code, d.node, d.message.clone()))),
    );
    let mut found = diagnostics::Sink::new();
    crate::style::prefigure_style_warnings(dast, &styles, &mut found);
    list.extend(found.into_found());
    styles
}

/// Writes a reference to a `<shortDescription>` or a `<label>` that acts as
/// one where it stands as that.
fn write_named_refs(dast: &mut Dast) {
    dast.write_refs_as(
        "shortDescription",
        &stages::outline::description_refs(dast, "shortDescription"),
        |d, n| stages::lint::short_description_acts(d.str(n)),
    );
    dast.write_refs_as(
        "label",
        &stages::outline::description_refs(dast, "label"),
        stages::lint::label_acts,
    );
}

/// Every diagnostic of the document, from the DAST alone: the same list a
/// load reports, at any seed, count or state.
pub fn diagnose(dast: &Dast) -> Vec<Diagnostic> {
    let as_a_load = Switches {
        check_cycles: true,
        classify: true,
        prune: true,
        fold: true,
        share: true,
    };
    compile_listing(dast.clone(), as_a_load, HostSettings::default()).0
}

/// An attribute an extend can't write is refused whatever its value, so a
/// value it doesn't take has no error of its own (`format="new"`,
/// DIAGNOSTICS-2.4, #5970).
fn refused_whatever_its_value(list: &mut Vec<Diagnostic>) {
    let refused: Vec<(Option<NodeId>, Option<String>)> = (list.iter())
        .filter(|d| d.code == "doenet-e0056" && d.attribute.is_some())
        .map(|d| (d.node, d.attribute.clone()))
        .collect();
    if !refused.is_empty() {
        list.retain(|d| {
            d.code != "cells-bad-keyword" || !refused.contains(&(d.node, d.attribute.clone()))
        });
    }
}

/// A position read from what a reader enters is said once at its place
/// (DIAGNOSTICS-2.4): where another diagnostic is at the element itself
/// (an array that isn't coordinates, content `x` overrides, a tail of
/// another dimension), at the same attribute, or at a reference written
/// there (an index past the end), it says what the reader could cause,
/// and the position's info is left out (DIAGNOSTICS-2.9, #5180). An
/// accessibility warning is about something else. So is how many entries a
/// reader has typed, where the position is one of them (`$i[1]` of a list
/// input, #5779): the one there may be no coordinates.
fn one_position_info_at_a_place(dast: &Dast, list: &mut Vec<Diagnostic>) {
    const POSITION: &str = "cells-position-from-input";
    if !list.iter().any(|d| d.code == POSITION) {
        return;
    }
    let told =
        |d: &Diagnostic| d.code != POSITION && d.kind != crate::DiagnosticKind::Accessibility;
    // Another at the element itself, or at the same attribute.
    let elements: crate::fx::HashSet<(Option<NodeId>, Option<String>)> = list
        .iter()
        .filter(|d| told(d))
        .map(|d| (d.node, d.attribute.clone()))
        .collect();
    let mut places: crate::fx::HashSet<(Option<NodeId>, Option<String>)> =
        crate::fx::HashSet::default();
    let names = Names::default();
    // One at a reference written there (`$l[$i]` in its content, `$cc.x`
    // in its `x`) is at the place too.
    for d in list.iter().filter(|d| d.code == POSITION) {
        let Some(n) = d.node else { continue };
        let inside: Vec<NodeId> = match &d.attribute {
            Some(name) => dast
                .attr(n, name)
                .map(|a| dast.attr_children(a).to_vec())
                .unwrap_or_default(),
            None => dast.children(n).to_vec(),
        };
        if elements.contains(&(d.node, None))
            || elements.contains(&(d.node, d.attribute.clone()))
            || list.iter().any(|o| {
                told(o)
                    && o.node.is_some_and(|m| {
                        inside.contains(&m)
                            && !(o.code == "doenet-i0054" && names_a_typed_entry(dast, &names, m))
                    })
            })
        {
            places.insert((d.node, d.attribute.clone()));
        }
    }
    list.retain(|d| d.code != POSITION || !places.contains(&(d.node, d.attribute.clone())));
}

/// Whether macro `m` names, by an index, an entry of a list input, or of a
/// list holding one and nothing else.
fn names_a_typed_entry(dast: &Dast, names: &Names, m: NodeId) -> bool {
    let mut m = m;
    for _ in 0..8 {
        let &[name] = dast.macro_path(m) else {
            return false;
        };
        let Some(e) = names.only(dast, dast.strings.get(name).trim()) else {
            return false;
        };
        if ComponentType::from_tag(dast.str(e)).is_some_and(ComponentType::is_input) {
            return dast.says_list(e) == Some(true);
        }
        let mut content = (dast.children(e).iter().copied())
            .filter(|&n| dast.kind(n) != NodeKind::Text || !dast.str(n).trim().is_empty());
        m = match (content.next(), content.next()) {
            (Some(n), None)
                if crate::dast::list_actions::is_list(dast.str(e)) && dast.is_macro(n) =>
            {
                n
            }
            _ => return false,
        };
    }
    false
}

/// The input signature of `dast`, read off the template graph's
/// definitions (ADR 0032 step 8, ADR 0035), after the check's resolve,
/// cycle check and define. Every key goes through `rename`.
pub(crate) fn signature_renamed(
    dast: &Dast,
    rename: &dyn Fn(&str) -> String,
) -> Result<crate::compile::compare::signature::Signature> {
    dast.check_references()?;
    // As a load reads it: the document that is saved and graded.
    let mut dast = dast.clone();
    write_as_compiled(&mut dast);
    let (_, signature) = plan_and_check(
        &dast,
        &mut Vec::new(),
        true,
        HostSettings::default(),
        |dast, plans| {
            let compiled = CompiledRef { dast, plans };
            let mut g = graph::template_graph_with_parents(compiled)?;
            graph::check_cycles(&g, compiled)?;
            let defined = graph::define(&mut g, compiled)?;
            let mut constants = graph::Constants::for_choices(&g, &defined, compiled);
            let picks = graph::check_choices(&g, &mut constants, compiled)?;
            Ok(graph::sign(&g, &defined, compiled, &picks, rename))
        },
    )?;
    Ok(signature)
}

/// Each constant port's range as the check's evaluator finds it (ADR
/// 0037), by template and template slot, for a compile that checked.
#[cfg(feature = "testing")]
pub(crate) fn constant_ranges(
    compiled: CompiledRef<'_>,
) -> Vec<(TemplateId, TemplateSlot, crate::program::Range)> {
    let checked = |f: Failure| -> ! { panic!("a compile that checked failed: {}", f.error) };
    let mut g = graph::template_graph_checked(compiled).unwrap_or_else(|f| checked(f));
    let defined = graph::define(&mut g, compiled).unwrap_or_else(|f| checked(f));
    graph::Constants::new(&g, &defined, compiled).port_ranges()
}

/// The reference `d` sends for its message's blank, which can be a part of
/// `written` (`$cc` of `$cc[1]`) or a tag, is it whole (DIAGNOSTICS-2.3).
fn quote_whole(d: &mut Diagnostic, written: &str) {
    if let Some(crate::diagnostics::Arg::Text(shown)) = d.args.get_mut("reference")
        && (shown.starts_with('<') || written.contains(shown.trim_start_matches('$')))
    {
        *shown = written.to_string();
    }
}

/// Each refusal of this core's own (a `cells-` code) that boxes a tag made
/// from a reference names the tag and the reference as written
/// (DIAGNOSTICS-2.3, #4730), before why it can't be built.
fn name_what_copies_are_of(dast: &Dast, errors: &mut [Diagnostic]) {
    for d in errors {
        let Some(n) = d.node else { continue };
        if d.kind != Kind::Error
            || !d.code.starts_with("cells-")
            || d.attribute.is_some()
            || dast.kind(n) != NodeKind::Element
        {
            continue;
        }
        let Some(m) = dast
            .attrs(n)
            .filter(|&a| crate::dast::is_extend_attr(dast.attr_name(a)))
            .flat_map(|a| dast.attr_children(a).iter().copied())
            .find(|&c| dast.kind(c) == NodeKind::Macro)
        else {
            continue;
        };
        let of = format!("${}", dast.macro_written(m));
        quote_whole(d, &of);
        let tag = format!("<{}>", dast.str(n));
        if !(d.message.contains(&of) && d.message.contains(&tag)) {
            d.message = format!("the `{tag}` made from `{of}` can't be built: {}", d.message);
        }
    }
}

/// The `<answer>`s of `plans` that stand as an error for what the author
/// wrote (each error at or inside it a `doenet-` one), which are no scored
/// items; one this core alone refuses (`cells-`) is, and earns nothing, so
/// that the lost question shows (#4818).
fn unscored_answers<'d, I: Iterator<Item = &'d Diagnostic>>(
    dast: &Dast,
    plans: &Plans,
    errors: &dyn Fn() -> I,
) -> HashSet<NodeId> {
    let refused = plans
        .templates
        .iter()
        .flat_map(|t| t.view().rows())
        .filter(|el| el.component_type.plays(Role::Refused))
        .map(|el| el.node)
        .filter(|&n| !n.is_none() && dast.str(n) == "answer");
    refused
        .filter(|&answer| {
            let mut inside: HashSet<NodeId> = HashSet::default();
            let mut next = vec![answer];
            while let Some(n) = next.pop() {
                if inside.insert(n) {
                    next.extend(dast.children(n));
                    next.extend(dast.attrs(n).flat_map(|a| dast.attr_children(a)));
                }
            }
            let mut authors = false;
            for d in errors() {
                if d.kind == Kind::Error && d.node.is_some_and(|n| inside.contains(&n)) {
                    if !d.code.starts_with("doenet-") {
                        return false;
                    }
                    authors = true;
                }
            }
            authors
        })
        .collect()
}

/// The `<answer>`s of `plans` made from what names nothing: an error of the
/// author's (`doenet-`) at the reference its `extend`, `copy` or
/// `copyWithState` writes, so each of its props is the missing value. It
/// is lost for what the author wrote, as a refused one is (DIAGNOSTICS-2.5,
/// #4818).
fn answers_made_of_nothing<'d, I: Iterator<Item = &'d Diagnostic>>(
    dast: &Dast,
    plans: &Plans,
    errors: &dyn Fn() -> I,
) -> Vec<NodeId> {
    let mut out = Vec::new();
    let answers = plans
        .templates
        .iter()
        .flat_map(|t| t.view().rows())
        .map(|el| el.node)
        .filter(|&n| !n.is_none() && dast.str(n) == "answer");
    for answer in answers {
        let at: HashSet<NodeId> = ["extend", "copy", "copyWithState"]
            .iter()
            .filter_map(|a| dast.attr_peek(answer, a))
            .flat_map(|a| dast.attr_children(a).iter().copied())
            .collect();
        if !at.is_empty()
            && errors().any(|d| {
                d.kind == Kind::Error
                    && d.code.starts_with("doenet-")
                    && d.node.is_some_and(|n| at.contains(&n))
            })
        {
            out.push(answer);
        }
    }
    out
}

/// Drops the error at a reference whose name is written only in choices in
/// error, which make nothing they hold: it reads a box, and says nothing
/// more (DIAGNOSTICS-2.4, #3894).
fn drop_names_in_boxes(dast: &Dast, boxed: &HashSet<NodeId>, errors: &mut Vec<Diagnostic>) {
    let unknown = |d: &Diagnostic| {
        (d.node).filter(|&n| {
            matches!(d.code, "doenet-e0104" | "doenet-w0104" | "doenet-w0191")
                && dast.kind(n) == NodeKind::Macro
        })
    };
    if !errors.iter().any(|d| unknown(d).is_some()) {
        return;
    }
    // A cycle through a branch's `copy` is marked at the reference there.
    let cycles: HashSet<NodeId> = (errors.iter())
        .filter(|d| d.code == "doenet-e0005")
        .filter_map(|d| d.node)
        .collect();
    let choices: Vec<NodeId> = dast
        .elements()
        .filter(|&n| {
            matches!(dast.str(n), "select" | "conditionalContent")
                && (boxed.contains(&n) || uncounted::branch_copies(dast, &cycles, n))
        })
        .collect();
    if choices.is_empty() {
        return;
    }
    let mut held: HashSet<NodeId> = HashSet::default();
    let mut stack: Vec<NodeId> = (choices.iter())
        .flat_map(|&n| dast.children(n).iter().copied())
        .collect();
    while let Some(n) = stack.pop() {
        if held.insert(n) {
            stack.extend(dast.children(n).iter().copied());
        }
    }
    // Every name of the path is written, the last in a box alone.
    let in_a_box = |m: NodeId| {
        let path = dast.macro_path(m);
        path.iter().enumerate().all(|(i, &name)| {
            let name = dast.strings.get(name).trim();
            let mut of = dast
                .elements()
                .filter(|&n| dast.written_name(n) == Some(name));
            let found = of.next();
            found.is_some()
                && (i + 1 < path.len() || found.into_iter().chain(of).all(|n| held.contains(&n)))
        })
    };
    errors.retain(|d| !unknown(d).is_some_and(in_a_box));
}

/// [`plan_until_checked`], with what `check` found on the plan it returns.
/// Only this is generic, so the compile's loop is built once.
fn plan_and_check<T>(
    dast: &Dast,
    errors: &mut Vec<Diagnostic>,
    share: bool,
    host: HostSettings,
    mut check: impl FnMut(&Dast, &mut Plans) -> std::result::Result<T, Failure>,
) -> Result<(Plans, T)> {
    let mut found = None;
    let plans = plan_until_checked(dast, errors, share, host, &mut |dast, plans| {
        found = Some(check(dast, plans)?);
        Ok(())
    })?;
    Ok((
        plans,
        found.expect("the plans returned are ones that checked"),
    ))
}

/// What checks a plan, and fails on the element to box.
type Check<'a> = &'a mut dyn FnMut(&Dast, &mut Plans) -> std::result::Result<(), Failure>;

/// [`plan_and_check_counting`], with what a wrapper holds that isn't counted
/// told first ([`uncounted`]): what holds nothing, and, once a compile has
/// found them, what is in error beside another component. Where that finds
/// more, or less, the document is compiled again with it, and only the last
/// compile's errors are given.
fn plan_until_checked(
    dast: &Dast,
    errors: &mut Vec<Diagnostic>,
    share: bool,
    host: HostSettings,
    check: Check<'_>,
) -> Result<Plans> {
    let given = errors.len();
    let mut found = uncounted::uncounted(dast, &HashSet::default(), &HashSet::default());
    let mut counted: HashSet<NodeId> = HashSet::default();
    // Each time finds what the one before hid, so a few do.
    for _ in 0..6 {
        let (plans, boxed) =
            plan_and_check_counting(dast, errors, share, host.clone(), &found, check)?;
        let mut in_error = boxed;
        in_error.extend(
            (errors.iter())
                .filter(|d| d.kind == Kind::Error)
                .filter_map(|d| d.node)
                .filter(|&n| dast.kind(n) == NodeKind::Macro),
        );
        counted.extend(found.not_in_error(dast, &in_error));
        let now = uncounted::uncounted(dast, &in_error, &counted);
        if now == found {
            return Ok(plans);
        }
        errors.truncate(given);
        found = now;
    }
    let (plans, _) = plan_and_check_counting(dast, errors, share, host, &found, check)?;
    Ok(plans)
}

/// The compile's loop: plan `dast`, boxing every element that fails where
/// it fails; then run `check` on the plan. An element `check` fails on, or
/// a failure no element could carry, is boxed and the plan made again;
/// the elements sealing's type checks fail on are boxed together.
/// Each box is an error in `errors`, and the planners' warnings of the
/// plan that checked join them. A cycle boxes the component it names.
/// Only a failure with no element to box (a cycle through no component
/// the author wrote) fails it, after its error joins `errors` too. `share` runs the
/// sharing stage. Every stage and `check` borrow `dast`; the
/// loop returns the plans that checked, made from it.
fn plan_and_check_counting(
    dast: &Dast,
    errors: &mut Vec<Diagnostic>,
    share: bool,
    mut host: HostSettings,
    uncounted: &uncounted::Uncounted,
    check: Check<'_>,
) -> Result<(Plans, HashSet<NodeId>)> {
    let mut boxed: HashSet<NodeId> = HashSet::default();
    // What a cycle boxed: a select there keeps its variants info beside
    // the error, as the current core gives both; any other box reports its
    // error alone (#4346).
    let mut cycle_boxed: HashSet<NodeId> = HashSet::default();
    // References read as the blank, their diagnostic given already: one
    // that names a component with no value, where a value is read; and
    // those on a tag that are an error by the branch rule: each names
    // nothing in the compiles after, and its tag is made with the blank,
    // the box after it (DIAGNOSTICS-2.7, #4594).
    let mut naming_nothing: HashSet<NodeId> = HashSet::default();
    // The references past a math's entries that nothing can give one.
    let mut never_given: HashSet<NodeId> = HashSet::default();
    // The selections found to draw nothing as they were planned, which
    // the variants are found again without (#5061).
    let mut draws_nothing: HashSet<NodeId> = HashSet::default();
    // The lists that get a live length: those of different lengths a name
    // in every branch of a choice stands for (ADR 0143).
    let mut live_lists: HashSet<NodeId> = HashSet::default();
    for (node, why) in &host.live_needs.too_large {
        if boxed.insert(*node) {
            errors.push(Diagnostic::error(
                Some(*node),
                &Error::TooLarge(why.clone()),
            ));
        }
    }
    // Box what each of `failures` names, or fail with the first that
    // names nothing.
    let restart = |boxed: &mut HashSet<NodeId>,
                   cycle_boxed: &mut HashSet<NodeId>,
                   naming_nothing: &mut HashSet<NodeId>,
                   live_lists: &mut HashSet<NodeId>,
                   errors: &mut Vec<Diagnostic>,
                   failures: Vec<Failure>| {
        let mut unboxed = None;
        for mut f in failures {
            crate::trace::count("boxed", 1);
            // Lists read by an index only the run knows: compiled again
            // with live lengths, where that is something new.
            if let Error::NeedLiveLists { cap, otherwise } = f.error {
                let known = live_lists.len();
                live_lists.extend(&cap);
                if live_lists.len() > known {
                    continue;
                }
                f.error = *otherwise;
            }
            // One a tag is made from (`extend="$cc.x"`, `copy`): the
            // reference names nothing from now on, its error at it, and the
            // tag is built.
            if let Error::NameMissingInBranch { mark, .. }
            | Error::NameTypeChangesWithBranch { mark, .. }
            | Error::IndexIntoBranches { mark, .. } = &f.error
                && f.node.is_some_and(|n| {
                    n != *mark
                        && dast.attrs(n).any(|a| {
                            ["extend", "copy"]
                                .iter()
                                .any(|k| dast.attr_name(a).eq_ignore_ascii_case(k))
                                && dast.attr_children(a).contains(mark)
                        })
                })
                && naming_nothing.insert(*mark)
            {
                errors.push(Diagnostic::error(Some(*mark), &f.error));
                continue;
            }
            // Lists of different lengths: compiled again with live ones.
            if let Error::BranchListsDiffer { cap, .. } = &f.error {
                let known = live_lists.len();
                live_lists.extend(cap);
                if live_lists.len() > known {
                    continue;
                }
            }
            // One read where a value is that names a component with none is
            // a warning at it, and names nothing from now on: what reads
            // it is made with the blank (VALUES-1.4, #3163).
            if let Error::NoValueToRead { mark, .. } = &f.error
                && naming_nothing.insert(*mark)
            {
                let code = "doenet-w0203";
                errors.push(Diagnostic::warning(code, Some(*mark), f.error.to_string()));
                continue;
            }
            // A reference that reads a component in error, boxing only
            // itself: it names nothing from now on, reports nothing, and
            // shows the blank (DIAGNOSTICS-2.4, DIAGNOSTICS-2.5, #4671).
            if let (Error::BoxedReferent(_), Some(n)) = (&f.error, f.node)
                && dast.kind(n) == NodeKind::Macro
                && naming_nothing.insert(n)
            {
                continue;
            }
            // A reference in error again, boxed already or what holds it, is
            // where no box stands for it (an expression, a case's
            // condition): it names nothing from now on, its error given
            // (DIAGNOSTICS-2.7).
            if let Some(n) = f.node
                && boxed.contains(&n)
            {
                let mark = match &f.error {
                    Error::NameMissingInBranch { mark, .. }
                    | Error::NameTypeChangesWithBranch { mark, .. }
                    | Error::IndexIntoBranches { mark, .. }
                    | Error::AtNode { mark, .. } => *mark,
                    _ => n,
                };
                if dast.kind(mark) == NodeKind::Macro && naming_nothing.insert(mark) {
                    continue;
                }
            }
            let node = f.node.filter(|n| boxed.insert(*n));
            // A cycle is marked at each reference written on it and
            // boxes each component on it (NAMES-1.7, DIAGNOSTICS-2.5).
            if let Error::CycleAt { marks, boxes, .. } = &f.error
                && node.is_some()
            {
                boxed.extend(boxes.iter().copied());
                cycle_boxed.extend(node);
                cycle_boxed.extend(boxes.iter().copied());
                for &m in marks {
                    errors.push(Diagnostic::error(Some(m), &f.error));
                }
                continue;
            }
            // A name a branch lacks, or gives another type, is marked
            // at the reference as written and boxes what holds it
            // (CHOICES-1.5).
            if let Error::NameMissingInBranch { mark, .. }
            | Error::NameTypeChangesWithBranch { mark, .. }
            | Error::IndexIntoBranches { mark, .. }
            | Error::ResponseTypesUndecided { mark, .. } = &f.error
                && node.is_some()
            {
                errors.push(Diagnostic::error(Some(*mark), &f.error));
                continue;
            }
            // Several errors about the element, each where it is
            // written, the element boxed once.
            if let Error::Several(list) = &f.error
                && node.is_some()
            {
                for e in list {
                    match e {
                        Error::AtNode { mark, error } => {
                            errors.push(Diagnostic::error(Some(*mark), error));
                        }
                        // A cycle among them, as one alone (a loop inside
                        // a container that is on one too, #5130).
                        Error::CycleAt { marks, boxes, .. } => {
                            boxed.extend(boxes.iter().copied());
                            cycle_boxed.extend(node);
                            cycle_boxed.extend(boxes.iter().copied());
                            for &m in marks {
                                errors.push(Diagnostic::error(Some(m), e));
                            }
                        }
                        e => errors.push(Diagnostic::error(node, e)),
                    }
                }
                continue;
            }
            // One caused at a node inside the element (a reference that
            // names nothing, #5398) is marked there; the element is boxed.
            if let Error::AtNode { mark, error } = &f.error
                && node.is_some()
            {
                errors.push(Diagnostic::error(Some(*mark), error));
                continue;
            }
            // A reader of a box reports nothing (DIAGNOSTICS-2.4).
            if !matches!(f.error, Error::BoxedReferent(_)) || node.is_none() {
                errors.push(Diagnostic::error(node, &f.error));
            }
            if node.is_none() {
                unboxed.get_or_insert(f.error);
            }
        }
        unboxed.map_or(Ok(()), Err)
    };
    loop {
        let planned = {
            let _s = crate::trace::span("plan");
            let planned = Compiler::compile(
                dast,
                Boxes::new(&boxed)
                    .naming_nothing(&naming_nothing)
                    .never_given(&never_given)
                    .live_lists(&live_lists)
                    .uncounted(uncounted),
                &draws_nothing,
                share,
                host.clone(),
            );
            if let Ok(p) = &planned {
                crate::trace::count("templates", p.plans.templates.len());
                crate::trace::count(
                    "elements",
                    p.plans.templates.iter().map(|t| t.elems.len()).sum(),
                );
            }
            planned
        };
        let planned = match planned {
            Ok(p) => p,
            Err(f) => {
                restart(
                    &mut boxed,
                    &mut cycle_boxed,
                    &mut naming_nothing,
                    &mut live_lists,
                    errors,
                    f,
                )?;
                continue;
            }
        };
        let Attempt {
            mut plans,
            errors: boxed_here,
            mut warnings,
            draws_nothing: drew_nothing,
        } = planned;
        // A selection boxed as it was planned adds no variants, as one
        // boxed before does (CHOICES-2.10, #5060, #5061): the variants,
        // found before planning, are found again with it boxed, its
        // errors kept.
        let selections: HashSet<NodeId> = boxed_here
            .iter()
            .filter_map(|d| d.node)
            .filter(|&n| {
                !boxed.contains(&n)
                    && dast.kind(n) == NodeKind::Element
                    && matches!(
                        ComponentType::from_tag(dast.str(n))
                            .and_then(ComponentType::creates_variants),
                        Some(
                            VariantDecl::Sequence | VariantDecl::Primes | VariantDecl::Uncounted(_)
                        )
                    )
            })
            .collect();
        if !selections.is_empty() {
            errors.extend(
                boxed_here
                    .iter()
                    .filter(|d| d.node.is_some_and(|n| selections.contains(&n)))
                    .cloned(),
            );
            boxed.extend(selections);
            continue;
        }
        // So does a selection whose parameters it found unusable, which
        // draws nothing, its error not boxing it (#5061).
        let undrawn: Vec<NodeId> = drew_nothing
            .into_iter()
            .filter(|&n| {
                !draws_nothing.contains(&n)
                    && dast.kind(n) == NodeKind::Element
                    && matches!(
                        ComponentType::from_tag(dast.str(n))
                            .and_then(ComponentType::creates_variants),
                        Some(
                            VariantDecl::Sequence | VariantDecl::Primes | VariantDecl::Uncounted(_)
                        )
                    )
            })
            .collect();
        if !undrawn.is_empty() {
            draws_nothing.extend(undrawn);
            continue;
        }
        let refused: HashSet<NodeId> = boxed_here.iter().filter_map(|d| d.node).collect();
        warnings.retain(|d| {
            !variants::is_variant_stop(d.code)
                || d.node.is_none_or(|n| {
                    cycle_boxed.contains(&n) || !(boxed.contains(&n) || refused.contains(&n))
                })
        });
        let refused = unscored_answers(dast, &plans, &|| errors.iter().chain(&boxed_here));
        plans.unscored.extend(refused);
        let made_of_nothing = answers_made_of_nothing(dast, &plans, &|| {
            errors.iter().chain(&boxed_here).chain(&warnings)
        });
        plans.unscored.extend(made_of_nothing);
        match check(dast, &mut plans) {
            Ok(()) => {
                crate::trace::count("boxed", boxed_here.len());
                boxed.extend(boxed_here.iter().filter_map(|d| d.node));
                errors.extend(boxed_here);
                // A reference boxed for an error also reported at it (one
                // past a fixed end, read again among a tag's children) is
                // one error (DIAGNOSTICS-1.2).
                warnings.retain(|d| d.kind != Kind::Error || !errors.contains(d));
                errors.extend(warnings);
                drop_names_in_boxes(dast, &boxed, errors);
                name_what_copies_are_of(dast, errors);
                // What is wrong with a list made in a case is told at the
                // reference that reads it.
                for d in errors.iter_mut() {
                    if let Some(m) = d.node.and_then(|n| dast.case_list_read(n)) {
                        d.node = Some(m);
                        d.attribute = None;
                    }
                    // Of a list made around a conditional, at that.
                    if let Some(item) = d.node.and_then(|n| dast.shown_list_item(n)) {
                        d.node = Some(item);
                        d.attribute = None;
                    }
                }
                return Ok((plans, boxed));
            }
            Err(f) => {
                // Collections of more items than is read of them: compiled
                // again, to read them all.
                if let Error::MoreItems(found) = &f.error
                    && add_needs(&mut host.live_needs, found.iter().copied())
                {
                    continue;
                }
                // References past a math's entries that nothing can give one:
                // compiled again, each an error where it is read (#5341).
                if let Error::NeverGiven(found) = &f.error {
                    let known = never_given.len();
                    never_given.extend(found);
                    if never_given.len() > known {
                        continue;
                    }
                }
                // An extend of an option, no option, says why its select
                // has too few: kept, as the select boxed next outlines its
                // options no more (REFERENCES-1.9, #5087).
                if let Some(n) = f.node {
                    let kids = dast.children(n);
                    errors.extend(
                        warnings
                            .iter()
                            .filter(|d| {
                                d.code == "doenet-e0061"
                                    && d.node.is_some_and(|w| kids.contains(&w))
                            })
                            .cloned(),
                    );
                }
                // A warning at a reference written in the attribute the
                // error marks says why it fails (a boolean in a selection's
                // `to`, VALUES-1.4): kept, as the element boxed next plans
                // that attribute no more.
                if let Error::AtAttr { attr, .. } = &f.error
                    && let Some(n) = f.node
                    && let Some(a) = dast.attr(n, attr)
                {
                    let inside = dast.attr_children(a);
                    errors.extend(warnings.into_iter().filter(|d| {
                        d.kind == Kind::Warning && d.node.is_some_and(|w| inside.contains(&w))
                    }));
                }
                restart(
                    &mut boxed,
                    &mut cycle_boxed,
                    &mut naming_nothing,
                    &mut live_lists,
                    errors,
                    vec![f],
                )?
            }
        }
    }
}

pub(crate) use crate::fx::FxMap;

impl Compiler {
    /// Compile `dast`, with the nodes boxed before as `_error` elements, and
    /// every element that fails to plan boxed where it fails. A failure
    /// names the node to box before compiling again, when there is one;
    /// sealing's type checks return every element's at once (ADR 0050,
    /// decision 4).
    pub(in crate::compile) fn compile<'a>(
        dast: &'a Dast,
        boxes: Boxes<'a>,
        draws_nothing: &'a HashSet<NodeId>,
        share: bool,
        host: HostSettings,
    ) -> std::result::Result<Attempt, Vec<Failure>> {
        let one = |f: Failure| vec![f];
        let live_needs = host.live_needs.clone();
        let counters_start = host.counters_start;
        // What boxing records, handed to each stage that boxes.
        let (mut settled, tables, mut ar, mut boxes, mut work) =
            stages::outline::outline(dast, boxes);
        boxes.restart_if_needed().map_err(one)?;
        // The document's variants, from outlining's elements and the
        // source's literal attributes (ADR 0085).
        let mut variants = variants::analyze(dast, &settled, draws_nothing);
        // A select's `selectForVariants` that does not fit its section's
        // variants fails at the select, as the current core's does.
        let failures = variants.select_for_variants_failures(dast, &settled);
        if !failures.is_empty() {
            return Err(failures);
        }
        ar.warnings.append(&mut variants.diagnostics);
        // The names are final: a reference's path is walked once from here.
        ar.freeze_walks();
        // The places that take another place's type, in dependency order
        // (ADR 0076 §4).
        let (same_as, cycles) = read::same_as::resolve(Reader::new(dast, &settled), &mut ar);
        settled.same_as = same_as;
        ar.warnings.extend(cycles);
        // From here on, every stage reads what outlining settled and none
        // changes it: the element set is outlining's (ADR 0030, ADR 0031),
        // and planning and linking make none.
        // Outlining's are planned over templates it was still nesting; each
        // reference it settled is planned again below.
        ar.literal_indices.clear();
        boxes.enter(Stage::Parse);
        let parsed = stages::parse::parse(
            Reader::new(dast, &settled),
            &tables,
            &mut ar,
            std::mem::take(&mut work.math_texts),
            &work.to_plan,
        );
        boxes.enter(Stage::Plan);
        let written_as = match dast.mentions_part("doenetML") {
            true => work.clones.written_as(&settled.templates),
            false => HashMap::default(),
        };
        // A derived prop nothing in the document names is not planned
        // (ADR 0127).
        let mut given_settings = crate::components::derived::given_settings(dast);
        // One that holds what a case or an option holds is given the
        // settings of the one shown (#5918).
        settled.settings_of_cases(&mut given_settings);
        let (names, by_path) = read_names(dast, &given_settings);
        READ_NAMES.with(|r| *r.borrow_mut() = Some(names));
        PATH_NAMES.with(|r| *r.borrow_mut() = Some(by_path));
        let prior = boxes.prior;
        let (mut tables, mut ar, boxes, mut planned) = stages::plan::plan(
            Reader::new(dast, &settled),
            &parsed,
            tables,
            ar,
            boxes,
            work,
            host,
        );
        // Only planning reads the parse's records: free them before the
        // stages after it, during which a load reaches its peak heap.
        let mut boxes = boxes.relink(prior);
        drop(parsed);
        boxes.restart_if_needed().map_err(one)?;
        drop_unread_derived(dast, &settled, &mut tables);
        READ_NAMES.with(|r| *r.borrow_mut() = None);
        PATH_NAMES.with(|r| *r.borrow_mut() = None);
        boxes.enter(Stage::Link);
        let root_warnings = stages::link::link(
            Reader::new(dast, &settled),
            &ar,
            &mut tables,
            &mut boxes,
            &mut planned,
        )
        .map_err(one)?;
        ar.warnings.extend(root_warnings);
        boxes.blank_what_lists_in_error_make(&tables);
        boxes.restart_if_needed().map_err(one)?;
        // An element boxed since it was planned has no ports of its plan.
        if !planned.style_overrides.is_empty() {
            for (outlined, tables) in settled.templates.iter().zip(&tables) {
                for (e, el) in outlined.elems.iter().enumerate() {
                    if tables.is_box(ElemId::from_index(e)) {
                        planned.style_overrides.retain(|n, _| *n != el.node);
                    }
                }
            }
        }
        let live = |t: TemplateId, e: ElemId| !tables[t.index()].is_box(e);
        planned.clone_overrides.retain(|&(t, e), _| live(t, e));
        planned.clone_echoes.retain(|&(t, e, _), _| live(t, e));
        boxes.enter(Stage::Seal);
        let (sealed, choice_seals, keys, leaf_shapes) =
            stages::seal::seal(dast, &settled, &ar, &tables, &planned.given)?;
        let _s = crate::trace::span("finish");
        boxes.drop_reports_of_boxes(&settled.templates, &tables, &mut ar.warnings);
        let errors = boxes.into_errors();
        // Each stage's tables put together, as the build reads them (ADR
        // 0031).
        let Arenas {
            refs,
            gathered_counts,
            arena,
            sym_text,
            coord_maths,
            entry_words,
            extra_strings,
            warnings,
            draws_nothing,
            list_answers,
            unscored,
            for_answers,
            text_reads,
            inlined_refs,
            boolean_refs,
            style_zero,
            list_entries,
            past_written,
            written_ends,
            credit_refs,
            called,
            ..
        } = ar;
        // The references that read the flag of a list's entry, which a
        // request doesn't reach back through (#4998).
        let entry_flags = (refs.iter())
            .filter_map(|plan| {
                (plan.names_a_flag()
                    && (list_entries.contains(&plan.node)
                        || plan.steps.iter().any(|s| matches!(s, Step::Item(..)))))
                .then_some(plan.node)
            })
            .collect();
        name_each_case(dast, &mut settled);
        let Settled {
            templates,
            choices,
            entry_rows,
            uncounted,
            ..
        } = settled;
        let value_places = value_places(&templates, &tables, dast);
        let mut plans = Plans {
            value_places,
            entry_rows: (entry_rows.into_iter())
                .map(|((t, ..), (e, _))| (t, e))
                .collect(),
            styles: Arc::default(),
            written_as,
            uncounted: uncounted.nodes,
            live_needs,
            echoes: std::mem::take(&mut planned.echoes),
            clone_echoes: std::mem::take(&mut planned.clone_echoes),
            echo_defaults: std::mem::take(&mut planned.echo_defaults),
            value_defaults: std::mem::take(&mut planned.value_defaults),
            style_overrides: std::mem::take(&mut planned.style_overrides),
            clone_overrides: std::mem::take(&mut planned.clone_overrides),
            given_settings: given_settings.into(),
            container_settings: Arc::new(std::mem::take(&mut planned.container_settings)),
            templates: (templates.into_iter().zip(tables).zip(sealed))
                .map(|((outlined, tables), sealed)| Template {
                    outlined,
                    tables,
                    sealed,
                    checked: Checked::default(),
                })
                .collect(),
            unscored: unscored.into_iter().collect(),
            counters_start,
            responses_shown: dast.responses_written_through(),
            entry_flags,
            refs,
            gathered_counts,
            arena,
            sym_text,
            coord_maths,
            symbols: false,
            entry_words,
            sym_trees: HashMap::default(),
            leaf_shapes,
            text_reads,
            inlined_refs,
            boolean_refs,
            past_written,
            written_ends,
            credit_refs,
            called,
            choices: (choices.into_iter().zip(choice_seals))
                .map(|(def, seal)| seal.into_def(def))
                .collect(),
            keys: Arc::new(keys),
            version: dast.version_hash(),
            extra_strings,
            structural_depth: 0,
            prune: false,
            fold: false,
            expr_class: Vec::new(),
            variants: Arc::new(variants),
            list_answers: list_answers.into(),
            for_answers: for_answers.into(),
            style_zero,
        };
        plans.symbols = plans.finds_symbols();
        // Equal computations share one cell (ADR 0033), once every port's
        // type is known.
        if share {
            let shared = stages::share::share(&mut plans, dast, &planned.paths);
            crate::trace::count("shared ports", shared);
        }
        plans.shrink_to_fit();
        if plans.has_repeats() {
            plans.sym_trees = plans
                .sym_text
                .keys()
                .map(|&k| (k, OnceLock::new()))
                .collect();
        }
        Ok(Attempt {
            plans,
            errors,
            warnings,
            draws_nothing,
        })
    }
}

/// Give the name of each extend made case by case
/// ([`Settled::case_extends`]) to its component in each case, now that every
/// reference is read: the name reaches the one shown, as one written in the
/// case does, so an action on it acts on that one (#5776).
fn name_each_case(dast: &Dast, settled: &mut Settled) {
    let mut named = Vec::new();
    let mut made: Vec<(TemplateId, ElemId)> = settled.case_extends.iter().copied().collect();
    made.order_by_key(|(t, e)| (t.index(), e.index()));
    for (t, e) in made {
        let el = &settled.templates[t.index()].elems[e.index()];
        let Body::Choice(cid) = el.body else {
            continue;
        };
        named.push((t, e, StrId::NONE));
        let rd = Reader::new(dast, settled);
        for &b in &settled.choices[cid.index()].branches {
            named.extend(rd.one_elem(b).map(|r| (b, r, el.name)));
        }
    }
    for (t, e, name) in named {
        settled.templates[t.index()].elems[e.index()].name = name;
    }
}

/// Every derived prop ([`crate::components::PropDef::derived`]) the
/// document reads no prop of its name of, by any reference written in it
/// (a reference check declared at the load among them), planned as the
/// missing value: it costs no element anything (ADR 0127). A choice's
/// stand-in, an extend and a collect read a prop of the same name, so
/// what one keeps another has. A component that shows one of its props
/// (an `<me>` its text) keeps them where a bare reference names it
/// ([`bare_reference_names`], #4267).
fn drop_unread_derived(dast: &Dast, settled: &Settled, tables: &mut [Tables]) {
    let shows = |ty: ComponentType| {
        matches!(
            ty.typing().and_then(|t| t.stands_in),
            Some(crate::components::types::StandsIn::Shows { .. })
        )
    };
    // Gathered only where one is written.
    let bare = if settled
        .templates
        .iter()
        .any(|tpl| tpl.elems.iter().any(|el| shows(el.component_type)))
    {
        bare_reference_names(dast)
    } else {
        crate::fx::HashSet::default()
    };
    for (ti, tpl) in settled.templates.iter().enumerate() {
        for (ei, el) in tpl.elems.iter().enumerate() {
            let ty = el.component_type;
            if shows(ty) && bare.contains(&el.name) {
                continue;
            }
            let Some(plan) = tables[ti].plans.get_mut(ei) else {
                continue;
            };
            for (pi, def) in ty.prop_defs().iter().enumerate() {
                if unread_derived(def)
                    && let Some(source) = plan.props.get_mut(pi)
                {
                    *source = Source::absent();
                }
            }
        }
    }
}

/// The names a reference to an element alone is written with (`$m`, an
/// `extend="$m"`): those whose whole path is one name. Not resolved.
pub(crate) fn bare_reference_names(dast: &Dast) -> crate::fx::HashSet<crate::dast::StrId> {
    (0..dast.len())
        .map(crate::dast::NodeId::from_index)
        .filter(|&n| dast.kind(n) == crate::dast::NodeKind::Macro)
        .filter_map(|n| match dast.macro_path(n) {
            [part] => Some(*part),
            _ => None,
        })
        .collect()
}

thread_local! {
    /// The derived props' names the document being compiled reads, while
    /// it is planned: a derived prop of another name is planned as the
    /// missing value (ADR 0127). None outside a compile: every one is
    /// planned.
    static READ_NAMES: std::cell::RefCell<Option<Vec<&'static str>>> =
        const { std::cell::RefCell::new(None) };
    /// Of those, the ones a reference's path names (`$p.text`), or one
    /// it names reads (`$fig.caption`), while the document is planned:
    /// not those read for what the document's tags imply alone.
    static PATH_NAMES: std::cell::RefCell<Option<Vec<&'static str>>> =
        const { std::cell::RefCell::new(None) };
}

/// Whether a reference's path in the document being compiled names a
/// derived prop of `name`, or one that reads it ([`PATH_NAMES`]); outside
/// a compile, every name is.
pub(crate) fn name_in_path(name: &str) -> bool {
    PATH_NAMES.with(|r| r.borrow().as_ref().is_none_or(|read| read.contains(&name)))
}

/// Whether a reference's path in `dast` names a `text`, or a prop that reads
/// one, before the document is planned ([`name_in_path`]).
pub(in crate::compile) fn text_in_path(dast: &Dast) -> bool {
    let given_settings = crate::components::derived::given_settings(dast);
    read_names(dast, &given_settings).1.contains(&"text")
}

/// How many entries the literal tuple `text` writes (`(4, 5, 6)`: 3),
/// counting commas outside inner brackets; None for text that is no tuple
/// in parentheses.
pub(crate) fn tuple_dims(text: &str) -> Option<usize> {
    let inner = text.trim().strip_prefix('(')?.strip_suffix(')')?;
    if inner.trim().is_empty() {
        return None;
    }
    let mut depth = 0i32;
    let mut n = 1;
    for c in inner.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => n += 1,
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    (depth == 0).then_some(n)
}

/// Whether a reference in the document being compiled names a derived
/// prop of `name` (ADR 0127); outside a compile, every name is read.
pub(crate) fn name_read(name: &str) -> bool {
    READ_NAMES.with(|r| r.borrow().as_ref().is_none_or(|read| read.contains(&name)))
}

/// Whether derived prop `def` goes unread in the document being compiled
/// (ADR 0127).
/// Whether the document reads a prop by `name` anywhere (`$x.name`), as
/// [`unread_derived`] decides; true where nothing tracks the names read.
pub(crate) fn reads_name(name: &str) -> bool {
    READ_NAMES.with(|r| r.borrow().as_ref().is_none_or(|read| read.contains(&name)))
}

pub(crate) fn unread_derived(def: &crate::components::PropDef) -> bool {
    def.derived
        && READ_NAMES.with(|r| {
            r.borrow().as_ref().is_some_and(|read| {
                !read.contains(&def.name)
                    && !(def.name == "shownText" && read.contains(&"text"))
                    && !(matches!(def.name, "text" | "shownText")
                        && matches!(
                            def.from,
                            crate::components::PropFrom::Computed {
                                op: crate::program::OpSpec::Sym(
                                    crate::program::SymKind::MathText { latex: false, .. }
                                ),
                                ..
                            }
                        )
                        && read.contains(&SHOWN_TEXT))
            })
        })
}

/// A read name that reads every value's `text` written by
/// [`SymKind::MathText`] (a math's, a
/// number's), not a container's planned one nor notation's: what a
/// `<text>` of a value shows (#3582).
const SHOWN_TEXT: &str = "text:shown";

/// The names of the derived props of every type, once.
fn derived_names() -> &'static [&'static str] {
    static NAMES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| {
        let mut names: Vec<&'static str> = ComponentType::ALL
            .iter()
            .flat_map(|ty| ty.prop_defs().iter())
            .filter(|d| d.derived)
            .map(|d| d.name)
            // And the echoes read where a reference names them.
            .chain(
                crate::components::derived::DERIVED
                    .iter()
                    .filter(|d| d.echo.is_some())
                    .map(|d| d.name),
            )
            // And a label, a value of its own on a button or an input only
            // where a reference names one (`plan_label`, #2984).
            .chain(std::iter::once("label"))
            // And the feedbacks an index takes one of, joined apart from
            // the text they show (`$ans.feedbacks[2]`, PROPERTIES-1.5).
            .chain(std::iter::once("feedbacks"))
            // And what an input shows as it is typed, which one bound to a
            // number makes math where a reference reads it.
            .chain(std::iter::once("immediateValue"))
            .collect();
        names.order();
        names.dedup();
        names
    })
}

/// The derived props' names a reference in `dast` has in its path, a
/// reference site's among them, and those of `given_settings`.
fn read_names(
    dast: &Dast,
    given_settings: &[(crate::dast::NodeId, &'static str)],
) -> (Vec<&'static str>, Vec<&'static str>) {
    let all = derived_names();
    let mut read = Vec::new();
    let mut by_path = Vec::new();
    // A collection's list of its items' values (`values`, #3822) is read
    // where a reference's last name names it whole (`$r`, `$s.r` of a
    // section's), or where it is written inside
    // an element that reads values, as a `<sum>` does.
    // A `<sequence>` is one too where its count follows a value (a
    // structural sequence, #4176), which its tag doesn't tell. So are the
    // picks of a `<select>` whose count is no number written (#4531).
    let computed_picks = |n: crate::dast::NodeId| {
        dast.str(n) == "select"
            && dast.attr_peek(n, "numToSelect").is_some_and(|a| {
                let mut parts = dast.attr_children(a).iter();
                parts.any(|&k| dast.kind(k) != crate::dast::NodeKind::Text)
            })
    };
    let is_collection = |n: crate::dast::NodeId| {
        dast.kind(n) == crate::dast::NodeKind::Element
            && (dast.str(n) == "sequence"
                || computed_picks(n)
                || ComponentType::from_tag(dast.str(n))
                    .is_some_and(|ty| ty.default_prop().is_none() && ty.value_sel().is_some()))
    };
    let mut collections: Vec<&str> = Vec::new();
    let mut values_read = false;
    for n in (0..dast.len()).map(crate::dast::NodeId::from_index) {
        if dast.kind(n) != crate::dast::NodeKind::Element {
            continue;
        }
        let reads_values = ComponentType::from_tag(dast.str(n))
            .is_some_and(|ty| !ty.container() && !ty.plays(crate::components::Role::Root));
        // Through groups of one, each standing for what it holds
        // (LISTS-2.4, #3668).
        let held = |mut c: crate::dast::NodeId| {
            for _ in 0..8 {
                if is_collection(c) {
                    return true;
                }
                if dast.kind(c) != crate::dast::NodeKind::Element || dast.str(c) != "group" {
                    return false;
                }
                let mut kids = dast.children(c).iter().copied().filter(|&k| {
                    !(dast.kind(k) == crate::dast::NodeKind::Text && dast.str(k).trim().is_empty())
                });
                match (kids.next(), kids.next()) {
                    (Some(one), None) => c = one,
                    _ => return false,
                }
            }
            false
        };
        values_read |= reads_values && dast.children(n).iter().any(|&c| held(c));
        // A collection, or a group of one that holds one (#3668).
        if held(n)
            && let Some(a) = dast.attr_peek(n, "name")
        {
            for &k in dast.attr_children(a) {
                if dast.kind(k) == crate::dast::NodeKind::Text {
                    collections.push(dast.str(k).trim());
                }
            }
        }
    }
    for n in (0..dast.len()).map(crate::dast::NodeId::from_index) {
        if !values_read
            && dast.kind(n) == crate::dast::NodeKind::Macro
            && let [.., part] = dast.macro_path(n)
            && collections.contains(&dast.strings.get(*part))
        {
            values_read = true;
        }
    }
    if values_read && let Some(&name) = all.iter().find(|&&a| a == "values") {
        read.push(name);
    }
    // A curve's controls by a second index that a value gives
    // (`$c.controlVectors[2][$n]`) are entries of their pairs (#5265).
    for (group, sides) in [
        ("controlVectors", "controlVectorSides"),
        ("controlPoints", "controlPointSides"),
    ] {
        let by_value = (0..dast.len())
            .map(crate::dast::NodeId::from_index)
            .filter(|&n| dast.kind(n) == crate::dast::NodeKind::Macro)
            .flat_map(|n| dast.macro_path(n).iter().zip(dast.macro_parts(n)))
            .filter(|(name, _)| dast.strings.get(**name).trim() == group)
            .filter_map(|(_, part)| dast.part_indices(part).nth(1))
            .any(|side| (side.iter()).any(|&k| dast.kind(k) != crate::dast::NodeKind::Text));
        if by_value && let Some(&name) = all.iter().find(|&&a| a == sides) {
            read.push(name);
        }
    }
    // What math reads of a repeat whose iterations each hold several
    // (ADR 0136): read as `values` is, where a collection writes more
    // than one element in its template.
    let several = (0..dast.len())
        .map(crate::dast::NodeId::from_index)
        .any(|n| {
            is_collection(n)
                && dast
                    .children(n)
                    .iter()
                    .filter(|&&c| dast.kind(c) == crate::dast::NodeKind::Element)
                    .count()
                    > 1
        });
    if values_read
        && several
        && let Some(&name) = all.iter().find(|&&a| a == "products")
    {
        read.push(name);
    }
    // A `<latex>` with a name may be read as its math (#4516), and one
    // written in what reads values, a `<math>`, is (VALUES-2.7, #5505).
    let is_latex = |n: crate::dast::NodeId| {
        dast.kind(n) == crate::dast::NodeKind::Element
            && ComponentType::from_tag(dast.str(n))
                .is_some_and(|ty| ty.def().default_prop == Some("math"))
    };
    let holds_latex = |n: crate::dast::NodeId| {
        let mut inside: Vec<crate::dast::NodeId> = dast.children(n).to_vec();
        while let Some(c) = inside.pop() {
            if is_latex(c) {
                return true;
            }
            if dast.kind(c) == crate::dast::NodeKind::Element {
                inside.extend_from_slice(dast.children(c));
            }
        }
        false
    };
    let read_latex = (0..dast.len())
        .map(crate::dast::NodeId::from_index)
        .any(|n| {
            if is_latex(n) {
                return dast.attr_peek(n, "name").is_some();
            }
            dast.kind(n) == crate::dast::NodeKind::Element
                && ComponentType::from_tag(dast.str(n))
                    .is_some_and(|ty| !ty.container() && !ty.plays(crate::components::Role::Root))
                && holds_latex(n)
        });
    // Its LaTeX is that of the values in it.
    if read_latex && let Some(&name) = all.iter().find(|&&a| a == "latex") {
        read.push(name);
    }
    // A choice input whose choices each hold a math reads each choice's
    // math as its values (#3731).
    let math_choices = (0..dast.len())
        .map(crate::dast::NodeId::from_index)
        .any(|n| {
            dast.kind(n) == crate::dast::NodeKind::Element
                && crate::components::ComponentType::from_tag(dast.str(n)).is_some_and(|ty| {
                    matches!(ty.def().settle, Some(crate::components::Settle::MathChoices(f))
                        if f(dast, n).is_some())
                })
        });
    if (math_choices || read_latex)
        && let Some(&name) = all.iter().find(|&&a| a == "math")
    {
        read.push(name);
    }
    // A number grouped for its reader (an `<intComma>`) in what reads values
    // is read as its math, and that as a number (intComma.value, #4652).
    let grouped = |n: crate::dast::NodeId| {
        dast.kind(n) == crate::dast::NodeKind::Element
            && ComponentType::from_tag(dast.str(n)).is_some_and(|ty| ty.def().flags.groups_a_number)
    };
    let holds_grouped = (0..dast.len())
        .map(crate::dast::NodeId::from_index)
        .any(|n| {
            dast.kind(n) == crate::dast::NodeKind::Element
                && ComponentType::from_tag(dast.str(n))
                    .is_some_and(|ty| !ty.container() && !ty.plays(crate::components::Role::Root))
                && dast.children(n).iter().any(|&c| grouped(c))
        });
    if holds_grouped {
        read.extend(all.iter().filter(|&&a| matches!(a, "math" | "number")));
    }
    // A math as written, which a comparison as written reads of each
    // math it names (`symbolicEquality`, #3471).
    let as_written = (0..dast.len())
        .map(crate::dast::NodeId::from_index)
        .any(|n| {
            dast.kind(n) == crate::dast::NodeKind::Element
                && dast.attr_peek(n, "symbolicEquality").is_some()
        });
    if as_written && let Some(&name) = all.iter().find(|&&a| a == "asWritten") {
        read.push(name);
    }
    // A `<text>` of a math or a number, or another tag that reads its
    // children as one text (a `<split>`, a label, a choice), by reference or
    // written in it, shows its `text`, rounded as its display settings
    // ask (INHERITANCE-1.8, #3582): read where one holds a reference or
    // an element. Only a value's computed `text` ([`SHOWN_TEXT`]): a
    // container's, which warns where it can't be known, is read only by
    // name.
    let element = |n: crate::dast::NodeId| dast.kind(n) == crate::dast::NodeKind::Element;
    let text_of_value = (0..dast.len())
        .map(crate::dast::NodeId::from_index)
        .any(|n| {
            element(n)
                && match dast.str(n) {
                    "text" | "textList" | "split" | "intComma" | "substitute" | "label"
                    | "title" | "shortDescription" | "choice" => true,
                    "list" => dast.attr_peek(n, "type").is_some(),
                    _ => false,
                }
                && dast.children(n).iter().any(|&c| {
                    matches!(
                        dast.kind(c),
                        crate::dast::NodeKind::Macro | crate::dast::NodeKind::Element
                    )
                })
        });
    if text_of_value {
        read.push(SHOWN_TEXT);
    }
    // A list of texts holding notation written in it (an `<m>`) reads its
    // text, as one naming it does (#4970).
    let notation_in_texts = (0..dast.len())
        .map(crate::dast::NodeId::from_index)
        .any(|l| {
            element(l)
                && match dast.str(l) {
                    "textList" => true,
                    "list" => dast.attr_peek(l, "type").is_some_and(|a| {
                        matches!(dast.attr_children(a), &[k]
                            if dast.kind(k) == crate::dast::NodeKind::Text
                                && dast.str(k).trim().eq_ignore_ascii_case("text"))
                    }),
                    _ => false,
                }
                && dast
                    .children(l)
                    .iter()
                    .any(|&c| element(c) && dast.str(c) == "m")
        });
    if notation_in_texts && let Some(&name) = all.iter().find(|&&a| a == "text") {
        read.push(name);
    }
    // A label of one `<math>` or `<m>`, alone in it, is its LaTeX
    // (#4375).
    let label_of_math = (0..dast.len())
        .map(crate::dast::NodeId::from_index)
        .any(|n| {
            element(n)
                && dast.str(n) == "label"
                && matches!(
                    dast.children(n)
                        .iter()
                        .filter(|&&c| !(dast.kind(c) == crate::dast::NodeKind::Text
                            && dast.str(c).trim().is_empty()))
                        .collect::<Vec<_>>()[..],
                    [&c] if element(c) && matches!(dast.str(c), "math" | "m")
                )
        });
    // So is an `<m>` holding a value in one (`<label>Area <m>$n/2</m></label>`),
    // at any depth (INHERITANCE-1.9).
    let label_of_live_notation = || {
        let holds_live = |n: crate::dast::NodeId| {
            let mut inside: Vec<crate::dast::NodeId> = dast.children(n).to_vec();
            while let Some(c) = inside.pop() {
                if element(c) {
                    let within = dast.children(c);
                    if dast.str(c) == "m"
                        && (within.iter()).any(|&k| dast.kind(k) != crate::dast::NodeKind::Text)
                    {
                        return true;
                    }
                    inside.extend_from_slice(within);
                }
            }
            false
        };
        (0..dast.len())
            .map(crate::dast::NodeId::from_index)
            .any(|n| {
                element(n) && matches!(dast.str(n), "label" | "shortDescription") && holds_live(n)
            })
    };
    if (label_of_math || label_of_live_notation())
        && let Some(&name) = all.iter().find(|&&a| a == "latex")
    {
        read.push(name);
    }
    // A choice's text writes math notation in it as its text (#3723).
    let is_notation = |c: crate::dast::NodeId| {
        element(c) && ComponentType::from_tag(dast.str(c)).is_some_and(|ty| ty.is_notation())
    };
    let holds_notation = |n: crate::dast::NodeId| {
        let mut inside: Vec<crate::dast::NodeId> = dast.children(n).to_vec();
        while let Some(c) = inside.pop() {
            if is_notation(c) {
                return true;
            }
            if element(c) {
                inside.extend_from_slice(dast.children(c));
            }
        }
        false
    };
    // So do a `<text>` and, where one is read, a title: a chart reads its
    // own, to draw it (chart.title).
    let title_read = dast.mentions_part("title")
        || (0..dast.len())
            .map(crate::dast::NodeId::from_index)
            .any(|n| element(n) && dast.str(n) == "chart");
    let text_of_notation = (0..dast.len())
        .map(crate::dast::NodeId::from_index)
        .any(|n| {
            element(n)
                && (matches!(dast.str(n), "choice" | "text" | "textList")
                    || (title_read && dast.str(n) == "title"))
                && holds_notation(n)
        });
    // And a `<text>` (or another tag that reads its children as one text)
    // holding a reference to a container that is its text where a text
    // reads it (a table's `<cell>`, #4034) and holds notation: its text
    // joins the notation's. Only where a reference names such a one.
    let mut shows_notation = false;
    if text_of_value {
        let mut named: Vec<&str> = Vec::new();
        for n in (0..dast.len()).map(crate::dast::NodeId::from_index) {
            if element(n)
                && ComponentType::from_tag(dast.str(n))
                    .is_some_and(|ty| ty.container() && ty.def().default_prop == Some("text"))
                && holds_notation(n)
                && let Some(a) = dast.attr_peek(n, "name")
            {
                for &k in dast.attr_children(a) {
                    if dast.kind(k) == crate::dast::NodeKind::Text {
                        named.push(dast.str(k).trim());
                    }
                }
            }
        }
        let reads_text = |n: crate::dast::NodeId| {
            element(n)
                && matches!(
                    dast.str(n),
                    "text"
                        | "textList"
                        | "split"
                        | "intComma"
                        | "substitute"
                        | "label"
                        | "title"
                        | "shortDescription"
                        | "choice"
                )
        };
        shows_notation = !named.is_empty()
            && (0..dast.len())
                .map(crate::dast::NodeId::from_index)
                .any(|n| {
                    reads_text(n)
                        && dast.children(n).iter().any(|&c| {
                            dast.kind(c) == crate::dast::NodeKind::Macro
                                && dast.macro_path(c).len() == 1
                                && named.contains(&dast.strings.get(dast.macro_path(c)[0]))
                        })
                });
    }
    if (text_of_notation || shows_notation)
        && let Some(&name) = all.iter().find(|&&a| a == "text")
    {
        read.push(name);
    }
    for n in (0..dast.len()).map(crate::dast::NodeId::from_index) {
        if dast.kind(n) != crate::dast::NodeKind::Macro {
            continue;
        }
        for &part in dast.macro_path(n) {
            let part = dast.strings.get(part);
            // A reference to an answer's credit shows the digits its
            // `displayDigitsForCreditAchieved` asks, which the build reads
            // through the echo (#3760): reading one reads the other.
            // A style's description that tells whether its shape is filled
            // reads `filled`, and a regular polygon's with its noun its
            // sides (ADR 0126, decision 2).
            let implied: &[&str] = match part {
                "credit" | "creditAchieved" => &["displayDigitsForCreditAchieved"],
                "styleDescriptionWithNoun" => &["filled", "numSides"],
                "styleDescription" | "fillStyleDescription" => &["filled"],
                // A choice input's choices' maths are each choice's math.
                "choiceMaths" => &["math"],
                // A numbered equation's and a row's math is its LaTeX read
                // as math (`derived.rs`).
                "math" => &["latex"],
                // A figure's caption is its `<caption>`'s text.
                "caption" => &["text"],
                // A center, as a point or by coordinate, is its `cx` and
                // `cy` (a cobweb's, derived).
                "center" | "centerX1" | "centerX2" => &["cx", "cy"],
                // A spreadsheet's evaluated cell reads its grid's texts,
                // joined by row and by place (#2970).
                p if p.len() > 9
                    && p.get(..9)
                        .is_some_and(|h| h.eq_ignore_ascii_case("evaluated")) =>
                {
                    &[
                        "evaluated",
                        "evaluatedNumber",
                        "packedTexts",
                        "sheetText",
                        "sheetTexts",
                        "sheetRow",
                    ]
                }
                // A spreadsheet's cell read as a point (#2970).
                p if p.len() > 8
                    && p.get(..8)
                        .is_some_and(|h| h.eq_ignore_ascii_case("pointsIn")) =>
                {
                    &["pointX", "pointY", "rowLength", "columnLength"]
                }
                _ => &[],
            };
            for &part in std::iter::once(&part).chain(implied) {
                if let Some(&name) = all.iter().find(|&&a| a == part) {
                    if !read.contains(&name) {
                        read.push(name);
                    }
                    if !by_path.contains(&name) {
                        by_path.push(name);
                    }
                }
            }
        }
    }
    // A setting written with a reference (`boxed="$b"`, `draggable="$d"`)
    // is drawn as its echo holds it, which the view reads.
    for &(_, name) in given_settings {
        if !read.contains(&name) {
            read.push(name);
        }
    }
    // What the view reads for its parent (a short description) is its
    // children's text, an `<m>`'s or a math's (CORE-REQUESTS row 181):
    // read only where one holds an element or a reference, since the
    // name is read on every type (a description of plain text reads none).
    let by_view = (0..dast.len())
        .map(crate::dast::NodeId::from_index)
        .any(|n| {
            dast.kind(n) == crate::dast::NodeKind::Element
                && ComponentType::from_tag(dast.str(n))
                    .is_some_and(|ty| ty.def().flags.read_by_view)
                && dast.children(n).iter().any(|&k| {
                    matches!(
                        dast.kind(k),
                        crate::dast::NodeKind::Element | crate::dast::NodeKind::Macro
                    )
                })
        });
    // Markup named bare in a `<text>` is its text there (`$e` of an `<em>`,
    // text.markup, #5515).
    let mut markup = HashSet::default();
    let mut in_texts = Vec::new();
    for n in (0..dast.len()).map(crate::dast::NodeId::from_index) {
        if dast.kind(n) != crate::dast::NodeKind::Element {
            continue;
        }
        if dast.str(n) == "text" {
            in_texts.extend(dast.children(n).iter().filter_map(|&c| {
                match (dast.kind(c), dast.macro_path(c)) {
                    (crate::dast::NodeKind::Macro, &[name]) => Some(dast.strings.get(name)),
                    _ => None,
                }
            }));
        } else if ComponentType::from_tag(dast.str(n)).is_some_and(|ty| ty.is_inline_markup())
            && let Some(name) = dast.attr_peek(n, "name")
        {
            markup.extend(dast.attr_children(name).iter().map(|&k| dast.str(k).trim()));
        }
    }
    let markup_in_text = in_texts.iter().any(|name| markup.contains(name));
    if (by_view || markup_in_text)
        && let Some(&name) = all.iter().find(|&&a| a == "text")
        && !read.contains(&name)
    {
        read.push(name);
    }
    // A sort by a prop compares each component's prop of that name (a
    // sort of paragraphs by their `text`, LISTS-2.5).
    for n in (0..dast.len()).map(crate::dast::NodeId::from_index) {
        if dast.kind(n) != crate::dast::NodeKind::Element {
            continue;
        }
        for a in dast.attrs(n) {
            if !dast.attr_name(a).eq_ignore_ascii_case("sortByProp") {
                continue;
            }
            let spelled: String = dast
                .attr_children(a)
                .iter()
                .filter(|&&k| dast.kind(k) == crate::dast::NodeKind::Text)
                .map(|&k| dast.str(k))
                .collect();
            if let Some(&name) = all
                .iter()
                .find(|&&d| d.eq_ignore_ascii_case(spelled.trim()))
            {
                // Read, but named by no reference's path: an item whose
                // prop isn't known is the sort's to refuse (#5566).
                if !read.contains(&name) {
                    read.push(name);
                }
            }
        }
    }
    // Math notation's text and math are its LaTeX's, made of the `latex` of
    // each math it holds (`<m>2$z</m>`): read where it holds one and
    // something reads them, a bare reference to it too (#4267).
    let mut named: Vec<&str> = Vec::new();
    let mut holds_values = false;
    for n in (0..dast.len()).map(crate::dast::NodeId::from_index) {
        let row = element(n) && dast.str(n) == "mrow";
        if !(is_notation(n) || row)
            || !dast.children(n).iter().any(|&c| {
                dast.kind(c) == crate::dast::NodeKind::Macro
                    || (element(c) && dast.str(c) != "mrow")
            })
        {
            continue;
        }
        holds_values = true;
        if let Some(a) = dast.attr_peek(n, "name") {
            for &k in dast.attr_children(a) {
                if dast.kind(k) == crate::dast::NodeKind::Text {
                    named.push(dast.str(k).trim());
                }
            }
        }
    }
    if holds_values
        && let Some(&latex) = all.iter().find(|&&a| a == "latex")
        && !read.contains(&latex)
        && (read.contains(&"text")
            || read.contains(&"math")
            || (0..dast.len())
                .map(crate::dast::NodeId::from_index)
                .any(|n| {
                    dast.kind(n) == crate::dast::NodeKind::Macro
                        && matches!(dast.macro_path(n), [.., part]
                            if named.contains(&dast.strings.get(*part).trim()))
                }))
    {
        read.push(latex);
    }
    (read, by_path)
}
