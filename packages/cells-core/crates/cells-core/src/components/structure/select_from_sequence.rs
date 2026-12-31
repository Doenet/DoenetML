//! `<selectFromSequence>`: its definition and its planner.

use super::combinations::{self, ComboEntry};
use super::select_prime_numbers::order;
use super::select_random_numbers::{
    Decides, draw_count, picks, plan_draws_avoiding, plan_draws_with,
};
use crate::compile::api::*;
use crate::compile::ir::Sel;
use crate::components::define::*;
use crate::components::values::typed_sequence::{
    SeqKind, TypedParams, choose, letter_run, letters_to_number, math_port, math_values_probed,
};
use crate::error::{Error, Result};
use crate::limits::{MAX_WIDE_VEC_IN, byte};
use crate::program::{
    Avoid, Dist, Order, VecOp, sequence_count, sequence_index, sequence_parameters,
};

component! {
    /// `<selectFromSequence from to step length exclude numToSelect
    /// withReplacement sort>`: `numToSelect` numbers of the sequence `from,
    /// from + step, ..., to` (1 to 10 by default, `length` counting it as
    /// a `<sequence>` does), less what it excludes, drawn at load from the
    /// document seed, no value twice unless `withReplacement`, in the
    /// order drawn unless `sort` says otherwise. Its picks are its list
    /// (`values`, `number1`, ...), each its own row (ADR 0041), and `value`
    /// is the first, so a select of one reads as a number. The parameters
    /// may read any value no student can change (ADR 0037), which the
    /// check makes sure of, with every draw possible; a `numToSelect` that
    /// is no literal makes it a capped list whose live length is the count
    /// (ADR 0129). A copy draws what its referent drew unless it gives a
    /// parameter of its own (ADR 0059). `type="letters"` and `type="math"`
    /// draw among the values a `<sequence>` of that type lists, counted
    /// when the document is compiled, which a draw of their places picks
    /// (ADR 0074). Several values avoid the combinations
    /// `excludeCombinations` names (`(1 _ 3)`, `_` any value) and, with
    /// `coprime`, a common factor: drawn again until they do (ADR 0079).
    tags: ["selectFromSequence"],
    flags: [copyable],
    default_prop: values,
    props {
        // How many it picks: `numItems`, the one name a collection's count
        // has (LISTS-2.3).
        numItems: list_len { rendered },
        value: by_planner,
        hide: by_planner { rendered },
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
    }
    list {
        names: [values, selectedValues, numbers],
        item: number,
        values: number of Number,
        rendered: true,
        live: numItems,
    }
    // Whether a renderer shows the entries separated by commas.
    presentation { asList }
    attributes {
        from: Scalar,
        to: Scalar,
        step: Scalar,
        length: Scalar,
        numToSelect: Literal(1.0),
        r#type: Text,
        exclude: Entries,
        excludeCombinations: Entries,
        coprime: Flag(false),
        sort: TextOrRef,
        withReplacement: Flag(false),
        hide: Flag(false),
    }
    static_count: count,
    children: None,
    planner: Plan(plan),
}

impl crate::components::ComponentType {
    /// Whether the type has a `text`, `latex` and `math` of the number it
    /// picks, where it picks one number (CHOICES-1.8, #5224): a
    /// `<selectFromSequence>`'s.
    pub(crate) fn shows_its_one_number(self) -> bool {
        self == crate::components::ComponentType::SelectFromSequence
    }
}

/// `coprime` beside one number drawn (#3933).
pub(crate) const COPRIME_ONE: (&str, &str) = (
    "cells-coprime-one",
    "`coprime` is ignored, because only one number is selected.",
);

/// What decides its draw: every parameter of the sequence, how many it
/// draws and whether one may come twice. Not the order it shows them in,
/// nor whether it is hidden: a copy sorting what its referent drew draws
/// the same numbers (ADR 0059).
const DRAW_ON: DrawOn = DrawOn {
    attrs: &[
        attr::from,
        attr::to,
        attr::step,
        attr::length,
        attr::numToSelect,
        attr::r#type,
        attr::exclude,
        attr::excludeCombinations,
        attr::withReplacement,
        attr::coprime,
    ],
    children: false,
    resample: None,
};

/// `from`, `step` and `to` as the planner wires them: the attributes
/// themselves when `to` is given and `length` is not, else, from literal
/// parameters, the sequence a `<sequence>` counts from whichever are
/// given (1 to 10 by default); from any other, those written, which the
/// draw works its sequence out from ([`Bounds::Written`]).
fn bounds(attrs: &Attrs) -> Result<Bounds> {
    let literal = |source: &Option<Source>| match source {
        None => Some(None),
        Some(Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v))) => Some(Some(*v)),
        Some(_) => None,
    };
    // With no `from`, literal `to` and `step` count the run down from
    // `to` toward 1, as a `<sequence>` counts it, below.
    let counted_down = attrs.from.is_none()
        && literal(&attrs.to).flatten().is_some()
        && literal(&attrs.step).is_some();
    if let (Some(to), None) = (&attrs.to, &attrs.length)
        && !counted_down
    {
        let one = || Source::constant(1.0);
        return Ok(Bounds::Ready(
            attrs.from.clone().unwrap_or_else(one),
            attrs.step.clone().unwrap_or_else(one),
            to.clone(),
        ));
    }
    let (Some(from), Some(to), Some(step), Some(length)) = (
        literal(&attrs.from),
        literal(&attrs.to),
        literal(&attrs.step),
        literal(&attrs.length),
    ) else {
        // A parameter read from elsewhere: the draw works the sequence
        // out from those written, as a `<sequence>` whose count follows
        // a value does, and the check proves it can be drawn from, or
        // refuses each that reads an input (CHOICES-2.3, #3896).
        if [&attrs.from, &attrs.to, &attrs.step, &attrs.length]
            .iter()
            .all(|s| s.is_some())
        {
            return Err(Error::UnsupportedFor {
                reason: "allFour",
                message: "<selectFromSequence> with from, to, step and length all given".into(),
            });
        }
        return Ok(Bounds::Written([
            attrs.from.clone(),
            attrs.to.clone(),
            attrs.step.clone(),
            attrs.length.clone(),
        ]));
    };
    let (from, step, length) =
        sequence_parameters(from, to, step, length).ok_or_else(|| Error::UnsupportedFor {
            reason: "allFour",
            message: "<selectFromSequence> with from, to, step and length all given".into(),
        })?;
    if !(length.is_finite() && length >= 1.0 && length.fract() == 0.0) {
        return Err(Error::BadValue {
            attr: "length".into(),
            text: length.to_string(),
        });
    }
    let to = from + step * (length - 1.0);
    Ok(Bounds::Ready(
        Source::constant(from),
        Source::constant(step),
        Source::constant(to),
    ))
}

/// A selection's sequence, as [`bounds`] finds it.
enum Bounds {
    /// Its `from`, `step` and `to`.
    Ready(Source, Source, Source),
    /// Its `from`, `to`, `step` and `length` as written, some read from
    /// elsewhere, its sequence worked out as the document runs.
    Written([Option<Source>; 4]),
}

/// The `from`, `step` and `to` of the sequence `given` (`from`, `to`,
/// `step` and `length`, those written) makes, worked out in `wiring`
/// (`VecOp::SequenceParams`): `to` is its last value, `from + step
/// (length - 1)`.
fn worked_out(wiring: &mut ElemWiring, given: [Option<Source>; 4]) -> Vec<Source> {
    let mut mask = 0u8;
    let mut inputs = Vec::new();
    for (bit, source) in given.into_iter().enumerate() {
        if let Some(source) = source {
            mask |= 1 << bit;
            inputs.push(wiring.hidden(source));
        }
    }
    let [from, step, length] =
        wiring.hidden_vector(VecOp::SequenceParams { given: mask }, inputs)[..]
    else {
        unreachable!("a sequence's three parameters")
    };
    let steps = wiring.hidden(Source::computed_k(OpSpec::Sub, length, 1.0));
    let span = wiring.hidden(Source::computed(OpSpec::Mul, vec![step, steps]));
    let to = wiring.hidden(Source::computed(OpSpec::Add, vec![from, span]));
    vec![Source::own(from), Source::own(step), Source::own(to)]
}

/// Its picks, from `from, from + step, ..., to` less what it excludes. One
/// pick is a `VecOp::SequencePick` over hidden ports, the draw, `from`,
/// `step`, `to` and each exclude, which the draw, a scope constant,
/// indexes; several are a `VecOp::Draws` of the sequence over the same
/// ports ([`plan_draws_avoiding`]). Either folds where its parameters are
/// constants of its scope or one around it. The planner does no
/// arithmetic on a parameter that is no literal: whether the sequence is
/// ever too short is the check's.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    // In an iteration in a `copyWithState`, what a module attribute
    // written on it passes is not taken (`PlanCtx::known_list_texts`).
    ctx.warn_held_module_attrs();
    let mut attrs = Attrs::of(ctx.record());
    let kind = SeqKind::of(attrs.r#type.as_deref());
    let n = std::mem::replace(&mut attrs.numToSelect, Ok(1.0));
    let (n, live) = picks(
        ctx,
        "numToSelect",
        n,
        false,
        super::select_random_numbers::DRAWS_AT_ONCE,
    )?;
    let written = std::mem::take(&mut attrs.excludeCombinations);
    if live.is_some() && (!written.is_empty() || kind != SeqKind::Number) {
        return Err(Error::Unsupported(
            "<selectFromSequence> of letters or math, or with excludeCombinations, and a numToSelect that is no literal".into(),
        ));
    }
    let has_combos = !written.is_empty();
    let combos = combinations::parse(ctx, written, n)?;
    // `coprime` is the current core's warning, and ignored, beside
    // `excludeCombinations` and on letters or math (ADR 0079).
    let mut coprime = Decides::of(ctx, "coprime", &attrs.coprime)?;
    if coprime.at_hardest(true) && kind != SeqKind::Number {
        ctx.warn_at_attribute(
            "coprime",
            "doenet-w0051",
            "coprime ignored since not selecting numbers",
            &[],
        );
        coprime = false.into();
    } else if coprime.at_hardest(true) && has_combos {
        ctx.warn_at_attribute(
            "coprime",
            "doenet-w0052",
            "coprime ignored since excludeCombinations specified",
            &[],
        );
        coprime = false.into();
    }
    if kind != SeqKind::Number {
        return plan_typed(ctx, attrs, kind, n, combos);
    }
    let exclude = exclude_sources(ctx, std::mem::take(&mut attrs.exclude))?;
    let bounds = bounds(&attrs)?;
    let order = order(ctx, attrs.sort)?;
    let hide = Wire::scalar(attrs.hide, GivenId::Attr(attr::hide, 0));
    let replace = Decides::of(ctx, "withReplacement", &attrs.withReplacement)?;
    let (from, step, to) = match bounds {
        Bounds::Ready(from, step, to) => (from, step, to),
        Bounds::Written(given) => {
            if has_combos || coprime.at_hardest(true) {
                return Err(Error::Unsupported(
                    "<selectFromSequence> with excludeCombinations or coprime, and a `length`, or no `to`, read from elsewhere".into(),
                ));
            }
            let dist = replace.dists(false, |replace| Dist::Sequence {
                replace,
                order,
                avoid: Avoid::Nothing,
            });
            let mut wiring = plan_draws_with(
                ctx,
                dist,
                n,
                |w| worked_out(w, given),
                exclude,
                Vec::new(),
                DRAW_ON,
                live,
            )?
            .0;
            if ctx.fixed_written() {
                wiring.written_over_entries(Leaf::Given(NO_VALUE, crate::dast::StrId::NONE));
            }
            let value = if n == 0 {
                Wire::absent()
            } else {
                Wire::own(wiring.entry(0))
            };
            wiring.set_planned(Planned { value, hide });
            return Ok(wiring);
        }
    };
    // One number drawn has no factor in common with another: `coprime`
    // does nothing, a warning at it (#3933).
    if coprime.at_hardest(true) && live.is_none() && n <= 1 {
        ctx.warn_at_attribute("coprime", COPRIME_ONE.0, COPRIME_ONE.1, &[]);
        coprime = false.into();
    }
    if let (Decides::Picked(_), Decides::Picked(_)) = (&coprime, &replace) {
        return Err(Error::Unsupported(
            "<selectFromSequence> whose coprime and withReplacement are each a selection's".into(),
        ));
    }
    // With a count read from elsewhere, whether its values can be
    // coprime is the check's, by every count it can take (ADR 0129).
    let hard = coprime.at_hardest(true);
    let avoid = if hard && live.is_some() {
        Avoid::Factor
    } else {
        avoid_numbers(
            &combos,
            hard,
            n,
            replace.at_hardest(false),
            (&from, &step, &to),
            &exclude,
        )?
    };
    let mut wiring = if n == 1 && avoid == Avoid::Nothing && live.is_none() {
        one_pick(ctx, from, step, to, exclude)?
    } else {
        // Where a pick says whether they are coprime, any of them when
        // it doesn't.
        let dist = match (coprime, replace) {
            (Decides::Known(_), replace) => replace.dists(false, |replace| Dist::Sequence {
                replace,
                order,
                avoid,
            }),
            (coprime, replace) => coprime.dists(true, |coprime| Dist::Sequence {
                replace: replace.at_hardest(false),
                order,
                avoid: if coprime { avoid } else { Avoid::Nothing },
            }),
        };
        let combos = combinations::sources(&combos, |t| t.parse().ok())?;
        let params = vec![from, step, to];
        plan_draws_avoiding(ctx, dist, n, params, exclude, combos, DRAW_ON, live)?.0
    };
    // With `fixed` written (`fixed="false"`, `fixed="$f"`), a value drawn
    // takes a write, which its hold decides (INHERITANCE-2.3, #3892).
    if ctx.fixed_written() {
        wiring.written_over_entries(Leaf::Given(NO_VALUE, crate::dast::StrId::NONE));
    }
    let value = if n == 0 {
        Wire::absent()
    } else {
        Wire::own(wiring.entry(0))
    };
    wiring.set_planned(Planned { value, hide });
    Ok(wiring)
}

/// The most values of a sequence of literal parameters the planner lists
/// to decide, as the current core does before it draws, whether a
/// selection can avoid what it must; past it, the draw decides.
const MAX_LISTED: f64 = 100_000.0;

/// What a selection of `n` numbers from the sequence `from, step, to`,
/// less `exclude`, avoids (ADR 0079): the combinations `combos`, else,
/// with `coprime` and more than one value, a common factor, else nothing.
/// What the current core refuses before it draws is refused here when the
/// parameters are literals: combinations that leave no draw, or exclude
/// over 70% of more draws than are searched (`doenet-e0044`), and a `coprime` selection from values that are no
/// positive whole numbers (`doenet-e0041`), whose `from` and `step` share
/// a factor (`doenet-e0042`), of a single value but 1 (`doenet-e0043`), or
/// of values that all share one (`doenet-e0045`).
fn avoid_numbers(
    combos: &[Vec<ComboEntry>],
    coprime: bool,
    n: usize,
    replace: bool,
    (from, step, to): (&Source, &Source, &Source),
    exclude: &[Source],
) -> Result<Avoid> {
    let lit = Source::literal;
    let domain = combinations::refused;
    let excluded: Option<Vec<f64>> = exclude.iter().map(lit).collect();
    let params = match (lit(from), lit(step), lit(to)) {
        (Some(f), Some(s), Some(t)) if s != 0.0 => Some((f, s, sequence_count(f, s, t))),
        _ => None,
    };
    // The values left to draw, when every parameter is a literal.
    let left: Option<Vec<f64>> = match (params, &excluded) {
        (Some((f, s, count)), Some(ex)) if count <= MAX_LISTED => {
            let hit: Vec<u64> = ex
                .iter()
                .filter_map(|&x| sequence_index(f, s, count, x))
                .collect();
            Some(
                (0..count.max(0.0) as u64)
                    .filter(|k| !hit.contains(k))
                    .map(|k| f + s * k as f64)
                    .collect(),
            )
        }
        _ => None,
    };
    if !combos.is_empty() {
        let number = |t: &str| t.parse::<f64>().ok();
        if let (Some(lits), Some((_, _, count)), Some(ex), Some(left)) = (
            combinations::literal(combos, number),
            params,
            &excluded,
            &left,
        ) {
            let listed = count - ex.len() as f64;
            if combinations::none_left(lits, listed, left, replace, n) {
                return Err(domain(
                    "doenet-e0044",
                    "Excluded over 70% of combinations in selectFromSequence",
                ));
            }
        }
        return Ok(Avoid::Combinations {
            m: byte(combos.len()),
        });
    }
    if !coprime {
        return Ok(Avoid::Nothing);
    }
    if let Some((f, s, count)) = params {
        let last = f + (count - 1.0) * s;
        if f.fract() != 0.0 || s.fract() != 0.0 || f <= 0.0 || last <= 0.0 {
            return Err(domain(
                "doenet-e0041",
                "Cannot select coprime combinations as not selecting positive integers.",
            ));
        }
        if combinations::gcd(&[f, s]) != 1.0 {
            return Err(domain(
                "doenet-e0042",
                "Cannot select coprime numbers. All possible values share a common factor. (Specified values of \"from\" or \"to\" must be coprime with \"step\".)",
            ));
        }
    }
    if n <= 1 {
        return Ok(Avoid::Nothing);
    }
    if let (Some((f, _, count)), Some(ex), Some(left)) = (params, &excluded, &left) {
        if count - ex.len() as f64 <= 1.0 && (f > 1.0 || ex.contains(&1.0)) && left.len() <= 1 {
            return Err(domain(
                "doenet-e0043",
                "Cannot select coprime combinations from a single number that is not 1.",
            ));
        }
        if !left.is_empty() && combinations::gcd(left) != 1.0 {
            return Err(domain(
                "doenet-e0045",
                "Could not select coprime numbers. All possible values share a common factor.",
            ));
        }
    }
    Ok(Avoid::Factor)
}

/// Its excludes, each piece a number or a reference, as a list writes
/// them (with spaces), a reference to a static sequence its entries (ADR
/// 0041, decision 9), or math of references (`2$n`). Math without one
/// (`2+1`, `2,`) is refused.
fn exclude_sources(ctx: &mut PlanCtx<'_, '_>, pieces: Vec<ListPiece>) -> Result<Vec<Source>> {
    ctx.list_entries(pieces, f64::INFINITY)
        // Marked at the attribute (#5401).
        .map_err(|e| match e {
            Error::BadMath { .. } => e.at_attr("exclude"),
            e => e,
        })?
        .into_iter()
        .map(|entry| match entry {
            ListEntry::Ref(p) => Ok(Source::reference(p)),
            ListEntry::Text(_, text) => {
                text.parse::<f64>()
                    .map(Source::given)
                    .map_err(|_| Error::BadValue {
                        attr: "exclude".into(),
                        text,
                    })
            }
            ListEntry::Math(id) => Ok(ctx.plan_expr(id)),
        })
        .collect()
}

/// A draw among letters or math (ADR 0074), from literal parameters.
/// Letters are drawn as numbers, as a select of numbers draws them (a
/// `VecOp::Draws` of the run, less its excludes, without replacement
/// unless `withReplacement`, sorted by number as `sort` says), each entry
/// the letters of its number (`SymKind::Letters`), every one of which the
/// planner interns. Math values are computed when the document is
/// compiled, each a hidden port shown (a pick is fixed), and the draw is
/// of their places, each entry the value at its place ([`choose`]); math
/// is never sorted, as the current core leaves it.
fn plan_typed(
    ctx: &mut PlanCtx<'_, '_>,
    attrs: Attrs,
    kind: SeqKind,
    n: usize,
    combos: Vec<Vec<ComboEntry>>,
) -> Result<ElemWiring> {
    let tag = ctx.component_type().tag();
    let written = attrs.r#type.as_deref().unwrap_or("").trim().to_string();
    let text = |ctx: &PlanCtx<'_, '_>, name: &str, source: &Option<Source>| match source {
        None => Ok(None),
        Some(s) => (ctx.source_text(s))
            .or_else(|| ctx.known_text(reference_of(s)?))
            .map(Some)
            .ok_or_else(|| match reference_of(s) {
                // A reference that names nothing is the mistake: its error,
                // at it (DIAGNOSTICS-2.7, #5398).
                Some(p)
                    if ctx.is_nothing(p)
                        && let (Some(mark), shown) = ctx.ref_mark(p) =>
                {
                    Error::AtNode {
                        mark,
                        error: Box::new(Error::UnknownName(
                            shown.trim_start_matches('$').to_string(),
                        )),
                    }
                }
                _ => Error::Unsupported(format!(
                    "<{tag} type=\"{written}\"> whose `{name}` is no literal"
                )),
            }),
    };
    let length = match &attrs.length {
        None => None,
        Some(Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v))) => Some(*v),
        Some(s) => {
            let known = reference_of(s)
                .and_then(|p| ctx.known_text(p))
                .and_then(|t| t.parse().ok());
            Some(known.ok_or_else(|| {
                Error::Unsupported(format!(
                    "<{tag} type=\"{written}\"> whose `length` is no number"
                ))
            })?)
        }
    };
    // The references whose text is read here, each read by the draw too: one
    // a reader can change is refused where it is (CHOICES-2.3).
    let refs = |s: &Option<Source>| -> Vec<RefId> { s.iter().filter_map(reference_of).collect() };
    let (from_reads, step_reads) = (refs(&attrs.from), refs(&attrs.step));
    let to_reads = [refs(&attrs.to), refs(&attrs.length)].concat();
    let mut exclude_reads = Vec::new();
    let exclude = ctx
        .list_entries(attrs.exclude.clone(), f64::INFINITY)?
        .into_iter()
        .map(|entry| match entry {
            ListEntry::Text(_, text) => Ok(vec![text]),
            ListEntry::Ref(p) if let Some(text) = ctx.known_text(p) => {
                exclude_reads.push(p);
                Ok(vec![text])
            }
            // A list a module attribute gives, fixed at the load (#4944):
            // of letters, an entry that is none (`a b`) excludes nothing,
            // as the current core's letters of it are none.
            ListEntry::Ref(p) if let Some(texts) = ctx.known_list_texts(p) => Ok(texts
                .into_iter()
                .filter(|x| {
                    kind != SeqKind::Letters
                        || crate::components::values::typed_sequence::letters_to_number(x).is_some()
                })
                .collect()),
            _ => Err(Error::Unsupported(format!(
                "<{tag} type=\"{written}\"> excluding a value that is no literal"
            ))),
        })
        .collect::<Result<Vec<_>>>()?
        .concat();
    let params = TypedParams {
        from: text(ctx, "from", &attrs.from)?,
        to: text(ctx, "to", &attrs.to)?,
        step: text(ctx, "step", &attrs.step)?,
        length,
        exclude,
    };
    // A combination's references, each the text it names.
    let mut combo_reads = Vec::new();
    let combos: Vec<Vec<ComboEntry>> = combos
        .into_iter()
        .map(|combo| {
            combo
                .into_iter()
                .map(|entry| {
                    let read = match entry {
                        ComboEntry::Ref(p) => ctx.known_text(p).map(|text| (p, text)),
                        _ => None,
                    };
                    combo_reads.push(read.as_ref().map(|&(p, _)| p));
                    read.map_or(entry, |(_, text)| ComboEntry::Text(text))
                })
                .collect()
        })
        .collect();
    let hide = Wire::scalar(attrs.hide, GivenId::Attr(attr::hide, 0));
    let replace = Decides::of(ctx, "withReplacement", &attrs.withReplacement)?;
    // One letter drawn is a text, as the current core reads it: beside a
    // `<text>` in a branch interface, the two join (CORE-REQUESTS row 71).
    if kind == SeqKind::Letters && n == 1 {
        ctx.reads_as(crate::components::Role::TextValue.ty());
    }
    let mut wiring = ElemWiring::with_entries(ctx.component_type(), n, kind.entry());
    let constant = |wiring: &mut ElemWiring, v: f64| wiring.hidden(Source::constant(v));
    let entries: Vec<Wire> = match kind {
        SeqKind::Letters => {
            let run = letter_run(&params)?;
            if let Some(e) = &run.ignored {
                ctx.error_not_boxing(e);
            }
            run.interned(ctx)?;
            // A vector operator reads as many as the wide width (#5447).
            if 5 + run.exclude.len() > MAX_WIDE_VEC_IN {
                return Err(Error::Unsupported(format!(
                    "<{tag}> excluding more than {} values",
                    MAX_WIDE_VEC_IN - 5
                )));
            }
            let order = order(ctx, attrs.sort)?;
            let letters = |t: &str| letters_to_number(t);
            let numbers = run.numbers()?;
            avoid_typed(&combos, letters, &numbers, replace.at_hardest(false), n)?;
            let combos = combinations::sources(&combos, letters)?;
            let combos = all_reading(&mut wiring, combos, &combo_reads);
            let picks = draws(&mut wiring, n, replace, order, combos, |w| {
                let mut params = vec![
                    reading(w, run.from, &from_reads),
                    reading(w, run.step, &step_reads),
                    reading(w, run.to(), &to_reads),
                ];
                params.extend(run.exclude.iter().map(|&x| constant(w, x)));
                exclude_read(w, &mut params, &exclude_reads);
                params
            });
            picks.into_iter().map(|p| run.of_port(p).into()).collect()
        }
        SeqKind::Math => {
            // Each combination's entry is the place of the value it equals
            // (from 1), 0 for none, which no draw is.
            let probes: Vec<String> = combos
                .iter()
                .flatten()
                .filter_map(|e| match e {
                    ComboEntry::Text(t) => Some(t.clone()),
                    _ => None,
                })
                .collect();
            let (trees, places) = math_values_probed(&params, &probes)?;
            let place = |t: &str| {
                let k = probes.iter().position(|p| p == t)?;
                Some(places[k].map_or(0.0, |i| (i + 1) as f64))
            };
            let places: Vec<f64> = (1..=trees.len()).map(|k| k as f64).collect();
            avoid_typed(&combos, place, &places, replace.at_hardest(false), n)?;
            let combos = combinations::sources(&combos, place)?;
            let combos = all_reading(&mut wiring, combos, &combo_reads);
            let values: Vec<Port> = trees
                .into_iter()
                .map(|t| math_port(&mut wiring, t))
                .collect();
            let m = values.len() as f64;
            let picks = draws(&mut wiring, n, replace, Order::Unsorted, combos, |w| {
                let mut params = vec![
                    reading(w, 1.0, &from_reads),
                    reading(w, 1.0, &step_reads),
                    reading(w, m, &to_reads),
                ];
                exclude_read(w, &mut params, &exclude_reads);
                params
            });
            picks
                .into_iter()
                .map(|p| choose(&mut wiring, p, &values).into())
                .collect()
        }
        SeqKind::Number => unreachable!("numbers are drawn as numbers"),
    };
    let value = if n == 0 {
        Wire::absent()
    } else {
        wiring.set_entries(entries);
        // As a number drawn does (INHERITANCE-2.3, #3892).
        if ctx.fixed_written() {
            wiring.written_over_entries(match kind {
                SeqKind::Letters => Leaf::missing_text(),
                _ => Leaf::given_math(None),
            });
        }
        Wire::own(wiring.entry(0))
    };
    wiring.set_planned(Planned { value, hide });
    Ok(wiring)
}

/// The reference source `s` is, whole; None for any other.
fn reference_of(s: &Source) -> Option<RefId> {
    match s {
        Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) => Some(*p),
        _ => None,
    }
}

/// The constant `v`, made from the text of what `refs` name: a port that
/// reads each of them, so that one a reader can change is no constant, as
/// one the draw reads itself is none (CHOICES-2.3).
fn reading(wiring: &mut ElemWiring, v: f64, refs: &[RefId]) -> Port {
    let value = wiring.hidden(Source::constant(v));
    refs.iter().fold(value, |value, &p| {
        let first = wiring.hidden(Source::constant(1.0));
        let read = wiring.hidden(Source::reference(p));
        wiring.hidden(Source::vector(
            VecOp::Choose { n: 2 },
            vec![first, value, read],
        ))
    })
}

/// Each of `sources`, a constant, reading what `refs` has in its place
/// ([`reading`]).
fn all_reading(
    wiring: &mut ElemWiring,
    sources: Vec<Source>,
    refs: &[Option<RefId>],
) -> Vec<Source> {
    (sources.into_iter().zip(refs))
        .map(|(s, r)| match (&s, r) {
            (Source::Leaf(Leaf::Const(v)), Some(p)) => {
                Source::Flow(Flow::Alias(Arg::Own(reading(wiring, *v, &[*p]))))
            }
            _ => s,
        })
        .collect()
}

/// Adds to a draw's parameters `params`, where `refs` name values it
/// excludes, an exclude that reads them and is no value drawn: 0.
fn exclude_read(wiring: &mut ElemWiring, params: &mut Vec<Port>, refs: &[RefId]) {
    if !refs.is_empty() {
        params.push(reading(wiring, 0.0, refs));
    }
}

/// What the current core refuses before it draws letters or math avoiding
/// `combos` (each entry the number `number` reads it as, ADR 0079):
/// combinations that leave no draw of `n` of the values `left`, or
/// exclude over 70% of more draws than are searched.
/// A combination naming a value only a build knows is not supported here.
fn avoid_typed(
    combos: &[Vec<ComboEntry>],
    number: impl Fn(&str) -> Option<f64>,
    left: &[f64],
    replace: bool,
    n: usize,
) -> Result<()> {
    if combos
        .iter()
        .flatten()
        .any(|e| matches!(e, ComboEntry::Ref(_)))
    {
        return Err(Error::Unsupported(
            "<selectFromSequence excludeCombinations> naming letters or math not written as text"
                .into(),
        ));
    }
    if let Some(lits) = combinations::literal(combos, number)
        && combinations::none_left(lits, left.len() as f64, left, replace, n)
    {
        return Err(combinations::refused(
            "doenet-e0044",
            "Excluded over 70% of combinations in selectFromSequence",
        ));
    }
    Ok(())
}

/// `n` values drawn (`VecOp::Draws` of `Dist::Sequence`) from the run
/// whose `from`, `step`, `to` and excludes `params` makes, hidden ports of
/// `wiring`; none for none.
fn draws(
    wiring: &mut ElemWiring,
    n: usize,
    replace: Decides,
    order: Order,
    combos: Vec<Source>,
    params: impl FnOnce(&mut ElemWiring) -> Vec<Port>,
) -> Vec<Port> {
    if n == 0 {
        return Vec::new();
    }
    let draw = wiring.draw(DRAW_ON);
    let params = params(wiring);
    // The combinations its values avoid, as many entries each as values
    // drawn (ADR 0079).
    let avoid = if combos.is_empty() {
        Avoid::Nothing
    } else {
        Avoid::Combinations {
            m: byte(combos.len() / n),
        }
    };
    let n_exclude = byte(params.len() - 3);
    let dists = replace.dists(false, |replace| Dist::Sequence {
        replace,
        order,
        avoid,
    });
    let op = |dist| VecOp::Draws {
        dist,
        n: byte(n),
        n_exclude,
        counted: false,
    };
    let mut args = vec![draw];
    args.extend(params);
    args.extend(combos.into_iter().map(|s| wiring.hidden(s)));
    dists.drawn(wiring, op, args)
}

/// One pick: a `VecOp::SequencePick`, as every select of one number has
/// drawn since ADR 0037, so its value at a seed is the one it always was.
fn one_pick(
    ctx: &mut PlanCtx<'_, '_>,
    from: Source,
    step: Source,
    to: Source,
    exclude: Vec<Source>,
) -> Result<ElemWiring> {
    // A vector operator reads as many as the wide width (#5447).
    if 4 + exclude.len() > MAX_WIDE_VEC_IN {
        return Err(Error::Unsupported(format!(
            "<selectFromSequence> excluding more than {} values",
            MAX_WIDE_VEC_IN - 4
        )));
    }
    // A literal parameter is a constant: never state, as no request
    // passes a pick.
    let param = |source: Source| match source {
        Source::Leaf(Leaf::Given(v, _)) => Source::constant(v),
        source => source,
    };
    let mut wiring = ElemWiring::with_list(ctx.component_type(), 1);
    let draw = wiring.draw(DRAW_ON);
    let from = wiring.hidden(param(from));
    let step = wiring.hidden(param(step));
    let to = wiring.hidden(param(to));
    let n_exclude = byte(exclude.len());
    let mut args = vec![draw, from, step, to];
    for x in exclude {
        // One read from a text is the number it is (#3892).
        let x = ctx.as_number(&mut wiring, x);
        args.push(wiring.hidden(param(x)));
    }
    wiring.set_entries(vec![
        Source::vector(VecOp::SequencePick { n_exclude }, args).into(),
    ]);
    Ok(wiring)
}

/// How many numbers its record draws (`numToSelect`): a reference to it
/// among a list's children contributes as many (ADR 0041).
fn count(record: &Record) -> Option<usize> {
    draw_count(
        "numToSelect",
        Attrs::of(record).numToSelect,
        super::select_random_numbers::DRAWS_AT_ONCE,
    )
    .ok()
}

#[cfg(test)]
#[path = "select_from_sequence.spec.rs"]
mod spec;
