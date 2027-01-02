//! `<tally>`: how many of its operands equal each category `categories`
//! names (ADR 0078), as the current core's `CountOperators.js` counts
//! them: a list of numbers, one per category in the order they are
//! declared, its children read as a list (ADR 0041) as `<sort>` reads
//! them ([`super::sort`]: bare text as numbers when every piece is one,
//! else as maths, unless `type` says), and the categories its second
//! named sequence (`categories`, ADR 0053), each as it was written.
//!
//! A category is compared with the operands the way they are read: as a
//! number when they are numbers or math and it is written as one (`1/2`
//! names a half), as true or false when they are booleans, else as text
//! ([`SymKind::Tally`]). A blank equals no category, nor does a number
//! with no value, NaN (a `<number>x</number>`), another NaN included,
//! unless the tally is of texts, where it is the text `NaN` (#4342). Two
//! written categories that compare equal are the current core's warning.
//!
//! Its list is capped (ADR 0041 decision 2, ADR 0086): with declared
//! categories, one entry per category, all live; with none, one entry
//! per operand, the first as many as there are distinct values
//! (`numComponents`, the live length) counting each in order
//! ([`SymKind::TallyDistinct`]), the rest the missing value and their
//! rows hidden, and `categories` the distinct values themselves.

use super::sort::{
    Mode, Operand, converting, live_count, live_operands, mode_of, none_past_cap, one_type,
    operand_ports, operands_of, pieces_of, real_number,
};
use crate::compile::api::LiveCount;
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::limits::{MAX_VEC_IN, byte};
use crate::program::{OpSpec, SymKind, VecOp};

component! {
    /// `<tally categories="4 3 2 1">1 4 1 2 2 2 4</tally>`: how many of
    /// its operands equal each category (`2, 0, 3, 2`), as a list of
    /// numbers (`numbers`, `number1`, ...), and the categories in the
    /// same order (`categories`). With no `categories`, the categories
    /// are the distinct values in order (`<tally>1 4 1</tally>` is `2, 1`
    /// of `1, 4`), a capped list as long as its operands whose live
    /// length is `numComponents`. A request cannot change a count.
    tags: ["tally"],
    flags: [copyable, joins_references],
    default_prop: numbers,
    props {
        // How many categories: the live length.
        numComponents: by_planner { rendered },
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
    }
    list {
        names: [numbers, values],
        item: number,
        values: number of Number,
        rendered: true,
        live: numComponents,
        sequences: [categories],
        // As many categories as counts: read whole, a list as long.
        sequence_live: [categories: numComponents],
    }
    // How many it holds, by a list's name (LISTS-2.5).
    alternate_names {
        numItems: numComponents,
    }
    // Whether a renderer shows the entries separated by commas.
    presentation { asList }
    attributes {
        r#type: Text,
        categories: Entries,
    }
    counted_entries { pieces: categories, count: one_each }
    children: List,
    planner: Plan(plan),
}

/// Its declared categories, which it counts one entry each (ADR 0078);
/// with none, its operands, at most one category each (ADR 0086).
fn categories(record: &Record) -> Vec<ListPiece> {
    let attrs = Attrs::of(record);
    if attrs.categories.is_empty() {
        attrs.children
    } else {
        attrs.categories
    }
}

/// One count per declared category; with none, one per distinct operand,
/// which only the run counts where there are several.
fn one_each(record: &Record, n: usize) -> Option<usize> {
    (n < 2 || !Attrs::of(record).categories.is_empty()).then_some(n)
}

/// What a piece of text written among maths is compared by: its number,
/// else the math as the engine prints it, as the tick compares it; None
/// for text that is no math, or a blank.
fn math_key(text: &str, opts: Option<&crate::sym::ParseOpts>) -> Option<Written> {
    let mut engine = crate::sym::Engine::new();
    let h = engine.parse_as(text.trim(), opts).ok()?;
    if engine.is_blank(h) {
        return None;
    }
    let v = engine.evaluate(h, None);
    Some(if v.is_nan() {
        Written::Text(engine.text(h))
    } else {
        Written::Number(v)
    })
}

/// What math `text` is compared by: Some(None) for a blank, or text that
/// doesn't parse, which is one, and equals nothing (VALUES-2.5, #4616).
fn told(text: &str, opts: Option<&crate::sym::ParseOpts>) -> Option<Option<Written>> {
    Some(math_key(text, opts))
}

/// An item equal to no declared category (`doenet-i0050`).
const OUTSIDE: &str = "doenet-i0050";

/// Two declared categories compare equal (`doenet-w0142`).
const REPEATED: &str = "doenet-w0142";

/// What a declared category written as text is compared by, the operands
/// read in `mode`.
#[derive(PartialEq)]
enum Written {
    Number(f64),
    Text(String),
}

/// One count per declared category, the outputs of [`SymKind::Tally`]
/// over the operands and what each category is compared by; the
/// categories as written, its named sequence `categories`.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let ty = ctx.component_type();
    let attrs = Attrs::of(ctx.record());
    // Categories written as nothing are an error at them, and it counts as
    // if they weren't written (DIAGNOSTICS-2.8, #4216).
    if ctx
        .written_attr_text("categories")
        .is_some_and(|t| t.trim().is_empty())
    {
        ctx.error_not_boxing(&Error::BadValue {
            attr: "categories".into(),
            text: String::new(),
        });
    }
    let empty = ctx.empty_list_kinds(&attrs.children);
    let entries = ctx.list_entries(attrs.children, f64::INFINITY)?;
    // A collection whose count only the run knows: its items past the
    // count are the missing value, which equals no category and is no
    // distinct value (ADR 0129, amended).
    let (entries, live, _) = live_operands(ctx, entries);
    let n = entries.len();
    if attrs.categories.is_empty() && n == 0 {
        if attrs.r#type.is_none() {
            one_type(ty, &mut [], &empty, false)?;
        }
        // No operands: nothing to count, and no category.
        let mut wiring = ElemWiring::with_list(ty, 0);
        wiring.set_sequence("categories", Vec::new());
        wiring.set_hides(Vec::new());
        wiring.set_planned(Planned {
            numComponents: Wire::constant(0.0),
        });
        return Ok(wiring);
    }
    // Plain text is maths, as a sort reads it (TYPES-2.6, #4180).
    let pieces = pieces_of(ctx, attrs.r#type.as_deref(), &entries, true);
    // Every item written as text, or as a `<number>`, `<math>` or `<text>`
    // of text alone: what the compile can compare with the
    // categories (`doenet-i0050`), and whether its text is as written (a
    // number's is its value's).
    let literal: Option<Vec<WrittenText>> = entries
        .iter()
        .map(|e| match e {
            ListEntry::Text(_, text) => Some(WrittenText {
                kind: ValueKind::Text,
                text: text.trim().to_string(),
                opts: None,
            }),
            ListEntry::Ref(p) => ctx.child_written_text(*p),
            ListEntry::Math(_) => None,
        })
        .collect();
    // The items a reader decides, each with every text it can hold where
    // the DoenetML shows them.
    let changing: Vec<Option<Vec<String>>> = if super::reader_decides_items(ctx, &entries) {
        entries
            .iter()
            .filter_map(|e| match e {
                ListEntry::Ref(p) if ctx.entry_written(e).is_none() => {
                    Some(ctx.texts_a_reader_gives(*p))
                }
                _ => None,
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut ops = operands_of(ctx, entries, pieces)?;
    // Its operands have one type, decided at load (LISTS-2.5); a written
    // `type` types every one of them.
    if attrs.r#type.is_none() {
        one_type(ty, &mut ops, &empty, false)?;
    }
    // A written `type` converts them (TYPES-2.6): maths of `type="text"`
    // are the texts they show.
    let mode = match attrs.r#type.as_deref().and_then(|t| converting(t, &ops)) {
        Some(mode) => mode,
        None => mode_of(ty, &ops)?,
    };
    if mode == Mode::Point {
        return Err(Error::Unsupported(
            "a <tally> of points or vectors: only numbers, texts, math and booleans are counted"
                .into(),
        ));
    }
    if attrs.categories.is_empty() {
        return plan_distinct(ctx, ops, mode, &live);
    }
    let cats = ctx.list_entries(attrs.categories, f64::INFINITY)?;
    let (cats, live_cats, _) = live_operands(ctx, cats);
    if !live_cats.is_empty() {
        return Err(Error::Unsupported(
            "`categories` of a <tally> given by a list whose length a value gives: write each category, such as `categories=\"$m[1] $m[2]\"`"
                .into(),
        ));
    }
    // A label is no number or math to count (REFERENCES-2.2, #4976).
    if mode != Mode::Text {
        for cat in &cats {
            if let ListEntry::Ref(p) = *cat {
                ctx.blank_label(p);
            }
        }
    }
    // A category read as math that doesn't parse is a blank, with an error
    // at the attribute, as at any attribute (VALUES-1.2, #4616): once.
    if mode == Mode::Math {
        let bad = cats.iter().find_map(|c| match c {
            ListEntry::Text(_, text) => {
                let text = text.trim();
                let parsed = crate::sym::Engine::new().parse_tree::<u32>(text);
                parsed.err().map(|reason| Error::BadMath {
                    text: text.to_string(),
                    reason,
                })
            }
            _ => None,
        });
        if let Some(error) = bad {
            ctx.error_at_attribute(
                "categories",
                error.code(),
                &error.to_string(),
                &error.args(),
            );
        }
    }
    let k = cats.len();
    let any_text = cats.iter().any(|c| matches!(c, ListEntry::Text(..)));
    if k >= MAX_VEC_IN {
        return Err(Error::Unsupported(format!(
            "<{}> of more than {} categories",
            ty.tag(),
            MAX_VEC_IN - 1
        )));
    }
    let mut wiring = ElemWiring::with_list(ty, k);
    let values = operand_ports(ctx, &mut wiring, &ops, mode, true)?;
    // Each category as written (its entry of `categories`) and what it is
    // compared by.
    let mut shown = Vec::with_capacity(k);
    let mut keys = Vec::with_capacity(k);
    let mut written = Vec::with_capacity(k);
    // Those that name a number, a math or a text written elsewhere.
    let mut named = Vec::new();
    for (j, c) in cats.into_iter().enumerate() {
        match c {
            ListEntry::Text(_, text) => {
                let text = text.trim().to_string();
                let id = GivenId::Attr(attr::categories, j as u32);
                let s = wiring.hidden_wire(Wire::given_text(id, ctx.intern(&text)));
                // Among maths, the math it writes (TYPES-2.6, #4180): a
                // number when it is one, else compared as a math.
                if mode == Mode::Math && real_number(&text).is_none() {
                    let parsed = crate::sym::Engine::new().parse_tree(&text).ok();
                    let m = wiring.hidden_wire(Wire::given_math(
                        GivenId::Attr(attr::categories, (k + j) as u32),
                        parsed,
                    ));
                    keys.push(m);
                    written.push(told(&text, None));
                    shown.push(Wire::own(s));
                    continue;
                }
                let by = match mode {
                    Mode::Number | Mode::Math => real_number(&text).map(Written::Number),
                    Mode::Boolean if text.eq_ignore_ascii_case("true") => {
                        Some(Written::Number(1.0))
                    }
                    Mode::Boolean if text.eq_ignore_ascii_case("false") => {
                        Some(Written::Number(0.0))
                    }
                    _ => None,
                };
                keys.push(match by {
                    Some(Written::Number(v)) => wiring.hidden(Source::constant(v)),
                    // Among numbers, one with no value is NaN, which equals
                    // nothing (#4342).
                    None if mode == Mode::Number => wiring.hidden(Source::constant(NO_VALUE)),
                    _ => s,
                });
                written.push(Some(Some(by.unwrap_or(Written::Text(text)))));
                shown.push(Wire::own(s));
            }
            ListEntry::Ref(p) => {
                // A math as the items are: the math itself, not its number,
                // or its text (#4180).
                let kind = ctx.entry_kind(&c);
                let s = match (mode, kind) {
                    (Mode::Math | Mode::Text, Some(kind @ ValueKind::Math)) => {
                        let math = Operand {
                            entry: ListEntry::Ref(p),
                            kind,
                            blank: false,
                        };
                        operand_ports(ctx, &mut wiring, &[math], mode, true)?[0]
                    }
                    _ => wiring.hidden(Source::reference(p)),
                };
                keys.push(s);
                written.push(None);
                named.extend(ctx.child_written_text(p).map(|w| (j, w)));
                // Beside one written, which is a text, it is listed as its
                // text: its entries are read as of one kind.
                let text = kind
                    .filter(|&k| any_text && k != ValueKind::Text)
                    .and_then(|k| crate::components::values::text::shown(ctx, &mut wiring, p, k));
                let s = text.map_or(s, |text| wiring.hidden(text));
                shown.push(Wire::own(s));
            }
            ListEntry::Math(_) => {
                return Err(Error::Unsupported(
                    "math with a reference inside its brackets among a <tally>'s categories".into(),
                ));
            }
        }
    }
    let repeated = written
        .iter()
        .enumerate()
        .any(|(i, a)| matches!(a, Some(Some(_))) && written[i + 1..].iter().any(|b| b == a));
    if repeated {
        ctx.warn(
            REPEATED,
            "`categories` names the same category more than once. Each count reports the values equal to its own category, so the repeated ones all report the same number.",
        );
    }
    // What a reader could make a second of one category, or no category's
    // (DIAGNOSTICS-2.9, #5180, #4180).
    if !repeated && k > 1 && ctx.attr_reads_an_input("categories") {
        ctx.info_at_attribute(
            None,
            "cells-tally-category-may-repeat",
            "`categories` is read from what a reader enters. While it names a category twice, each of its places has the same count.",
            &[],
        );
    }
    let counted = |text: &String| {
        written.iter().any(|w| match w {
            Some(Some(Written::Number(v))) => real_number(text) == Some(*v),
            Some(Some(Written::Text(t))) => t == text.trim(),
            _ => false,
        })
    };
    if changing
        .iter()
        .any(|texts| !texts.as_ref().is_some_and(|t| t.iter().all(counted)))
    {
        ctx.info_at_attribute(
            None,
            "cells-tally-item-may-be-uncounted",
            "What this `<tally>` counts is read from what a reader enters. While an item equals no category, it isn't counted.",
            &[],
        );
    }
    // An item equal to no category isn't counted: an info, where the
    // DoenetML decides it, every item and category written as numbers or
    // as texts compared as written (DIAGNOSTICS-2.2, #3949, #4180).
    if let Some(items) = &literal {
        // What each is compared by; None inside for a blank, or a number
        // with no value, NaN (#4342), which equal nothing, and None where
        // it can't be told.
        let key = |w: &WrittenText| match (mode, w.text.as_str()) {
            (Mode::Number | Mode::Math, "") => Some(None),
            (Mode::Number, text) => Some(real_number(text).map(Written::Number)),
            (Mode::Math, text) => told(text, w.opts.as_ref()),
            (Mode::Text, text) => match w.kind {
                ValueKind::Text => Some(Some(Written::Text(text.to_string()))),
                // A math's text is as it is shown; a number's isn't told.
                ValueKind::Math => math_key(text, w.opts.as_ref())
                    .filter(|k| matches!(k, Written::Text(_)))
                    .map(Some),
                _ => None,
            },
            _ => None,
        };
        let mut cats: Vec<Option<Option<Written>>> = written;
        for (j, w) in named {
            cats[j] = key(&w);
        }
        let items: Option<Vec<Option<Written>>> = items.iter().map(key).collect();
        if cats.iter().all(Option::is_some)
            && items.is_some_and(|items| {
                items
                    .into_iter()
                    .any(|x| x.is_none() || !cats.contains(&Some(x)))
            })
        {
            ctx.info_at_attribute(
                None,
                OUTSIDE,
                "Some values matched none of the declared categories, so they were not counted.",
                &[],
            );
        }
    }
    // No operand, or no category (a list that holds nothing): none to count.
    let counts: Vec<Wire> = if n == 0 || k == 0 {
        (0..k).map(|_| Wire::constant(0.0)).collect()
    } else {
        counted_in_parts(&mut wiring, &values, &keys, &|wiring, part| {
            let head = wiring.hidden(Source::computed(
                OpSpec::Sym(SymKind::Tally {
                    n: byte(part.len()),
                    k: byte(k),
                    kinds: 0,
                }),
                part.iter().chain(&keys).copied().collect(),
            ));
            wiring.outputs(head, k)
        })
        .into_iter()
        .map(Wire::own)
        .collect()
    };
    // More items than it reads: no count, not that of some.
    let counts = if live.is_empty() {
        counts
    } else {
        let live = live_count(&mut wiring, ctx.live_cap(), 0, &live);
        none_past_cap(&mut wiring, live, counts)
    };
    wiring.set_entries(counts);
    wiring.set_sequence("categories", shown);
    // Every declared category is live.
    wiring.set_hides((0..k).map(|_| Wire::constant(0.0)).collect());
    wiring.set_planned(Planned {
        numComponents: Wire::constant(k as f64),
    });
    Ok(wiring)
}

/// What `count` counts among `values`, by `keys` (categories, or cut
/// points): in parts of as many as one operator reads beside the keys,
/// each output the sum of the parts'.
pub(super) fn counted_in_parts(
    wiring: &mut ElemWiring,
    values: &[Port],
    keys: &[Port],
    count: &dyn Fn(&mut ElemWiring, &[Port]) -> Vec<Port>,
) -> Vec<Port> {
    let most = MAX_VEC_IN - keys.len();
    let mut parts = values.chunks(most);
    let mut sums = count(wiring, parts.next().unwrap_or_default());
    for part in parts {
        let more = count(wiring, part);
        for (sum, more) in sums.iter_mut().zip(more) {
            *sum = wiring.hidden(Source::computed(OpSpec::Add, vec![*sum, more]));
        }
    }
    sums
}

/// A tally with no declared categories (ADR 0086): a capped list, one
/// entry per operand, of [`SymKind::TallyDistinct`]'s outputs: as many
/// live as there are distinct values, each counting one in order, its
/// category the first operand equal to it (shown: a request on it is
/// dropped), the rest the missing value and their rows hidden.
fn plan_distinct(
    ctx: &mut PlanCtx<'_, '_>,
    ops: Vec<Operand>,
    mode: Mode,
    live: &[LiveCount],
) -> Result<ElemWiring> {
    let ty = ctx.component_type();
    let n = ops.len();
    if n > 64 {
        return Err(Error::Unsupported(format!(
            "<{}> of more than 64 operands with no `categories`",
            ty.tag()
        )));
    }
    let mut wiring = ElemWiring::with_list(ty, n);
    let values = operand_ports(ctx, &mut wiring, &ops, mode, true)?;
    let head = wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::TallyDistinct {
            n: byte(n),
            kinds: 0,
        }),
        values.clone(),
    ));
    let out = |wiring: &mut ElemWiring, j: usize| {
        wiring.hidden(Source::Flow(Flow::VecOut(head, byte(j))))
    };
    let shown: Vec<Port> = values
        .iter()
        .map(|&v| wiring.hidden(Source::computed(OpSpec::Shown, vec![v])))
        .collect();
    let mut categories = Vec::with_capacity(n);
    let mut counts = Vec::with_capacity(n);
    for k in 0..n {
        let first = out(&mut wiring, 1 + k);
        let mut args = vec![first];
        args.extend(&shown);
        categories.push(Source::computed(OpSpec::Vec(VecOp::Choose { n: byte(n) }), args).into());
        counts.push(Wire::own(out(&mut wiring, 1 + n + k)));
    }
    // More items than it reads: none counted, not some.
    let head = if live.is_empty() {
        head
    } else {
        let live = live_count(&mut wiring, ctx.live_cap(), 0, live);
        let distinct = none_past_cap(&mut wiring, live, vec![Wire::own(head)]);
        wiring.hidden_wire(distinct.into_iter().next().expect("one of one"))
    };
    wiring.set_entries(counts);
    wiring.set_sequence("categories", categories);
    wiring.hide_past(head, None);
    wiring.set_planned(Planned {
        numComponents: Wire::own(head),
    });
    Ok(wiring)
}

#[cfg(test)]
#[path = "tally.spec.rs"]
mod spec;
