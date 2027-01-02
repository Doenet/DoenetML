//! A `<sequence>` whose count follows a value: a structural sequence (ADR
//! 0041, decision 2), its definition, its planner and its item.

use super::typed_sequence::{SeqKind, TypedParams, letter_run_of_any, letters_to_number};
use crate::compile::api::*;
use crate::components::define::*;
use crate::components::operators::sort::{live_operands_of, none_past_cap};
use crate::components::{ComponentDef, ComponentType, ItemDecl, prop};
use crate::error::{Error, Result};
use crate::program::{OpSpec, SymKind, VecOp};

/// The most values a structural sequence leaves out: its `exclude` is a
/// capped list, padded with the missing value (ADR 0041, decision 2).
pub(crate) const MAX_EXCLUDE: usize = 10;

component! {
    /// `<sequence from to step length exclude>` with a parameter that is
    /// no literal number (`to="$n"`): the same numbers a `<sequence>` has,
    /// counted when the document is built. Its count is a structural cell,
    /// `numComponents`, and its entries one `<number>` per iteration, the
    /// item it declares (ADR 0040), so a change of a parameter that changes
    /// the count is a rebuild (ADR 0004). `from`, `step` and `length` are
    /// what `calculateSequenceParameters` gives from whichever are given;
    /// `exclude` holds at most [`MAX_EXCLUDE`] values, the rest missing.
    tags: ["sequence"],
    // Its items follow its table alone (ADR 0091): a copy of what holds
    // it is cloned with a body of its own item (CORE-REQUESTS row 13).
    flags: [internal, generated, derived_items, passes_disabled],
    structure: Repeat { count: numComponents },
    item: Number(item),
    props {
        from: by_planner { unnamed },
        step: by_planner { unnamed },
        length: by_planner { unnamed },
        exclude1: by_planner { unnamed },
        exclude2: by_planner { unnamed },
        exclude3: by_planner { unnamed },
        exclude4: by_planner { unnamed },
        exclude5: by_planner { unnamed },
        exclude6: by_planner { unnamed },
        exclude7: by_planner { unnamed },
        exclude8: by_planner { unnamed },
        exclude9: by_planner { unnamed },
        exclude10: by_planner { unnamed },
        numComponents: by_planner { rendered },
        hide: by_planner { rendered },
        // How its numbers show, as a static one's (ADR 0058, #2866).
        displayDigits: display { unnamed },
        displayDecimals: display { unnamed },
        displaySmallAsZero: display { unnamed },
        padZeros: display { unnamed },
        avoidScientificNotation: display { unnamed },
        displayBlanks: display { unnamed },
        // 1 when a sequence of letters shows them in lower case (ADR 0074).
        lowercase: by_planner { unnamed },
        // The list of its iterations' values: what a bare reference to it
        // reads where a value is read, as a repeat's (#3822, #4176).
        values: aggregate(Values { first: None }, Iterations) { unnamed, derived },
        // Where each iteration of a repeat holds several, the list of
        // their products: what a math reads of it (ADR 0136).
        products: aggregate(Products, Iterations) { unnamed, derived },
    }
    alternate_names {
        // Its count, as a collection's is named (LISTS-2.3, #3003).
        numItems: numComponents,
    }
    // Whether a renderer shows the entries separated by commas.
    presentation { asList }
    attributes {
        from: Scalar,
        to: Scalar,
        step: Scalar,
        length: Scalar,
        exclude: Entries,
        r#type: Text,
        hide: Flag(false),
    }
    children: None,
    planner: Plan(plan),
}

/// The number that `text`, a literal entry of an `exclude`, is, or the value
/// of its constant math. A word, or a lone sign, is none, an error at the
/// attribute: `$a - $b` is three entries (LISTS-1.6, DIAGNOSTICS-2.8).
pub(crate) fn excluded_number(text: &str) -> Result<f64> {
    (text.trim().parse().ok())
        .or_else(|| crate::compile::constant_math(text).filter(|v| !v.is_nan()))
        .ok_or_else(|| {
            let (attr, text) = ("exclude".to_string(), text.to_string());
            Error::BadValue { attr, text }.at_attr("exclude")
        })
}

/// The count of a list of values to leave out, and how many have room.
type LiveExcludes = (LiveCount, usize);

/// `exclude` with each collection or list input as its items, and the count
/// of the one whose count a value gives, with how many of its items the
/// slots have room for ([`ElemWiring::caps`]).
fn live_excludes(
    ctx: &mut PlanCtx<'_, '_>,
    exclude: Vec<ListEntry>,
) -> Result<(Vec<ListEntry>, Option<LiveExcludes>)> {
    let (mut exclude, live, trailing, at) = live_operands_of(ctx, exclude, true);
    let Some(&count) = live.first() else {
        return Ok((exclude, None));
    };
    let fixed = at[0];
    if !trailing || fixed >= MAX_EXCLUDE {
        return Err(Error::Unsupported(
            "a list whose length a value gives before other values of a sequence's `exclude`: write it last"
                .into(),
        ));
    }
    exclude.truncate(MAX_EXCLUDE);
    Ok((exclude, Some((count, MAX_EXCLUDE - fixed))))
}

/// The excluded `values`, reading `count`, that of a list among them, if
/// any: what the load checks is one read.
fn kept_by_count(wiring: &mut ElemWiring, count: Option<Port>, values: Vec<Wire>) -> Vec<Wire> {
    match count {
        Some(count) => none_past_cap(wiring, count, values),
        None => values,
    }
}

/// Its exclude slots, in order.
fn excludes() -> [Port; MAX_EXCLUDE] {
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
    ]
}

/// Its parameters from the given ones of `from`, `to`, `step` and
/// `length` (`VecOp::SequenceParams`), its excludes padded with the
/// missing value, and its count (`VecOp::SequenceCount`).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut attrs = Attrs::of(ctx.record());
    // One a conditional gives is its default while that shows nothing,
    // where the others don't give it (VALUES-1.7, #5822).
    let one = Arg::Const(1.0);
    attrs.step = ctx.or_default(attrs.step, one);
    match (&attrs.from, &attrs.to, &attrs.length) {
        (None, Some(_), None) if attrs.step.is_none() => {
            attrs.to = ctx.or_default(attrs.to, Arg::Const(10.0));
        }
        (_, None, Some(_)) => attrs.length = ctx.or_default(attrs.length, Arg::Const(10.0)),
        _ => {}
    }
    if attrs.to.is_none() || attrs.length.is_none() {
        attrs.from = ctx.or_default(attrs.from, one);
    }
    let kind = SeqKind::of(attrs.r#type.as_deref());
    if kind == SeqKind::Math {
        return plan_maths(ctx, attrs);
    }
    let letters = kind == SeqKind::Letters;
    let mut wiring = ElemWiring::of(ctx.component_type());
    let mut lowercase = Wire::constant(1.0);
    let literal = [&attrs.from, &attrs.to, &attrs.step, &attrs.length]
        .into_iter()
        .all(|s| s.as_ref().is_none_or(|s| ctx.source_text(s).is_some()));
    if letters && literal {
        // Letters counted as numbers from literal parameters, every one
        // interned, so an entry makes no string (ADR 0074).
        let run = letters_of(ctx, &attrs)?;
        run.interned(ctx)?;
        lowercase = Wire::constant(run.case());
        attrs.from = Some(Source::constant(run.from));
        attrs.to = None;
        attrs.step = Some(Source::constant(run.step));
        attrs.length = Some(Source::constant(run.length as f64));
    } else if letters {
        // A parameter follows a value (ADR 0104): letters counted as
        // numbers in the tick, the letters of every number to
        // `MAX_LETTERS` interned now, so an entry makes no string, and an
        // entry past them missing. A parameter read from what a reader
        // enters may be no letters: an info at it (DIAGNOSTICS-2.9, #3798).
        for (name, source) in [
            ("from", &attrs.from),
            ("to", &attrs.to),
            ("step", &attrs.step),
            ("length", &attrs.length),
        ] {
            if let Some(source) = source
                && ctx.written_attr_nodes(name).is_some()
                && ctx.input_read_by(source).is_some()
            {
                let tag = ctx.component_type().tag();
                may_empty(ctx, name, tag);
            }
        }
        let case = letters_case(ctx, &attrs);
        let cases: &[bool] = match case {
            Some(lower) => &[lower][..],
            None => &[true, false][..],
        };
        for &lower in cases {
            for n in 1..=MAX_LETTERS {
                ctx.intern(&crate::program::texts::letters(n, lower));
            }
        }
        lowercase = match (case, attrs.from.as_ref().or(attrs.to.as_ref())) {
            (Some(lower), _) => Wire::constant(if lower { 1.0 } else { 0.0 }),
            (None, Some(source)) => {
                let held = wiring.hidden(source.clone());
                Wire::computed(OpSpec::Sym(SymKind::LettersLowercase), vec![held])
            }
            (None, None) => unreachable!("a case read in the tick reads a parameter"),
        };
        attrs.from = letters_number(ctx, &mut wiring, "from", attrs.from.take())?;
        attrs.to = letters_number(ctx, &mut wiring, "to", attrs.to.take())?;
    }
    if !letters {
        invalid_infos(ctx, &attrs);
    }
    let hide = Wire::scalar(attrs.hide, GivenId::Attr(attr::hide, 0));
    let given = [attrs.from, attrs.to, attrs.step, attrs.length];
    if given.iter().all(Option::is_some) {
        return Err(Error::UnsupportedFor {
            reason: "allFour",
            message: "<sequence> with from, to, step and length all given".into(),
        });
    }
    // Each reference to a static sequence among the excludes is its
    // entries (ADR 0041, decision 9).
    // So is one to a collection or a list input its items.
    let exclude = ctx.list_entries(attrs.exclude, f64::INFINITY)?;
    let (exclude, live) = live_excludes(ctx, exclude)?;
    let counted_by = live.map(|(count, room)| {
        let count = count.port(&mut wiring);
        wiring.caps(count, room, room);
        count
    });
    let exclude = exclude
        .into_iter()
        .map(|entry| {
            Ok(match entry {
                // A letter's number; a reference to a text, its letters'
                // number in the tick (`SymKind::LetterNumber`).
                ListEntry::Text(_, text) if letters => {
                    // Text that is no letters excludes nothing.
                    letters_to_number(&text).map_or_else(Source::absent, Source::constant)
                }
                ListEntry::Ref(p) if letters => Source::reference(p),
                ListEntry::Math(_) if letters => Source::absent(),
                ListEntry::Text(_, text) => Source::given(excluded_number(&text)?),
                ListEntry::Math(id) => Source::math(id),
                // A label is no number (REFERENCES-2.2, #4976).
                ListEntry::Ref(p) => match ctx.blank_label(p) {
                    true => Source::absent(),
                    false => Source::reference(p),
                },
            })
        })
        .collect::<Result<Vec<Source>>>()?;
    if exclude.len() > MAX_EXCLUDE {
        return Err(Error::Unsupported(format!(
            "<sequence> whose count follows a value, excluding more than {MAX_EXCLUDE} values"
        )));
    }
    // Of literal parameters, all it counts is known now: a literal count
    // is within what a choice or an index in an iteration may be.
    let known = |s: &Source| match s {
        Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) => Some(*v),
        _ => None,
    };
    let fixed = (!letters && given.iter().flatten().all(|s| known(s).is_some())).then(|| {
        let [from, to, step, length] = given.each_ref().map(|s| s.as_ref().and_then(known));
        crate::program::sequence_parameters(from, to, step, length)
    });
    exclude_info(ctx, &exclude, |v| {
        fixed.flatten().is_some_and(|(from, step, n)| {
            let k = (v - from) / step;
            (k - k.round()).abs() < 1e-9 && k.round() >= 0.0 && k.round() < n
        })
    });
    let known_count = (given.iter().flatten().all(|s| known(s).is_some()) && exclude.is_empty())
        .then(|| {
            let [from, to, step, length] = given.each_ref().map(|s| s.as_ref().and_then(known));
            crate::program::sequence_parameters(from, to, step, length)
        })
        .flatten()
        .filter(|(from, step, n)| from.is_finite() && step.is_finite() && n.is_finite())
        .map(|(_, _, n)| n.max(0.0));
    let mut mask = 0u8;
    let mut inputs = Vec::new();
    let mut held_at = [None; 4];
    for (bit, source) in given.into_iter().enumerate() {
        if let Some(source) = source {
            mask |= 1 << bit;
            // Read as a number, as the excludes below are: a math's
            // expression evaluated (`length="$v"` of a repeat's math).
            let reference = matches!(source, Source::Flow(Flow::Alias(_)));
            let held = wiring.hidden(source);
            let held = match reference {
                true => wiring.hidden(Source::value_of(held, held)),
                false => held,
            };
            held_at[bit] = Some(held);
            inputs.push(held);
        }
    }
    let at = Props::PORTS;
    // Each is what is written, or its default, where the others don't give
    // it, so what an iteration reads of it follows nothing else: a shorter
    // length undoes nothing a reader did in one it drops, and a write
    // through an entry's product goes to the other factor.
    // A sequence of letters steps by whole letters (`sequence.letters`).
    if letters {
        mask |= crate::program::WHOLE_STEPS;
    }
    let counted = wiring.hidden_vector(VecOp::SequenceParams { given: mask }, inputs);
    let [from_at, to_at, step_at, length_at] = held_at;
    let own = |held: Option<Port>, given_by_others: bool, k: usize| match held {
        Some(held) => Wire::own(held),
        None if given_by_others => Wire::own(counted[k]),
        None => Wire::constant(1.0),
    };
    let from = own(from_at, to_at.is_some(), 0);
    let to_gives_step = from_at.is_some() && to_at.is_some() && length_at.is_some();
    let step = own(step_at, to_gives_step, 1);
    let length = Wire::own(counted[2]);
    // Each read as a number: a math cell's expression evaluated (a math
    // list's entry), a number as it is.
    let exclude = exclude.into_iter().map(|source| {
        let reference = matches!(source, Source::Flow(Flow::Alias(_)));
        let held = wiring.hidden(source);
        if letters && reference {
            return Wire::computed(OpSpec::Sym(SymKind::LetterNumber), vec![held]);
        }
        Wire::from(Source::value_of(held, held))
    });
    let exclude = exclude.collect();
    let mut exclude = kept_by_count(&mut wiring, counted_by, exclude).into_iter();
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
    ] = std::array::from_fn(|_| exclude.next().unwrap_or_else(Wire::absent));
    let mut counted = vec![at.from, at.step, at.length];
    counted.extend(excludes());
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
        numComponents: match known_count {
            Some(n) => Wire::constant(n),
            None => Wire::computed(
                OpSpec::Vec(VecOp::SequenceCount {
                    n_exclude: MAX_EXCLUDE as u8,
                }),
                counted,
            ),
        },
        hide,
        lowercase,
    });
    Ok(wiring)
}

impl ComponentType {
    /// Whether an iteration of this type that a rebuild drops forgets
    /// what was written to it, so one brought back is the type's own: a
    /// structural sequence's entry, as the current core makes its
    /// replacements anew (#3799), and a child an `addChildren` added that a
    /// `deleteChildren` removed, added again as the `<callAction>` writes
    /// it (callAction.add-children, #5798). A repeat's iteration keeps its
    /// state.
    pub(crate) fn forgets_dropped_iterations(self) -> bool {
        matches!(
            self,
            ComponentType::StructuralSequence | ComponentType::AddedChildren
        )
    }
}

/// The most letters a sequence of letters whose parameters follow a value
/// shows (ADR 0104): the numbers 1 to 702, `a` to `zz`, whose letters the
/// compile interns; an entry past them is missing.
pub(crate) const MAX_LETTERS: u64 = 702;

/// Whether a sequence of letters with a parameter that follows a value
/// shows lower case, as the current core's `lowercase` reads it: unless its
/// `from`, else its `to`, is all upper case. None when that parameter is a
/// reference, read in the tick (`SymKind::LettersLowercase`).
/// The infos of a number sequence's parameters read from what a reader
/// enters, which may leave the sequence empty: there at the load and kept,
/// whatever the input holds then, as the compile decides them
/// (DIAGNOSTICS-2.2, DIAGNOSTICS-2.9, ADR 0013, #3798). Where the input's
/// starting value (its prefill, else empty) makes the parameter invalid,
/// in the current core's words.
fn invalid_infos(ctx: &mut PlanCtx<'_, '_>, attrs: &Attrs) {
    let length_valid: fn(f64) -> bool = |v| v.is_finite() && v.round() >= 0.0;
    let number_valid: fn(f64) -> bool = f64::is_finite;
    let params = [
        ("from", &attrs.from, number_valid),
        ("to", &attrs.to, number_valid),
        ("step", &attrs.step, number_valid),
        ("length", &attrs.length, length_valid),
    ];
    for (name, source, valid) in params {
        // A copy reports nothing: its source does, where it is written.
        let Some(source) = source else { continue };
        if ctx.written_attr_nodes(name).is_none() {
            continue;
        }
        // Read through other values (`<sum>1 $mi</sum>`), any value is
        // possible (#3798).
        let direct = ctx.input_read_by(source).is_some();
        let may = ctx.input_may_leave_invalid(source, valid).is_some()
            || !direct && ctx.attr_reads_an_input(name);
        if !may {
            continue;
        }
        // The number the input starts at, read by one reference to it.
        let starts_invalid = match source {
            Source::Flow(Flow::Alias(Arg::Ref(p, crate::compile::ir::Sel::Whole))) if direct => ctx
                .input_start_text(*p)
                .is_some_and(|start| !start.trim().parse::<f64>().is_ok_and(valid)),
            _ => false,
        };
        match name {
            _ if !starts_invalid => {
                let tag = ctx.component_type().tag();
                may_empty(ctx, name, tag)
            }
            "length" => ctx.info_at_attribute(
                Some("length"),
                "doenet-i0012",
                "Invalid length of sequence.  Must be a non-negative integer.",
                &[],
            ),
            "step" => ctx.info_at_attribute(
                Some("step"),
                "doenet-i0013",
                "Invalid step of sequence.  Must be a number for sequence of type number.",
                &[("type", "number".into())],
            ),
            _ => ctx.info_at_attribute(
                Some(name),
                "doenet-i0014",
                &format!("Invalid \"{name}\" of number sequence.  Must be a number."),
                &[("attribute", name.into())],
            ),
        }
    }
}

/// The info at parameter `name` of a `<tag>` that is read from what a
/// reader enters and leaves it with no values while that is no value it
/// takes (`cells-parameter-may-empty`, DIAGNOSTICS-2.9).
pub(crate) fn may_empty(ctx: &mut PlanCtx<'_, '_>, name: &str, tag: &str) {
    ctx.info_at_attribute(
        Some(name),
        "cells-parameter-may-empty",
        &format!(
            "`{name}` is read from what a reader enters. While that is no value it takes, this `<{tag}>` has no values."
        ),
        &[("attribute", name.into()), ("componentType", tag.into())],
    );
}

/// The info at an `exclude` read from what a reader enters, which leaves
/// nothing out while that is none of the values (sequence.exclude,
/// DIAGNOSTICS-2.9, #5973): at the load and kept. None where every value the
/// reader can give `valid` takes, a slider's. `entries` are what it lists.
pub(crate) fn exclude_info(
    ctx: &mut PlanCtx<'_, '_>,
    entries: &[Source],
    valid: impl Fn(f64) -> bool + Copy,
) {
    if ctx.written_attr_nodes("exclude").is_none() {
        return;
    }
    let mut through = false;
    let may = entries.iter().any(|s| {
        through |= matches!(s, Source::Flow(_)) && ctx.input_read_by(s).is_none();
        ctx.input_may_leave_invalid(s, valid).is_some()
    });
    if may || through && ctx.attr_reads_an_input("exclude") {
        ctx.info_at_attribute(
            Some("exclude"),
            "cells-setting-default",
            "`exclude` is read from what a reader enters. What they enter that is none of the values leaves nothing out.",
            &crate::compile::diagnostics::meanwhile_args(
                "exclude",
                crate::compile::diagnostics::Meanwhile::NothingLeftOut,
            ),
        );
    }
}

fn letters_case(ctx: &PlanCtx<'_, '_>, attrs: &Attrs) -> Option<bool> {
    let Some(source) = attrs.from.as_ref().or(attrs.to.as_ref()) else {
        return Some(true);
    };
    ctx.source_text(source)
        .map(|text| !text.chars().all(|c| c.is_ascii_uppercase()))
}

/// A letters parameter (`from`, `to`) as its number: a literal's, else the
/// text a reference names read as letters in the tick
/// (`SymKind::LetterNumber`).
fn letters_number(
    ctx: &PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    name: &str,
    source: Option<Source>,
) -> Result<Option<Source>> {
    let Some(source) = source else {
        return Ok(None);
    };
    Ok(Some(match ctx.source_text(&source) {
        Some(text) => {
            Source::constant(letters_to_number(&text).ok_or_else(|| Error::BadValue {
                attr: name.into(),
                text: text.trim().into(),
            })?)
        }
        None => {
            let held = wiring.hidden(source);
            Source::computed(OpSpec::Sym(SymKind::LetterNumber), vec![held])
        }
    }))
}

/// A sequence of letters' run from its literal parameters (`from` and
/// `to` letters, `step` and `length` numbers); its excludes are counted
/// apart.
fn letters_of(ctx: &PlanCtx<'_, '_>, attrs: &Attrs) -> Result<super::typed_sequence::LetterRun> {
    let text = |name: &str, s: &Option<Source>| match s {
        None => Ok(None),
        Some(s) => ctx.source_text(s).map(Some).ok_or_else(|| {
            Error::Unsupported(format!(
                "<sequence type=\"letters\"> whose `{name}` follows a value: only its excludes may"
            ))
        }),
    };
    let length = match &attrs.length {
        None => None,
        Some(s) => Some(
            text("length", &Some(s.clone()))?
                .and_then(|t| t.trim().parse().ok())
                .ok_or_else(|| Error::BadValue {
                    attr: "length".into(),
                    text: String::new(),
                })?,
        ),
    };
    letter_run_of_any(&TypedParams {
        from: text("from", &attrs.from)?,
        to: text("to", &attrs.to)?,
        step: text("step", &attrs.step)?,
        length,
        exclude: Vec::new(),
    })
}

/// A math sequence whose length follows a value (CORE-REQUESTS row 96):
/// `from` and `step` math written (1 by default), `length` any number, its
/// count; each item `from + (k - 1) step` ([`SymKind::SequenceTerm`]).
/// `to`, which would count it by dividing expressions, and `exclude` are
/// refused.
fn plan_maths(ctx: &mut PlanCtx<'_, '_>, mut attrs: Attrs) -> Result<ElemWiring> {
    if attrs.to.is_some() || attrs.length.is_none() {
        return Err(Error::Unsupported(
            "<sequence type=\"math\"> whose count follows a value with a `to`, or no `length`"
                .into(),
        ));
    }
    // Its excludes as math, each term equal to one left out (#3799): math
    // text written, or a value read.
    let exclude = ctx.list_entries(std::mem::take(&mut attrs.exclude), f64::INFINITY)?;
    let (exclude, live) = live_excludes(ctx, exclude)?;
    let exclude: Vec<Source> = exclude
        .into_iter()
        .map(|entry| match entry {
            ListEntry::Text(_, text) => match ctx.entry_math(&ListEntry::Text(0, text)) {
                Some(id) => Source::sym_expr(id, crate::program::Post::None),
                None => Source::absent(),
            },
            ListEntry::Math(id) => Source::sym_expr(id, crate::program::Post::None),
            ListEntry::Ref(p) if ctx.blank_label(p) => Source::absent(),
            // A math cell of the value read, a number's as math.
            ListEntry::Ref(p) => ctx
                .operand_expr(&Source::reference(p))
                .map_or_else(Source::absent, |id| {
                    Source::sym_expr(id, crate::program::Post::None)
                }),
        })
        .collect();
    exclude_info(ctx, &exclude, |_| false);
    if exclude.len() > MAX_EXCLUDE {
        return Err(Error::Unsupported(format!(
            "<sequence type=\"math\"> whose count follows a value, excluding more than {MAX_EXCLUDE} values"
        )));
    }
    let length_text = attrs.length.as_ref().and_then(|l| ctx.source_text(l));
    if !exclude.is_empty()
        && length_text
            .and_then(|t| t.trim().parse::<f64>().ok())
            .is_some_and(|l| l > crate::program::MAX_MATH_TERMS as f64)
    {
        return Err(Error::Unsupported(format!(
            "<sequence type=\"math\"> with an `exclude` that reads a value, of more than {} terms",
            crate::program::MAX_MATH_TERMS
        )));
    }
    let mut wiring = ElemWiring::of(ctx.component_type());
    let counted_by = live.map(|(count, room)| {
        let count = count.port(&mut wiring);
        wiring.caps(count, room, room);
        count
    });
    let math =
        |ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, name: &'static str| -> Result<Wire> {
            if let Some(nodes) = ctx.written_attr_nodes(name) {
                let mt = ctx.math_text(&nodes)?;
                let id = ctx.sym_math(&nodes, &mt)?;
                return Ok(Wire::from(Source::sym_expr(id, crate::program::Post::None)));
            }
            // A copy's, the other sequence's.
            if let Some((p, _, of)) = ctx.extended_value()
                && of == ComponentType::StructuralMathSequence
            {
                let of = Source::reference(ctx.with_prop(p, name)?);
                if let Some(id) = ctx.operand_expr(&of) {
                    return Ok(Wire::from(Source::sym_expr(id, crate::program::Post::None)));
                }
            }
            let one = crate::sym::Tree::Num(1.0);
            Ok(Wire::own(super::typed_sequence::math_port(wiring, one)))
        };
    let from = math(ctx, &mut wiring, "from")?;
    let step = math(ctx, &mut wiring, "step")?;
    let hide = Wire::scalar(attrs.hide, GivenId::Attr(attr::hide, 0));
    let length = attrs.length.expect("a length, checked above");
    let at = Props::PORTS;
    // Its count: the terms left (`SymKind::SequenceTermsLeft`), else the
    // length.
    let num_components = if exclude.is_empty() {
        Wire::from(length.clone())
    } else {
        let mut args = vec![at.length, at.from, at.step];
        args.extend(excludes());
        Wire::computed(
            OpSpec::Sym(SymKind::SequenceTermsLeft {
                n_exclude: MAX_EXCLUDE as u8,
                count: true,
            }),
            args,
        )
    };
    let exclude = exclude.into_iter().map(Wire::from).collect();
    let mut exclude = kept_by_count(&mut wiring, counted_by, exclude).into_iter();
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
    ] = std::array::from_fn(|_| exclude.next().unwrap_or_else(Wire::absent));
    wiring.set_planned(Planned {
        from,
        step,
        length: Wire::from(length),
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
        numComponents: num_components,
        hide,
        lowercase: Wire::constant(1.0),
    });
    Ok(wiring)
}

/// The structural sequence of maths: its item a math value, term `k` of
/// the sequence ([`plan_maths`]).
pub(crate) const MATHS: ComponentDef = DEFINITION.item(ItemDecl {
    ty: ComponentType::MathValue,
    wire: math_item,
});

/// Entry `k` of a math sequence: `from + (k - 1) step`, or with an
/// `exclude` written the `k`-th term left (#3799).
fn math_item(ctx: &mut ItemCtx<'_>) -> Vec<(Port, Wire)> {
    let at = Props::PORTS;
    let value = if ctx.owner_writes("exclude") {
        let mut args = vec![
            ctx.index(),
            ctx.owner(at.length),
            ctx.owner(at.from),
            ctx.owner(at.step),
        ];
        for x in excludes() {
            args.push(ctx.owner(x));
        }
        let left = SymKind::SequenceTermsLeft {
            n_exclude: MAX_EXCLUDE as u8,
            count: false,
        };
        ctx.computed(OpSpec::Sym(left), args)
    } else {
        let args = vec![ctx.index(), ctx.owner(at.from), ctx.owner(at.step)];
        ctx.computed(OpSpec::Sym(SymKind::SequenceTerm), args)
    };
    super::math_value::Planned {
        value: Wire::own(value),
    }
    .into_iter()
    .collect()
}

/// A `<repeatForSequence>` of numbers: a structural sequence's parameters,
/// excludes, count and item, with a repeat's template, tag and rendering,
/// so it goes over the values a `<sequence>` with the same attributes has
/// (#3793), and its iterations are rebuilt as the count changes.
pub(crate) const REPEAT_FOR: ComponentDef = {
    let mut def = repeat_for(DEFINITION);
    def.flags.internal = false;
    def
};

/// One of letters, or of maths, whose parameters follow a value (#3793):
/// one with literal parameters is counted when compiled
/// (`repeat_for_typed_sequence`).
pub(crate) const REPEAT_FOR_LETTERS: ComponentDef = repeat_for(LETTERS);
pub(crate) const REPEAT_FOR_MATHS: ComponentDef = repeat_for(MATHS);

const fn repeat_for(mut def: ComponentDef) -> ComponentDef {
    let base = crate::components::structure::repeat_for_typed_sequence::DEFINITION;
    def.tags = base.tags;
    def.children = base.children;
    def.renders = base.renders;
    // How many iterations it makes, as a repeat's are named.
    def.alternate_names = &[("numItems", "numComponents"), ("count", "numComponents")];
    def.flags = base.flags;
    def
}

/// The structural sequence of letters (ADR 0074): the same parameters and
/// count as a sequence of numbers, its item a `<text>`, the letters of the
/// number a sequence of numbers' item would hold.
pub(crate) const LETTERS: ComponentDef = DEFINITION.item(ItemDecl {
    ty: ComponentType::Text,
    wire: letters_item,
});

/// Entry `k` of a sequence of letters: a `<text>` holding the letters of
/// the `k`-th number left, in the sequence's case.
fn letters_item(ctx: &mut ItemCtx<'_>) -> Vec<(Port, Wire)> {
    let number = entry(ctx);
    let lowercase = ctx.owner(Props::PORTS.lowercase);
    let value = ctx.computed(OpSpec::Sym(SymKind::Letters), vec![number, lowercase]);
    super::text::planned(Wire::own(value), false)
        .into_iter()
        .collect()
}

/// What entry `k` is read from: its place, the sequence's `from` and `step`
/// and its excludes. The length, which only says how many there are, is the
/// longest any has: read as it is, an iteration a shorter one drops would
/// lose its value first, and what a reader did with it be undone.
fn entry_args(ctx: &mut ItemCtx<'_>) -> Vec<Port> {
    let at = Props::PORTS;
    let longest = ctx.constant(crate::limits::MAX_COMPONENTS as f64);
    let mut args = vec![ctx.index(), ctx.owner(at.from), ctx.owner(at.step), longest];
    for x in excludes() {
        args.push(ctx.owner(x));
    }
    args
}

/// The `k`-th number left (`VecOp::SequenceEntry`), from the sequence's
/// parameters and excludes, a hidden port of the item.
fn entry(ctx: &mut ItemCtx<'_>) -> Port {
    let args = entry_args(ctx);
    ctx.computed(
        OpSpec::Vec(VecOp::SequenceEntry {
            n_exclude: MAX_EXCLUDE as u8,
        }),
        args,
    )
}

/// Entry `k`: a `<number>` holding the `k`-th value left
/// (`VecOp::SequenceEntry`), from the sequence's parameters and excludes.
fn item(ctx: &mut ItemCtx<'_>) -> prop::number::Planned {
    let at = Props::PORTS;
    let args = entry_args(ctx);
    let entry = OpSpec::Vec(VecOp::SequenceEntry {
        n_exclude: MAX_EXCLUDE as u8,
    });
    if !ctx.owner_writes("fixed") {
        return prop::number::Planned {
            value: Wire::computed(entry, args),
        };
    }
    // With `fixed` written (`fixed="false"`), the entry takes a write,
    // which its hold decides, kept while the sequence's `from` and `step`
    // are those it was written at (#3799): a value written, missing while
    // none is, and the `from` and `step` it was written at.
    let computed = ctx.computed(entry, args);
    let written = ctx.given(GivenId::Children(0), NO_VALUE);
    let written_from = ctx.given(GivenId::Children(1), NO_VALUE);
    let written_step = ctx.given(GivenId::Children(2), NO_VALUE);
    let from = ctx.owner(at.from);
    let step = ctx.owner(at.step);
    prop::number::Planned {
        value: Wire::computed(
            OpSpec::Vec(VecOp::SequenceWritten),
            vec![computed, written, written_from, written_step, from, step],
        ),
    }
}

#[cfg(test)]
#[path = "structural_sequence.spec.rs"]
mod spec;
