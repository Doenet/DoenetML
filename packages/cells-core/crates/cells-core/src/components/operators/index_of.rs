//! `<argMin>`, `<argMax>`, `<indexOf>` and `<searchSorted>`, which share
//! their table: a position among their children read as a list (ADR
//! 0041), one value per text piece and per reference, as the current
//! core's index operators (`ListIndexOperators.js`) compute numerically.
//! `<indexOf>` and `<searchSorted>` look for one `target`; a list of
//! targets is answered with a list of positions ([`list`]), as the
//! current core answers it.
//! Their operands are read as `<sort>` reads its (`type`, else what each
//! looks like): texts compare as text ([`SymKind::TextFind`]), booleans
//! (`type="boolean"`) false before true.

use super::sort::{
    Mode, Operand, Pieces, converting, mode_of, one_type, operand_ports, operand_ports_read,
    operands_of, pieces_of, real_number,
};
use super::{PieceKind, operands};
use crate::compile::api::*;
use crate::compile::ir::{Leaf, Sel};
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::texts::FindKey;
use crate::program::{Reduction, VecOp};
use crate::program::{SymKind, TextFind};

component! {
    /// A position among its operands, each tag with what it looks for.
    tags {
        /// `<argMin>3 1 2</argMin>`: the position (from 1) of its least
        /// operand, the first of equal ones; 0 with none.
        "argMin" => Find::Least,
        /// `<argMax>`: the position of its greatest operand.
        "argMax" => Find::Greatest,
        /// `<indexOf target>`: the position of the first operand equal to its
        /// target, 0 when none is.
        "indexOf" => Find::Equal,
        /// `<searchSorted target side allowUnsorted>`: the position at which its
        /// target would go among its operands, which must be in increasing order
        /// unless `allowUnsorted`; 0 when they are not, or there are none.
        "searchSorted" => Find::Place,
    }
    flags: [copyable, joins_references],
    value: Number,
    props {
        value: by_planner { rendered },
        // Its value as a math, read by its math shape's props, as the
        // current core's (a math there, #2866).
        asMath: computed(OpSpec::Sym(SymKind::NumberAsMath { writes: false, symbolic: false }), [value]) { private },
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        ..anchor
    }
    // Whether a list of positions, a list target's, is shown separated by
    // commas (LISTS-1.1): taken here, read by the list it settles as.
    presentation { asList }
    attributes {
        target: Scalar,
        side: Text,
        allowUnsorted: LiteralFlag,
        r#type: Text,
        // How an `<argMin>`'s or an `<argMax>`'s value is typeset, as a
        // `<math>`'s (the renderer reads it): only theirs.
        renderMode: ChoiceOrRef(&["inline", "display"]),
        // A `<math>`'s, which change no position: an `<argMin>`'s or an
        // `<argMax>`'s, accepted and read back, as the current core's
        // (#2866).
        simplify: Text,
        expand: OnOrRef,
        createVectors: On,
        createIntervals: On,
        // Of one number, nothing: taken, as the current core's.
        unordered: On,
        // How its operands' text is read as maths (`reading`), an
        // `<argMin>`'s or an `<argMax>`'s.
        format: Choice(&["text", "latex"]),
        splitSymbols: Bool(true),
        functionSymbols: Text,
        parseScientificNotation: Bool(false),
    }
    children: List,
    planner: Plan(plan),
}

/// What a type of this table looks for among its operands.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Find {
    /// The least: an `<argMin>`'s.
    Least,
    /// The greatest: an `<argMax>`'s.
    Greatest,
    /// The first equal to its target: an `<indexOf>`'s.
    Equal,
    /// Where its target would go: a `<searchSorted>`'s.
    Place,
}

/// A warning for a `<searchSorted>` whose values are not in increasing
/// order, so it gives 0: the registry's index-operator-values-not-sorted.
/// Only a fact of the source is reported, values written as literals out
/// of order; a list that is out of order for a while as it runs is not
/// (ADR 0013).
const NOT_SORTED: &str = "doenet-w0164";

/// A warning for a `<searchSorted>` target written as no number, among
/// numbers: it takes no part in their ordering, so it never has a place
/// (LISTS-2.12, #1965).
const NO_PLACE: &str = "cells-target-no-place";

/// What the operands `ops` of an element of type `ty` are compared as
/// (LISTS-2.5): the type `written` for them, which converts each, else the
/// one they share, decided at load, a mix `doenet-e0076` (#4396).
fn compared_as(
    ty: crate::components::ComponentType,
    written: Option<&str>,
    read: Pieces,
    ops: &mut [Operand],
    empty: &[ValueKind],
) -> Result<Mode> {
    let Some(written) = written else {
        one_type(ty, ops, empty, false)?;
        return mode_of(ty, ops);
    };
    if let Some(mode) = converting(written, ops) {
        return Ok(mode);
    }
    let has = |k: ValueKind| ops.iter().any(|o| o.kind == k);
    Ok(if has(ValueKind::Text) {
        Mode::Text
    } else if read == Pieces::Boolean {
        Mode::Boolean
    } else if has(ValueKind::Math) {
        Mode::Math
    } else {
        Mode::Number
    })
}

/// Whether the target written as `text` can have no place among `pieces`:
/// an expression with no numerical value, where each of them is a number.
/// One that doesn't parse has its own warning.
fn never_placed(ctx: &PlanCtx<'_, '_>, text: &str, pieces: &[ListEntry]) -> bool {
    let mut engine = crate::sym::Engine::new();
    let symbol = engine
        .parse(text.trim())
        .is_ok_and(|h| engine.evaluate(h, None).is_nan());
    symbol
        && !pieces.is_empty()
        && pieces.iter().all(|e| match e {
            ListEntry::Text(_, t) => real_number(t).is_some(),
            _ => ctx.entry_kind(e) == Some(ValueKind::Number),
        })
}

/// The warning of a `<searchSorted>` target, written as `text`, that is
/// [`never_placed`], at `target`.
fn warn_no_place(ctx: &mut PlanCtx<'_, '_>, text: &str) {
    ctx.warn_at_attribute(
        "target",
        NO_PLACE,
        &format!(
            "`{}` is not a number, so it has no place among the numbers of this `<searchSorted>`, which gives 0.",
            text.trim()
        ),
        &[("value", text.trim().to_string())],
    );
}

/// Its `value`: an instruction over the target, for the two that take
/// one, and a hidden port per operand ([`operands`]).
fn plan(ctx: &mut PlanCtx<'_, '_>, &find: &Find) -> Result<ElemWiring> {
    let ty = ctx.component_type();
    let attrs = Attrs::of(ctx.record());
    let refuse = |attr: &str| {
        Err(Error::Unsupported(format!(
            "<{} {attr}>: only <searchSorted> takes `side` and `allowUnsorted`, and only it and <indexOf> a `target`",
            ty.tag()
        )))
    };
    let takes_target = matches!(find, Find::Equal | Find::Place);
    // An `<indexOf>`'s or a `<searchSorted>`'s is no attribute of its
    // (the current core's are no maths): made without it, as one
    // nothing reads.
    if takes_target {
        for (attr, written) in [
            ("renderMode", attrs.renderMode.is_some()),
            ("simplify", attrs.simplify.is_some()),
            ("expand", attrs.expand),
            ("createVectors", attrs.createVectors),
            ("createIntervals", attrs.createIntervals),
            ("unordered", attrs.unordered),
            ("format", ctx.written_attr_text("format").is_some()),
            (
                "splitSymbols",
                ctx.written_attr_text("splitSymbols").is_some(),
            ),
            (
                "functionSymbols",
                ctx.written_attr_text("functionSymbols").is_some(),
            ),
            (
                "parseScientificNotation",
                ctx.written_attr_text("parseScientificNotation").is_some(),
            ),
        ] {
            if written {
                ctx.error_not_boxing(&Error::UnsupportedAttribute {
                    tag: ty.tag().into(),
                    attr: attr.into(),
                });
            }
        }
    }
    if !takes_target && attrs.target.is_some() {
        return refuse("target");
    }
    if find != Find::Place {
        if attrs.side.is_some() {
            return refuse("side");
        }
        if attrs.allowUnsorted.is_some() {
            return refuse("allowUnsorted");
        }
    }
    let (right, unsorted) = side_and_unsorted(attrs.side.as_deref(), attrs.allowUnsorted)?;
    let op = match find {
        Find::Least => Reduction::ArgMin,
        Find::Greatest => Reduction::ArgMax,
        Find::Equal => Reduction::IndexOf,
        Find::Place => Reduction::SearchSorted { right, unsorted },
    };
    let empty = ctx.empty_list_kinds(&attrs.children);
    let pieces = ctx.list_entries(attrs.children, f64::INFINITY)?;
    // A collection whose count only the run knows: its first items stand
    // for it where the operands' type is read; the position is found in
    // the list of every item, however many (LISTS-2.5).
    let written = pieces.clone();
    let (pieces, counts, trailing) = super::sort::live_operands(ctx, pieces);
    // How bare text is read, and so how the operands compare: as text when
    // any is a text, as booleans when `type` says so, as maths, ordered as
    // a sort orders them, when any is one (plain text is maths, TYPES-2.6,
    // #4535), else as numbers.
    let read = pieces_of(ctx, attrs.r#type.as_deref(), &pieces, true);
    let mut ops = operands_of(ctx, pieces.clone(), read)?;
    let compared = compared_as(ty, attrs.r#type.as_deref(), read, &mut ops, &empty)?;
    let as_text = compared == Mode::Text;
    let as_boolean = compared == Mode::Boolean;
    // Points and vectors are compared whole, as the tuples they are, as
    // maths are (LISTS-2.5, #5328); they have no order to search in.
    if compared == Mode::Point && find == Find::Place {
        return Err(Error::Unsupported(
            "a <searchSorted> of points or vectors: they have no order to search in".into(),
        ));
    }
    let as_math = matches!(compared, Mode::Math | Mode::Point);
    let opts = if takes_target {
        None
    } else {
        reading(ctx, attrs.r#type.as_deref())
    };
    // Among texts a position is its operand's only where one such collection
    // comes last; and a text made of the missing value is a word.
    if !counts.is_empty() && (as_boolean || as_text && !(trailing && super::sort::all_texts(&ops)))
    {
        return Err(Error::Unsupported(format!(
            "<{}> of a collection whose count a value gives: only of numbers or maths, or of texts with one such collection, last",
            ty.tag()
        )));
    }
    let may_be_none = info_what_a_reader_leaves(
        ctx,
        ty.tag(),
        &written,
        find == Find::Place && !unsorted,
        as_text,
    );
    if !may_be_none && matches!(find, Find::Least | Find::Greatest) {
        info_if_all_may_be_blank(ctx, ty.tag(), &written);
        warn_if_all_blank(ctx, ty.tag(), &written);
    }
    if find == Find::Place && !unsorted {
        warn_unless_sorted(ctx, ty.tag(), &pieces, as_text, as_math);
    }
    if find == Find::Place
        && !as_text
        && !as_boolean
        && let Some(text) = attrs.target.as_ref().and_then(|t| ctx.source_text(t))
        && never_placed(ctx, &text, &pieces)
    {
        warn_no_place(ctx, &text);
    }
    let sym_mode = if as_text { Mode::Text } else { Mode::Math };
    let mut wiring = ElemWiring::of(ty);
    // A label is no number or math to look for (REFERENCES-2.2, #4976).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole)))) = &attrs.target
        && !as_text
    {
        ctx.blank_label(*p);
    }
    let value = match (takes_target, attrs.target) {
        // Written with no value, or empty, which has its own finding.
        (true, None) if ctx.attr_emptied("target") => Wire::constant(0.0),
        // An attribute it can't work without: an error at it, boxing it
        // (DIAGNOSTICS-2.1, #5235).
        (true, None) => {
            return Err(Error::MissingAttribute {
                tag: ty.tag().to_string(),
                attr: "target".into(),
                why: "with nothing to look for, it has no position to report".into(),
            });
        }
        // Nothing written to look through: no position, a warning (#4181).
        _ if pieces.is_empty() => {
            super::no_items_written(ctx);
            Wire::constant(0.0)
        }
        // Texts, compared as text in the tick (ADR 0053), the target read
        // as one; maths, as a sort orders them.
        (_, target) if as_text || as_math => {
            if ops.len() >= crate::limits::MAX_VEC_IN {
                return Err(Error::Unsupported(format!(
                    "<{}> of more than {} operands",
                    ty.tag(),
                    crate::limits::MAX_VEC_IN - 1
                )));
            }
            let mut args = Vec::new();
            if let Some(target) = target {
                args.push(target_port(ctx, &mut wiring, target, sym_mode)?);
            }
            // Maths with a collection among them: the list of every item.
            let joined = if as_math {
                super::over_math::joined_items(ctx, &mut wiring, &written)?
            } else {
                None
            };
            let whole = joined.is_some();
            match joined {
                Some(joined) => args.push(joined),
                None => args.extend(operand_ports_read(
                    ctx,
                    &mut wiring,
                    &ops,
                    sym_mode,
                    false,
                    opts.as_ref(),
                )?),
            }
            let find = match find {
                Find::Least => TextFind::Least,
                Find::Greatest => TextFind::Greatest,
                Find::Equal => TextFind::Equal,
                Find::Place => TextFind::Place { right, unsorted },
            };
            let found = Source::computed(
                OpSpec::Sym(SymKind::TextFind {
                    n: byte(args.len()),
                    kinds: 0,
                    find,
                }),
                args,
            );
            if counts.is_empty() || whole {
                found.into()
            } else {
                // None where the collection holds more than are read.
                let cap = ctx.live_cap();
                let n = ops.len() - counts.len() * cap;
                let live = super::sort::live_count(&mut wiring, cap, n, &counts);
                let zero = wiring.hidden(Source::constant(0.0));
                let known = wiring.hidden(Source::computed(OpSpec::Mul, vec![zero, live]));
                let mut found = wiring.hidden(found);
                // No items for now: no place, 0 (searchSorted.nothing-to-search).
                if matches!(op, Reduction::SearchSorted { .. }) {
                    let some = wiring.hidden(Source::computed(OpSpec::Truthy, vec![live]));
                    found = wiring.hidden(Source::computed(OpSpec::Mul, vec![found, some]));
                }
                // As for an argMin's, which is the blank where there are
                // some and each is one (argMin.nothing-to-search).
                if matches!(op, Reduction::ArgMin | Reduction::ArgMax) {
                    let none = wiring.hidden(Source::computed(OpSpec::Not, vec![live]));
                    let none = wiring.hidden(Source::computed_k(OpSpec::ChoiceIndex, none, 1.0));
                    let none = wiring.hidden(Source::computed_k(OpSpec::BlankWith, none, 0.0));
                    found = wiring.hidden(Source::computed(OpSpec::BlankTo, vec![found, none]));
                }
                Source::computed(OpSpec::Add, vec![found, known]).into()
            }
        }
        (_, target) if !counts.is_empty() => {
            let joined = super::over_math::joined_items(ctx, &mut wiring, &written)?
                .expect("a collection among them");
            let target = target.map(|t| wiring.hidden(t));
            let list = match target {
                // The target first, then the items.
                Some(target) => wiring.hidden(Source::computed(
                    OpSpec::Sym(SymKind::ListJoin {
                        n: 2,
                        lists: 0b10,
                        kinds: 0,
                        writes: false,
                    }),
                    vec![target, joined],
                )),
                None => joined,
            };
            let post = super::over_math::reduce_post(op, false, crate::program::Post::None);
            let found = wiring.hidden(Source::computed(
                OpSpec::Sym(SymKind::Normalize { post }),
                vec![list],
            ));
            Wire::computed(OpSpec::Sym(SymKind::Evaluate), vec![found])
        }
        (_, target) => {
            let mut args = Vec::new();
            if let Some(target) = target {
                args.push(if as_boolean {
                    target_port(ctx, &mut wiring, target, Mode::Boolean)?
                } else {
                    wiring.hidden(target)
                });
            }
            if as_boolean {
                args.extend(operand_ports(ctx, &mut wiring, &ops, Mode::Boolean, false)?);
            } else {
                args.extend(operands(
                    ctx,
                    &mut wiring,
                    pieces,
                    PieceKind::Number,
                    false,
                )?);
            }
            let found = Source::vector(
                VecOp::Reduce {
                    op,
                    n: byte(args.len()),
                },
                args,
            );
            found.into()
        }
    };
    wiring.set_planned(Planned { value });
    Ok(wiring)
}

/// How an `<argMin>`'s or an `<argMax>`'s operands' text is read as
/// maths: its `format`, `splitSymbols`, `functionSymbols` and
/// `parseScientificNotation`. One
/// whose `type` is another than math doesn't take them, an error at each,
/// as a `<list>` of that type doesn't (LISTS-2.8).
fn reading(ctx: &mut PlanCtx<'_, '_>, ty: Option<&str>) -> Option<crate::sym::ParseOpts> {
    let other = ty.is_some_and(|t| {
        ["number", "text", "boolean"]
            .iter()
            .any(|o| t.trim().eq_ignore_ascii_case(o))
    });
    let mut read = |name: &str| {
        let text = ctx.written_attr_text(name)?;
        if other {
            ctx.error_not_boxing(&Error::UnsupportedAttribute {
                tag: ctx.component_type().tag().into(),
                attr: name.into(),
            });
            return None;
        }
        Some(text.trim().to_string())
    };
    let opts = crate::sym::ParseOpts {
        latex: read("format").is_some_and(|t| t.eq_ignore_ascii_case("latex")),
        no_split: read("splitSymbols").is_some_and(|t| t.eq_ignore_ascii_case("false")),
        function_symbols: read("functionSymbols").map(|s| {
            s.split(|c: char| c.is_whitespace() || c == ',')
                .filter(|f| !f.is_empty())
                .map(str::to_string)
                .collect()
        }),
        scientific: read("parseScientificNotation")
            .is_some_and(|t| !t.eq_ignore_ascii_case("false")),
        ..Default::default()
    };
    (!opts.is_default()).then_some(opts)
}

/// A `<searchSorted>`'s `side` (whether to the right of equal values)
/// and `allowUnsorted`.
fn side_and_unsorted(side: Option<&str>, allow: Option<Option<bool>>) -> Result<(bool, bool)> {
    let right = match side.map(|s| s.trim().to_ascii_lowercase()) {
        None => false,
        Some(s) if s == "left" => false,
        Some(s) if s == "right" => true,
        Some(s) => {
            return Err(Error::BadValue {
                attr: "side".into(),
                text: s,
            });
        }
    };
    let unsorted = match allow {
        None => false,
        Some(Some(b)) => b,
        Some(None) => {
            return Err(Error::Unsupported(
                "<searchSorted allowUnsorted> bound to a value".into(),
            ));
        }
    };
    Ok((right, unsorted))
}

/// The info of a search (written `tag`) among `items` a reader could leave
/// it none of, or, where they are to be in order (`ordered`), out of it,
/// which gives 0 (DIAGNOSTICS-2.9, #4179).
fn info_what_a_reader_leaves(
    ctx: &mut PlanCtx<'_, '_>,
    tag: &str,
    items: &[ListEntry],
    ordered: bool,
    as_text: bool,
) -> bool {
    let none = super::info_if_items_may_be_none_then(
        ctx,
        items,
        "position",
        &format!("`<{tag}>` gives 0"),
    );
    if none
        || !ordered
        || !super::reader_decides_items(ctx, items)
        || stay_in_order(ctx, items, as_text)
    {
        return none;
    }
    ctx.info_at_attribute(
        None,
        "cells-items-may-be-unsorted",
        &format!(
            "what `<{tag}>` looks through is read from what a reader enters: while it isn't in ascending order, `<{tag}>` gives 0"
        ),
        &[("component", tag.to_string())],
    );
    none
}

/// An info at load at an `<argMin>` or an `<argMax>` each of whose `items` a
/// reader could leave blank, which gives no position then
/// (argMin.blank-items, DIAGNOSTICS-2.9, #2768).
fn info_if_all_may_be_blank(ctx: &mut PlanCtx<'_, '_>, tag: &str, items: &[ListEntry]) {
    let may = !items.is_empty()
        && items.iter().all(|item| {
            matches!(*item, ListEntry::Ref(p)
                // A slider, or a choice input always chosen in, is never blank.
                if ctx.texts_a_reader_gives(p).is_none()
                    && ctx
                        .input_may_leave_invalid(&Source::reference(p), |v| !v.is_nan())
                        .is_some())
        });
    if may {
        ctx.info_at_attribute(
            None,
            "cells-items-may-be-none",
            &format!(
                "what `<{tag}>` looks through is read from what a reader enters: while each item is blank, `<{tag}>` is a blank"
            ),
            &[
                ("component", tag.to_string()),
                ("gives", "blankItems".to_string()),
            ],
        );
    }
}

/// A warning at an `<argMin>` or an `<argMax>` each of whose `items` is
/// written as a blank, or with one in it (`<math/>`, `2+()`): it has no
/// position (argMin.blank, #5981).
fn warn_if_all_blank(ctx: &mut PlanCtx<'_, '_>, tag: &str, items: &[ListEntry]) {
    let mut engine = crate::sym::Engine::new();
    let blank = !items.is_empty()
        && items.iter().all(|item| {
            matches!(
                ctx.entry_kind(item),
                Some(ValueKind::Math | ValueKind::Number)
            ) && (match item {
                // `<math/>`, which holds no text to read.
                ListEntry::Ref(p) => ctx.piece_written(*p).and_then(|w| w.1),
                _ => None,
            })
            .or_else(|| ctx.entry_written(item))
            .is_some_and(|text| {
                text.trim().is_empty()
                    || engine.parse(text.trim()).is_ok_and(|h| engine.is_blank(h))
            })
        });
    if blank {
        ctx.warn_content_needed(
            "values",
            &format!(
                "Each item of this `<{tag}>` is a blank, so it is a blank too. Write a value in one."
            ),
        );
    }
}

/// Whether no reader can put `items` out of order: there is one, or each
/// is a number written, or a slider's, none of whose values passes any of
/// the next one's.
fn stay_in_order(ctx: &mut PlanCtx<'_, '_>, items: &[ListEntry], as_text: bool) -> bool {
    if let [item] = items {
        return !matches!(*item, ListEntry::Ref(p) if ctx.reference_entries(p).is_some()
            || super::over_math::names_live_items(ctx, p));
    }
    if as_text {
        return false;
    }
    let mut last = f64::NEG_INFINITY;
    for item in items {
        let texts = match *item {
            ListEntry::Ref(p) => ctx.texts_a_reader_gives(p),
            _ => None,
        };
        let Some(texts) = texts.or_else(|| Some(vec![ctx.entry_written(item)?])) else {
            return false;
        };
        let Some(values) = texts
            .iter()
            .map(|t| real_number(t))
            .collect::<Option<Vec<f64>>>()
        else {
            return false;
        };
        if values.iter().any(|&v| v < last) {
            return false;
        }
        last = values.into_iter().fold(last, f64::max);
    }
    true
}

/// The warning of a `<searchSorted>` (written `tag`) whose values the
/// DoenetML writes, in it or in a list it names, not in increasing order
/// (#4352, #4179).
fn warn_unless_sorted(
    ctx: &mut PlanCtx<'_, '_>,
    tag: &str,
    pieces: &[ListEntry],
    as_text: bool,
    as_math: bool,
) {
    // Judged by the comparison the search uses: `2 10` is out of
    // order as text.
    // A number written as none (`x` in a list of numbers) has no value,
    // which goes after every other among numbers (LISTS-2.5, VALUES-1.1,
    // #5772): None. Among maths it is NaN, ordered by that text.
    let texts: Option<Vec<Option<String>>> = pieces
        .iter()
        .map(|e| {
            let text = ctx.entry_written(e)?;
            let none = ctx.entry_kind(e) == Some(ValueKind::Number) && real_number(&text).is_none();
            Some(match none {
                true if as_math => Some("NaN".to_string()),
                true => None,
                false => Some(text),
            })
        })
        .collect();
    let out_of_order = texts.is_some_and(|t| {
        if as_text {
            // As text, a number of no value is passed over, as before.
            let t: Option<Vec<String>> = t.into_iter().collect();
            return t.is_some_and(|t| t.windows(2).any(|w| w[1] < w[0]));
        }
        // As maths, as a sort orders them: by value, those with none
        // after them by their text (#4535), a number of no value last.
        let mut engine = crate::sym::Engine::new();
        let keys: Option<Vec<(bool, Option<FindKey>)>> = t
            .iter()
            .map(|x| {
                let Some(x) = x else {
                    return Some((true, None));
                };
                let h = engine.parse(x).ok()?;
                let v = engine.evaluate(h, None);
                Some((
                    false,
                    Some(if v.is_nan() {
                        FindKey::Word(engine.text(h))
                    } else {
                        FindKey::Value(v)
                    }),
                ))
            })
            .collect();
        keys.is_some_and(|v| v.windows(2).any(|w| w[1] < w[0]))
    });
    if out_of_order {
        ctx.warn_with(
                NOT_SORTED,
                &format!(
                    "`{}` reports where a target belongs among values that are already in ascending order, and these are not in that order, so it gives 0, which is not the index of any item. Order the values first, such as with `<sort>`, or write `allowUnsorted` to have the position worked out from the values as they are.",
                    tag
                ),
                &[("component", tag.to_string())],
            );
    }
}

/// The port of a `target` read as `mode` reads the operands: one
/// reference as an operand, else its text (a string, or a boolean:
/// `true` 1, anything else 0).
fn target_port(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    target: Source,
    mode: Mode,
) -> Result<Port> {
    if let Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) = target {
        let entry = ListEntry::Ref(p);
        let kind = ctx.entry_kind(&entry).unwrap_or(ValueKind::Number);
        return Ok(operand_ports(
            ctx,
            wiring,
            &[Operand {
                entry,
                kind,
                blank: false,
            }],
            mode,
            false,
        )?[0]);
    }
    let id = GivenId::Attr(attr::target, 0);
    // A boolean literal, which the attribute reads as a number.
    if let (Mode::Boolean, Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v))) = (mode, &target) {
        let v = if *v != 0.0 && !v.is_nan() { 1.0 } else { 0.0 };
        return Ok(wiring.hidden_wire(Wire::given(id, v)));
    }
    // A word the attribute read as a boolean (`target="true"`), among
    // maths: the word, as any other is (TYPES-2.6, #5253).
    let written_word = (mode == Mode::Math)
        .then(|| ctx.written_attr_text("target"))
        .flatten()
        .filter(|t| t.trim().parse::<f64>().is_err() && !t.trim().is_empty());
    // Only where the target is read otherwise than written (`true` as 1),
    // and the word is math: one that doesn't parse is an error at the
    // attribute, as before (TYPES-2.6).
    if let Some(word) = written_word
        && ctx
            .source_text(&target)
            .is_some_and(|s| s.trim() != word.trim())
        && crate::sym::Engine::new()
            .parse_tree::<crate::compile::api::RefId>(word.trim())
            .is_ok()
        && let Some(nodes) = ctx.written_attr_nodes("target")
    {
        let id = ctx.lenient_math(&nodes)?;
        return Ok(wiring.hidden(Source::sym_expr(id, crate::program::Post::None)));
    }
    let Some(text) = ctx.source_text(&target) else {
        // A number, among maths.
        if let (Mode::Math, Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v))) = (mode, &target) {
            let number = wiring.hidden_wire(Wire::given(id, *v));
            return Ok(wiring.hidden(Source::computed(
                OpSpec::Sym(SymKind::NumberAsMath {
                    writes: false,
                    symbolic: false,
                }),
                vec![number],
            )));
        }
        return Err(Error::Unsupported(format!(
            "the `target` of a <{}> of texts or booleans: a literal or one reference",
            ctx.component_type().tag()
        )));
    };
    Ok(wiring.hidden_wire(match mode {
        Mode::Math => Wire::given_math(id, crate::sym::Engine::new().parse_tree(text.trim()).ok()),
        Mode::Boolean => {
            let v = text.trim().eq_ignore_ascii_case("true");
            Wire::given(id, if v { 1.0 } else { 0.0 })
        }
        _ => Wire::given_text(id, ctx.intern(text.trim())),
    }))
}

/// An `<indexOf>` or a `<searchSorted>` whose `target` is a list (#3984,
/// #3005): a list of positions, one per target entry, as the current core
/// answers a list of targets.
pub(crate) mod list {
    use super::*;

    component! {
        /// `<indexOf target="$t">` with `$t` a list, as outlining settles
        /// it: `numbers` (`number1`, ...), entry k the position of the
        /// first operand equal to the target's entry k, 0 when none is;
        /// `numComponents` the target's count. Drawn as the number list it
        /// is. A `<searchSorted>`'s, entry k where the target's entry k
        /// would go.
        tags: ["numberList"],
        flags: [copyable, internal, joins_references],
        roles: [IndexPositions],
        default_prop: numbers,
        props {
            // The target's count: the live length, all of them but for a
            // collection whose count only the run knows (ADR 0129,
            // amended).
            numComponents: by_planner { rendered },
            // Shown neither drawn nor in its parent's text; planned as a
            // display setting is (ADR 0071).
            hide: display,
            // How its positions show, as one `<indexOf>`'s (ADR 0058,
            // #4191).
            displayDigits: display,
            displayDecimals: display,
            displaySmallAsZero: display,
            padZeros: display,
            avoidScientificNotation: display,
        }
        list {
            names: [numbers, values],
            item: number,
            values: number of Number, max_by: maxNumber,
            rendered: true,
            live: numComponents,
        }
        alternate_names {
            numItems: numComponents,
            numValues: numComponents,
        }
        // Whether its positions are shown separated by commas (LISTS-1.1),
        // written `displayWithCommas`, or `asList` before.
        presentation { asList }
        attributes {
            target: Entries,
            r#type: Text,
            side: Text,
            allowUnsorted: LiteralFlag,
            maxNumber: Literal(f64::INFINITY),
        }
        // As many entries as its target has, not its operands.
        counted_entries { pieces: targets, count: one_each }
        children: List,
        planner: Plan(plan),
    }

    /// Its target's pieces, which it counts one entry each (ADR 0078).
    fn targets(record: &Record) -> Vec<ListPiece> {
        Attrs::of(record).target
    }

    fn one_each(_: &Record, n: usize) -> Option<usize> {
        Some(n)
    }

    /// One position per entry of its target, each over the same operand
    /// ports, compared as one `<indexOf>` or `<searchSorted>` (as it is
    /// written) compares: texts as text, booleans as booleans, else
    /// numbers.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let ty = ctx.component_type();
        let tag = ctx.record().tag().to_string();
        let attrs = Attrs::of(ctx.record());
        let place = tag == "searchSorted";
        if !place && (attrs.side.is_some() || attrs.allowUnsorted.is_some()) {
            return Err(Error::Unsupported(format!(
                "<{tag} side allowUnsorted>: only <searchSorted> takes `side` and `allowUnsorted`"
            )));
        }
        let (right, unsorted) = side_and_unsorted(attrs.side.as_deref(), attrs.allowUnsorted)?;
        let (op, find) = if place {
            (
                Reduction::SearchSorted { right, unsorted },
                TextFind::Place { right, unsorted },
            )
        } else {
            (Reduction::IndexOf, TextFind::Equal)
        };
        // The target list's entries: a reference to a list, its entries; to
        // a collection whose count only the run knows, its items, the
        // missing value past its count, which no operand equals.
        let mut targets = Vec::new();
        let target = ctx.list_entries(attrs.target, attrs.maxNumber?)?;
        let (target, counts, trailing) = super::super::sort::live_operands(ctx, target);
        if !counts.is_empty() && !trailing {
            return Err(Error::Unsupported(format!(
                "<{tag} target>: a collection whose count a value gives, beside targets after it or another such collection: write one, last"
            )));
        }
        // Those of a live count are one entry each already, past the end some
        // of them until the list grows.
        let fixed = (target.len()).saturating_sub(counts.len() * ctx.live_cap());
        for (k, entry) in target.into_iter().enumerate() {
            match entry {
                ListEntry::Ref(p) if k < fixed => match ctx.reference_entries(p) {
                    Some(entries) => targets.extend(entries),
                    None => targets.push(ListEntry::Ref(p)),
                },
                other => targets.push(other),
            }
        }
        let empty = ctx.empty_list_kinds(&attrs.children);
        let pieces = ctx.list_entries(attrs.children, f64::INFINITY)?;
        // Operands from a collection whose count only the run knows (a
        // capped list read whole), written last: its items, the missing
        // value past its count, which equals no target, as one target
        // reads them (row 175).
        let written = pieces.clone();
        let (pieces, piece_counts, piece_trailing) = super::super::sort::live_operands(ctx, pieces);
        // Nothing written to look through: no place for any target, a
        // warning, as with one (searchSorted.nothing-to-search, #5773).
        if pieces.is_empty() {
            super::super::no_items_written_as(ctx, tag.clone());
        }
        let read = pieces_of(ctx, attrs.r#type.as_deref(), &pieces, true);
        let mut ops = operands_of(ctx, pieces.clone(), read)?;
        let compared = compared_as(ty, attrs.r#type.as_deref(), read, &mut ops, &empty)?;
        let as_text = compared == Mode::Text;
        let as_boolean = compared == Mode::Boolean;
        let as_math = compared == Mode::Math;
        // A `<searchSorted>` of one places each target among its live
        // items, as above.
        if !piece_counts.is_empty() && !as_math && (!piece_trailing || as_text || as_boolean) {
            return Err(Error::Unsupported(format!(
                "<{tag}> of a collection whose count a value gives: only maths, or numbers with one collection, written last"
            )));
        }
        info_what_a_reader_leaves(ctx, &tag, &written, place && !unsorted, as_text);
        if place && !unsorted {
            warn_unless_sorted(ctx, &tag, &pieces, as_text, as_math);
        }
        if place && !as_text && !as_boolean {
            for target in &targets {
                if let ListEntry::Text(_, text) = target
                    && never_placed(ctx, text, &pieces)
                {
                    warn_no_place(ctx, text);
                }
            }
        }
        let mode = if as_text {
            Mode::Text
        } else if as_boolean {
            Mode::Boolean
        } else if as_math {
            Mode::Math
        } else {
            Mode::Number
        };
        if ops.len() >= crate::limits::MAX_VEC_IN {
            return Err(Error::Unsupported(format!(
                "<{tag}> of more than {} operands",
                crate::limits::MAX_VEC_IN - 2
            )));
        }
        let n = targets.len();
        let mut wiring = ElemWiring::with_list(ty, n);
        // Maths with a collection among them: the list of every item.
        let joined = match mode {
            Mode::Math => super::super::over_math::joined_items(ctx, &mut wiring, &written)?,
            _ => None,
        };
        let whole = joined.is_some();
        let operand_args = match mode {
            _ if whole => joined.into_iter().collect(),
            Mode::Number => operands(ctx, &mut wiring, pieces, PieceKind::Number, false)?,
            _ => operand_ports(ctx, &mut wiring, &ops, mode, false)?,
        };
        let mut entries = Vec::with_capacity(n);
        for (k, target) in targets.into_iter().enumerate() {
            // A piece written in the attribute, a given of it.
            let p = match target {
                ListEntry::Ref(p) => p,
                ListEntry::Text(_, text) => {
                    let id = GivenId::Attr(attr::target, k as u32);
                    let wire = match mode {
                        Mode::Text => Wire::given_text(id, ctx.intern(text.trim())),
                        Mode::Math => Wire::given_math(
                            id,
                            crate::sym::Engine::new().parse_tree(text.trim()).ok(),
                        ),
                        Mode::Boolean => Wire::given(
                            id,
                            f64::from(u8::from(text.trim().eq_ignore_ascii_case("true"))),
                        ),
                        _ => Wire::given(id, real_number(&text).unwrap_or(crate::program::MISSING)),
                    };
                    let target = wiring.hidden_wire(wire);
                    entries.push(position(
                        target,
                        &operand_args,
                        as_text || as_math,
                        op,
                        find,
                    ));
                    continue;
                }
                ListEntry::Math(_) => {
                    return Err(Error::Unsupported(format!(
                        "<{tag}> of a target list holding math text"
                    )));
                }
            };
            // An entry of the list named, read as the operands are.
            let kind = ctx
                .entry_kind(&ListEntry::Ref(p))
                .unwrap_or(ValueKind::Number);
            let target = if mode == Mode::Number {
                let number = ctx.entry_number(&mut wiring, p);
                wiring.hidden(number)
            } else {
                operand_ports(
                    ctx,
                    &mut wiring,
                    &[Operand {
                        entry: ListEntry::Ref(p),
                        kind,
                        blank: false,
                    }],
                    mode,
                    false,
                )?[0]
            };
            entries.push(position(
                target,
                &operand_args,
                as_text || as_math,
                op,
                find,
            ));
        }
        // Operands past what it reads of them: no position, not that of
        // some.
        if !piece_counts.is_empty() && !whole {
            let cap = ctx.live_cap();
            let live = super::super::sort::live_count(&mut wiring, cap, 0, &piece_counts);
            // No items for now: no place, 0 (searchSorted.nothing-to-search).
            if place {
                let some = wiring.hidden(Source::computed(OpSpec::Truthy, vec![live]));
                for entry in &mut entries {
                    let found = wiring.hidden_wire(std::mem::replace(entry, Wire::absent()));
                    *entry = Source::computed(OpSpec::Mul, vec![found, some]).into();
                }
            }
            entries = super::super::sort::none_past_cap(&mut wiring, live, entries);
        }
        let live = if counts.is_empty() {
            Wire::constant(n as f64)
        } else {
            let cap = ctx.live_cap();
            let others = n - counts.len() * cap;
            let live = super::super::sort::live_count(&mut wiring, cap, others, &counts);
            wiring.set_live(live);
            // A position past the live count is missing, not where the
            // missing target would go (a `<searchSorted>` places it
            // first): read past the end, it is a blank (ADR 0129).
            let missing = wiring.hidden(Source::constant(crate::program::MISSING));
            let one = wiring.hidden(Source::constant(1.0));
            for (k, entry) in entries.iter_mut().enumerate().skip(others) {
                let at = wiring.hidden(Source::constant((k + 1) as f64));
                let past = wiring.hidden(Source::computed(OpSpec::Lt, vec![live, at]));
                let pick = wiring.hidden(Source::computed(OpSpec::Add, vec![one, past]));
                let found = wiring.hidden_wire(std::mem::replace(entry, Wire::absent()));
                *entry = Source::computed(
                    OpSpec::Vec(VecOp::Choose { n: 2 }),
                    vec![pick, found, missing],
                )
                .into();
            }
            Wire::own(live)
        };
        wiring.set_entries(entries);
        wiring.set_planned(Planned {
            numComponents: live,
        });
        Ok(wiring)
    }

    /// The position `op` (as numbers, booleans read as 0 and 1) or `find`
    /// (as text, or maths as a sort orders them) finds for `target` among
    /// `operands`.
    fn position(
        target: Port,
        operands: &[Port],
        as_text: bool,
        op: Reduction,
        find: TextFind,
    ) -> Wire {
        let mut args = vec![target];
        args.extend(operands.iter().copied());
        if as_text {
            Source::computed(
                OpSpec::Sym(SymKind::TextFind {
                    n: byte(args.len()),
                    kinds: 0,
                    find,
                }),
                args,
            )
            .into()
        } else {
            Source::vector(
                VecOp::Reduce {
                    op,
                    n: byte(args.len()),
                },
                args,
            )
            .into()
        }
    }
}

#[cfg(test)]
#[path = "index_of.spec.rs"]
mod spec;
