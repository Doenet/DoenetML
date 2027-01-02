//! Number, boolean, text, math, evaluate, clamp number, tuple, update
//! value, function, derivative, the function operators (clampFunction,
//! wrapFunctionPeriodic) and answer (with its award, when and response),
//! the value lists, and the values shown a particular way (integer,
//! intComma, pluralize): types that hold a value, numeric or symbolic, or a
//! sequence of them (ADR 0041). Function, derivative, the function
//! operators and answer are `symbolic`, planned as math cells.

use super::define::*;
use crate::compile::api::LiveCount;
use crate::compile::api::{
    ElemWiring, GivenId, ListEntry, ListPiece, NO_VALUE, PieceFrag, PlanCtx, Port, RefId, Source,
    ValueKind, Wire,
};
use crate::components::{EntryKind, Limit};
use crate::program::{OpSpec, Post, SymKind, VecOp};

pub mod answer;
pub mod award;
pub mod boolean;
pub mod curve;
pub(crate) mod formatted;
pub(crate) mod function_operators;
pub(crate) mod interval;
pub(crate) mod interval_list;
pub(crate) mod item_list;
pub(crate) mod list;
pub mod math;
pub(crate) mod piecewise_function;
pub(crate) mod sequence_parameters;
// regions-geometry group
pub(crate) mod chart;
pub(crate) mod chart_diagnostics;
pub(crate) mod periodic_set;
pub(crate) mod pluralize;
pub(crate) mod subset_of_reals;
pub mod text;

pub(crate) mod consider_as_responses;
pub(crate) mod matrix;
pub(crate) mod over_text;
pub(crate) mod over_value;
pub(crate) mod sequence;
pub(crate) mod structural_sequence;
pub(crate) mod typed_sequence;
pub mod when;
// markup-text group
/// `<componentSize>`: a size written as text (CORE-REQUESTS row 212).
pub(crate) mod component_size;
/// `<displayDoenetML>`: DoenetML shown as text (ADR 0119).
pub(crate) mod display_doenetml;
// structure-pages group
pub(crate) mod feedback_definition;
// inputs-ode group
pub(crate) mod ode_system;

// The specs of the value lists, defined below by `value_list!`, sit
// beside this file.
#[cfg(test)]
#[path = "boolean_list.spec.rs"]
mod boolean_list_spec;
#[cfg(test)]
#[path = "math_list.spec.rs"]
mod math_list_spec;
#[cfg(test)]
#[path = "number_list.spec.rs"]
mod number_list_spec;
#[cfg(test)]
#[path = "text_list.spec.rs"]
mod text_list_spec;
// The specs of `number`, `evaluate` and `clampNumber`, inline modules
// below.
#[cfg(all(test, feature = "testing"))]
#[path = "clamp_number.spec.rs"]
mod clamp_number_spec;
#[cfg(all(test, feature = "testing"))]
#[path = "evaluate.spec.rs"]
mod evaluate_spec;
#[cfg(all(test, feature = "testing"))]
#[path = "number.spec.rs"]
mod number_spec;

/// A value list (ADR 0041): a static sequence of values of one kind, one
/// entry per piece of its text (split at the spaces outside any bracket
/// pair) and per entry each reference and element child among its
/// children names, in order, at most `maxNumber`. Its entries are its
/// list, under the name given and `values` (`numbers`, `number1`, ...),
/// `numComponents` how many there are, and `text` their texts joined with
/// commas. The four differ in the name, the kind of an entry and the
/// attributes they read beside `maxNumber`.
macro_rules! value_list {
    (
        $(#[$doc:meta])*
        $module:ident: $tag:literal $(| $alt:literal)*, $names:ident, $item:ident of $kind:ident
        , role: $role:ident
        $(, settings: [$($setting:ident),*])?
        $(, over_value: $over:ident)?
        $(, live: $live:ident, flags: [$($flag:ident),*])?
        , max: $max:ident $(($unlimited:expr))?
        $(, attributes { $($attrs:tt)* })? $(,)?
    ) => {
        pub(crate) mod $module {
            use super::*;

            component! {
                $(#[$doc])*
                tags: [$tag $(, $alt)*],
                flags: [copyable, internal $($(, $flag)*)?],
                roles: [$role],
                $(over_value: $over,)?
                // `<numberList extend="$A.matrixSize"/>`: the value is
                // its one child (ADR 0073).
                extend_value: Children,
                default_prop: $names,
                props {
                    numComponents: list_len { rendered },
                    text: by_planner { text },
                    // The most entries it keeps, as written (infinity
                    // unless given).
                    maxNumber: by_planner,
                    // Shown neither drawn nor in its parent's text; planned
                    // as a display setting is (ADR 0071).
                    hide: display,
                    // 1 when it is written `unordered`; not given (NaN)
                    // otherwise, as a math's is: its own property (LISTS-2.3).
                    unordered: display { boolean },
                    // How its entries are shown (ADR 0071); no reference
                    // names one of them.
                    $($($setting: display { unnamed },)*)?
                    // Where each entry made from text was dragged to, as a
                    // sort keeps it (#4378); no prop an author names.
                    rowAnchors: by_planner { private, written_by_action, expr_of: rowAnchors },
                }
                list {
                    names: [$names, values],
                    item: $item,
                    values: $item of $kind, max_by: maxNumber, entries: children,
                    rendered: true,
                    $(live: $live,)?
                }
                alternate_names {
                    // A `<list>`'s count (LISTS-1.8).
                    numItems: numComponents,
                }
                // Whether a renderer shows the entries separated by commas.
                presentation { asList }
                attributes {
                    maxNumber: $max $(($unlimited))?,
                    $($($attrs)*)?
                }
                params { ROW_ANCHORS }
                children: List,
                planner: Plan(plan),
            }

            /// Plans the list from its children ([`plan_list`]), and its
            /// text from its entries ([`joined_entries`]).
            fn plan(ctx: &mut PlanCtx<'_, '_>) -> crate::error::Result<ElemWiring> {
                let attrs = Attrs::of(ctx.record());
                let max: Limit = attrs.maxNumber.map(Into::into)?;
                // Saved where a graph draws one, as a sort's is. One made
                // from a reference is drawn where what it names is; a boolean
                // at no anchor.
                let drawn = ctx.draws_in_graph()
                    && EntryKind::$kind != EntryKind::Boolean
                    && attrs.children.iter().any(|p| matches!(p, ListPiece::Text(_)))
                    && !attrs.children.iter().any(|p| matches!(p, ListPiece::Reference(_)));
                let (mut wiring, n, max_number) =
                    plan_limited(ctx, attrs.children, max, false)?;
                let booleans = EntryKind::$kind == EntryKind::Boolean;
                let text = if ctx.component_type().live_len().is_some() {
                    live_entries(&mut wiring, n, booleans, Props::PORTS.numComponents)
                } else {
                    joined_entries(&mut wiring, n, booleans)
                };
                wiring.set_planned(Planned {
                    text: text.into(),
                    maxNumber: max_number,
                    rowAnchors: if drawn {
                        Wire::given_math(GivenId::Param(param::ROW_ANCHORS), None)
                    } else {
                        Wire::absent()
                    },
                });
                Ok(wiring)
            }
        }
    };
}

value_list! {
    /// `<numberList>`: its entries are numbers, `numbers` (`number1`,
    /// ...); a piece that is no number is read as the math it is.
    number_list: "numberList", numbers, number of Number,
    role: NumberValues,
    settings: [
        displayDigits, displayDecimals, displaySmallAsZero, padZeros,
        avoidScientificNotation, displayBlanks
    ],
    over_value: OverValueNumberList,
    max: Literal(f64::INFINITY),
}

value_list! {
    /// `<mathList>`: its entries are expressions, `maths` (`math1`, ...),
    /// each piece of text one a write may change. A `<tupleList>` is one
    /// (LISTS-2.8).
    math_list: "mathList" | "tupleList", maths, math of Math,
    role: MathValues,
    settings: [
        displayDigits, displayDecimals, displaySmallAsZero, padZeros,
        avoidScientificNotation, displayBlanks
    ],
    over_value: OverValueMathList,
    max: Literal(f64::INFINITY),
}

value_list! {
    /// `<textList>`: its entries are texts, `texts` (`text1`, ...).
    text_list: "textList", texts, text of Text,
    role: TextValues,
    max: Literal(f64::INFINITY),
}

value_list! {
    /// `<booleanList>`: its entries are booleans, `booleans` (`boolean1`,
    /// ...).
    boolean_list: "booleanList", booleans, boolean of Boolean,
    role: BooleanValues,
    max: Literal(f64::INFINITY),
}

value_list! {
    /// What a `$ref` child naming a capped list prop of numbers shows as
    /// (`$s.values` of a selection with a computed `numToSelect`, ADR
    /// 0041 decision 2): a number list of its entries whose live length,
    /// `numComponents`, is the referent's; the build makes it, no author.
    capped_number_list: "numberList", numbers, number of Number,
    role: CappedNumberValues,
    settings: [
        displayDigits, displayDecimals, displaySmallAsZero, padZeros,
        avoidScientificNotation, displayBlanks
    ],
    live: numComponents, flags: [generated],
    max: Limit,
}

value_list! {
    /// As a capped number list ([`capped_number_list`]), of maths.
    capped_math_list: "mathList", maths, math of Math,
    role: CappedMathValues,
    settings: [
        displayDigits, displayDecimals, displaySmallAsZero, padZeros,
        avoidScientificNotation, displayBlanks
    ],
    live: numComponents, flags: [generated],
    max: Limit,
}

value_list! {
    /// As a capped number list ([`capped_number_list`]), of texts (a
    /// choice input's `selectedValues`).
    capped_text_list: "textList", texts, text of Text,
    role: CappedTextValues,
    live: numComponents, flags: [generated],
    max: Limit,
}

value_list! {
    /// As a capped number list ([`capped_number_list`]), of booleans.
    capped_boolean_list: "booleanList", booleans, boolean of Boolean,
    role: CappedBooleanValues,
    live: numComponents, flags: [generated],
    max: Limit,
}

/// Plans a value list's entries from its children (ADR 0041, decision 1:
/// a static sequence, its count a fact of the source): one entry per
/// piece of text, a given value of the list's entry kind (a number list's
/// piece that is no number read as the math it is, `1+1`, `pi`); and the
/// entries each reference and element child contributes, an alias each of
/// what it names (decision 9: a nested list's entries spliced), at most
/// `max` (`maxNumber`). Returns the wiring, the entries set, and how many
/// there are.
pub(crate) fn plan_list(
    ctx: &mut PlanCtx<'_, '_>,
    pieces: Vec<ListPiece>,
    max: f64,
) -> crate::error::Result<(ElemWiring, usize)> {
    plan_list_as(ctx, pieces, max, false)
}

/// The error of a collection of a live count before other items of a list.
fn collection_not_last() -> crate::error::Error {
    crate::error::Error::Unsupported(
        "a <repeat>, <collect> or <sequence> whose count a value gives beside other items of a typed <list>, but not last or not alone: write one, last"
            .into(),
    )
}

/// [`plan_list`], a math list's pieces of text and math text with their
/// pairs made intervals when `intervals` (an `<intervalList>`'s, ADR 0041
/// decision 8).
pub(crate) fn plan_list_as(
    ctx: &mut PlanCtx<'_, '_>,
    pieces: Vec<ListPiece>,
    max: f64,
    intervals: bool,
) -> crate::error::Result<(ElemWiring, usize)> {
    let (wiring, n, _) = plan_limited(ctx, pieces, Limit::Written(max), intervals)?;
    Ok((wiring, n))
}

/// [`plan_list_as`] of at most `max` entries, which a capped list may
/// follow as the document runs (list.max-number, #4284); and the
/// `maxNumber` it has.
fn plan_limited(
    ctx: &mut PlanCtx<'_, '_>,
    pieces: Vec<ListPiece>,
    max: Limit,
    intervals: bool,
) -> crate::error::Result<(ElemWiring, usize, Wire)> {
    let (max, followed) = match max {
        Limit::Written(max) => (max, None),
        Limit::Live(source) => (f64::INFINITY, Some(source)),
    };
    let component_type = ctx.component_type();
    let kind = component_type.list_entry().expect("a value list");
    // How a list of maths reads its text, read even where none of its
    // entries is text. A list of another type doesn't take these settings:
    // unread there, each is an error at it (LISTS-2.8).
    if kind == EntryKind::Math {
        ctx.list_read_opts();
    }
    let pieces = if component_type.list_entry() == Some(EntryKind::Boolean) {
        let as_condition = crate::components::operators::condition_piece;
        pieces.into_iter().map(as_condition).collect()
    } else {
        pieces
    };
    let entries = ctx.list_entries(pieces.clone(), max)?;
    // Each is a value of its own.
    if entries.len() > crate::limits::MAX_PORTS {
        return Err(crate::error::Error::TooLarge(format!(
            "this <{}> lists {} items, more than the {} one list holds; list fewer",
            component_type.tag(),
            entries.len(),
            crate::limits::MAX_PORTS
        )));
    }
    // A repeat whose iterations are each a bare reference (`$ns[$j]`): its
    // iterations are not read as entries yet, so it would be one entry of
    // the whole repeat, a wrong value. Refused (row 175).
    for entry in &entries {
        if let ListEntry::Ref(p) = entry
            && ctx.iteration_reference_kind(*p).is_some()
        {
            return Err(crate::error::Error::Unsupported(format!(
                "a repeat whose iterations are each a bare reference, in a <{}>: write each in a tag of its type (`<number>$ns[$j]</number>`)",
                component_type.tag()
            )));
        }
    }
    let entries_written = entries.clone();
    // As many items of each collection as it reads.
    let cap = ctx.live_cap();
    // A capped typed list: each collection whose count is a cell is its
    // items, the live entries (ADR 0129, amended).
    let mut wide = true;
    // Where the items of each collection start, when other items follow
    // one: what follows moves up to its count (#3847).
    let mut packed = None;
    let (entries, counts) = if component_type.live_len().is_some() {
        use crate::components::operators::sort::live_operands_of;
        let (mut entries, mut counts, mut trailing, at) =
            live_operands_of(ctx, entries.clone(), true);
        let packs = matches!(
            kind,
            EntryKind::Text | EntryKind::Boolean | EntryKind::Number | EntryKind::Math
        );
        if !trailing && packs {
            packed = Some(at);
            trailing = true;
        }
        // A capped list before other items is one value of its live
        // entries, as before (ADR 0129).
        if !trailing {
            // The values a choice input has chosen are one value nowhere
            // (#3691), nor is a list named in every case (ADR 0143).
            if entries_written
                .iter()
                .any(|e| matches!(e, ListEntry::Ref(p) if ctx.ref_pieces(*p).is_some() || ctx.names_capped(*p).is_some_and(|c| c.sequence || c.in_cases)))
            {
                return Err(crate::error::Error::Unsupported(
                    "a list whose length changes before other items of a <list>: write it last"
                        .into(),
                ));
            }
            (entries, counts, trailing, _) = live_operands_of(ctx, entries_written, false);
            wide = false;
        }
        // Its live entries first: one such collection, written last.
        if !trailing {
            return Err(collection_not_last());
        }
        // One left whole, its iterations no one value each (`$v+1` with no
        // tag around it): as one number it would be no value at all.
        if kind == EntryKind::Number
            && entries
                .iter()
                .any(|entry| matches!(entry, ListEntry::Ref(p) if ctx.items_count(*p).is_some()))
        {
            return Err(crate::error::Error::Unsupported(
                "a <repeat> or <collect> in a list of numbers whose items are not each one value: write each in a <number>"
                    .into(),
            ));
        }
        (entries, counts)
    } else {
        // A repeat or a collect before other items, in a list of numbers:
        // as one number it would be no value at all.
        if kind == EntryKind::Number
            && entries.len() > 1
            && entries
                .iter()
                .any(|entry| matches!(entry, ListEntry::Ref(p) if ctx.items_count(*p).is_some()))
        {
            return Err(collection_not_last());
        }
        (entries, Vec::new())
    };
    // A capped list of no collection, a module's list attribute (ADR 0117,
    // amended): its written entries, then the missing value up to the cap
    // a collection's has, so every copy of the module holds as many cells
    // whatever it writes; its live length counts the written ones.
    let written = entries.len();
    let padded = component_type.live_len().is_some() && counts.is_empty() && ctx.is_module_attr();
    if padded && written > crate::components::operators::sort::MAX_LIVE_ITEMS {
        return Err(crate::error::Error::Unsupported(format!(
            "a module's list attribute of more than {} entries",
            crate::components::operators::sort::MAX_LIVE_ITEMS
        )));
    }
    let n = if padded {
        crate::components::operators::sort::MAX_LIVE_ITEMS
    } else {
        written
    };
    // Its rows count a capped list read whole as its cap only where it is
    // listed so.
    ctx.element_rows(&pieces, n, wide, &[]);
    let mut wiring = ElemWiring::with_list(component_type, n);
    // A boolean list's entry written as math text with references
    // (`!$p.open`, `$a and $b`) is a condition, as in a `<boolean>`.
    let conditions = if kind == EntryKind::Boolean {
        crate::components::operators::conditions(ctx, &mut wiring, &pieces)?
    } else {
        Vec::new()
    };
    let mut conditions = conditions.into_iter();
    // Math text with references inside its brackets is read where math is.
    if !matches!(
        kind,
        EntryKind::Number | EntryKind::Math | EntryKind::Boolean
    ) && entries.iter().any(|e| matches!(e, ListEntry::Math(_)))
    {
        return Err(crate::error::Error::Unsupported(format!(
            "a reference inside brackets in <{}>",
            component_type.tag()
        )));
    }
    // An `<m>` among maths is the math its LaTeX writes, as a `<math>`
    // reads it (#3163).
    let entries: Vec<ListEntry> = if kind == EntryKind::Math {
        entries
            .into_iter()
            .map(|entry| match entry {
                ListEntry::Ref(p) => ListEntry::Ref(ctx.notation_math(p).unwrap_or(p)),
                other => other,
            })
            .collect()
    } else {
        entries
    };
    // A piece of maths or numbers that doesn't parse (`@`) is a blank
    // entry, with a warning at the list, once (LISTS-1.8, VALUES-1.2,
    // #5770).
    if matches!(kind, EntryKind::Number | EntryKind::Math) {
        // Only a list of maths reads its text by its settings.
        let opts = if kind == EntryKind::Math {
            ctx.list_read_opts()
        } else {
            None
        };
        let bad = entries.iter().find_map(|e| {
            let ListEntry::Text(k, text) = e else {
                return None;
            };
            // Unbalanced brackets have their own warning (`doenet-i0058`).
            if text.trim().parse::<f64>().is_ok()
                || !crate::components::values::list::brackets_balance(text.chars())
            {
                return None;
            }
            let reason = crate::sym::Engine::new()
                .parse_tree_as::<u32>(text.trim(), opts.as_ref())
                .err()?;
            ctx.entry_math(&ListEntry::Text(*k, text.clone()))
                .is_none()
                .then(|| crate::error::Error::BadMath {
                    text: text.trim().to_string(),
                    reason,
                })
        });
        if let Some(error) = bad {
            ctx.warn_with(error.code(), &error.to_string(), &error.args());
        }
    }
    // A reference or an element child of another type than the list's
    // entries: converted, a type mix, or refused (`fit_entry`).
    let mut fits = Vec::with_capacity(entries.len());
    for entry in &entries {
        fits.push(match entry {
            ListEntry::Ref(p) => fit_entry(ctx, &mut wiring, kind, *p)?,
            _ => None,
        });
    }
    let entries = entries
        .into_iter()
        .zip(fits)
        .map(|(entry, fit)| match (entry, fit) {
            (_, Some(source)) => source.into(),
            (ListEntry::Math(_), None) if kind == EntryKind::Boolean => match conditions.next() {
                Some(port) => Wire::own(port),
                None => Wire::constant(0.0),
            },
            (entry, None) => entry_wire(ctx, &mut wiring, kind, intervals, entry),
        })
        .chain(std::iter::repeat_with(Wire::missing))
        .take(n)
        .collect();
    let entries = match packed {
        Some(at) if kind == EntryKind::Number && counts.len() > 1 => {
            packed_numbers(&mut wiring, cap, entries, &at, &counts)?
        }
        Some(at) => packed_entries(&mut wiring, cap, entries, &at, &counts)?,
        None => entries,
    };
    let mut max_number = Wire::constant(max);
    let mut entries = entries;
    if component_type.live_len().is_some() {
        // Entries past each collection's count are the missing value; its
        // rows hide past the live length, which counts them all.
        let others = if padded {
            written
        } else {
            n - counts.len() * cap
        };
        let live =
            crate::components::operators::sort::live_count(&mut wiring, cap, others, &counts);
        let mut varies = !counts.is_empty() || followed.is_some();
        let most = match followed {
            Some(source) => {
                let (written, most) = limit_followed(&mut wiring, source);
                max_number = Wire::own(written);
                Some(most)
            }
            None if max.is_finite() && !counts.is_empty() => {
                Some(wiring.hidden(Source::constant(max.max(0.0).floor())))
            }
            None => None,
        };
        let live = match most {
            Some(most) => {
                let live = wiring.hidden(Source::computed(OpSpec::Min, vec![live, most]));
                entries = kept(&mut wiring, live, entries, 1);
                live
            }
            None => live,
        };
        // A conditional alone in it, none of its cases shown: no items.
        let live = match ctx.shown_at_times(&pieces) {
            Some(choice) => {
                varies = true;
                let shown = wiring.hidden(Source::reference(choice));
                let any = wiring.hidden(Source::computed_k(OpSpec::Min, shown, 1.0));
                let pick = wiring.hidden(Source::computed_k(OpSpec::Add, any, 1.0));
                let none = wiring.hidden(Source::constant(0.0));
                let live = wiring.hidden(Source::computed(
                    OpSpec::Vec(VecOp::Choose { n: 2 }),
                    vec![pick, none, live],
                ));
                entries = kept(&mut wiring, live, entries, 1);
                live
            }
            None => live,
        };
        wiring.set_live(live);
        if varies {
            wiring.length_varies();
        }
    }
    wiring.set_entries(entries);
    Ok((wiring, n, max_number))
}

/// A `maxNumber` that follows `source` (list.max-number): its value, and
/// how many entries it keeps, all of them while it is no number.
pub(crate) fn limit_followed(wiring: &mut ElemWiring, source: Source) -> (Port, Port) {
    let written = wiring.hidden(source);
    let none = wiring.hidden(Source::constant(f64::INFINITY));
    let most = wiring.hidden(Source::computed(OpSpec::NanTo, vec![written, none]));
    let most = wiring.hidden(Source::computed(OpSpec::Floor, vec![most]));
    let most = wiring.hidden(Source::computed_k(OpSpec::Max, most, 0.0));
    (written, most)
}

/// `values`, `each` of them an entry's, those of the entries past the first
/// `live` the missing value: a write to one kept goes through.
pub(crate) fn kept(
    wiring: &mut ElemWiring,
    live: Port,
    values: Vec<Wire>,
    each: usize,
) -> Vec<Wire> {
    let missing = wiring.hidden(Source::constant(crate::program::MISSING));
    let picks: Vec<Port> = (1..=values.len().div_ceil(each))
        .map(|at| {
            // 1 for one kept, 2 for one past them.
            let at = wiring.hidden(Source::constant(at as f64));
            let past = wiring.hidden(Source::computed(OpSpec::Lt, vec![live, at]));
            wiring.hidden(Source::computed_k(OpSpec::Add, past, 1.0))
        })
        .collect();
    values
        .into_iter()
        .enumerate()
        .map(|(k, value)| {
            let value = wiring.hidden_wire(value);
            Wire::computed(
                OpSpec::Vec(VecOp::Choose { n: 2 }),
                vec![picks[k / each], value, missing],
            )
        })
        .collect()
}

/// [`packed_entries`] of numbers, however many collections are among them:
/// one instruction, which passes no write to the collections' items, `cap`
/// of each.
pub(crate) fn packed_numbers(
    wiring: &mut ElemWiring,
    cap: usize,
    entries: Vec<Wire>,
    at: &[usize],
    counts: &[LiveCount],
) -> crate::error::Result<Vec<Wire>> {
    let n = entries.len();
    let most = crate::limits::MAX_WIDE_VEC_IN - 2 * counts.len();
    if n > most {
        return Err(crate::error::Error::Unsupported(format!(
            "a list of more than {most} numbers, some after a collection whose count a value gives"
        )));
    }
    let mut args = Vec::with_capacity(n + 2 * counts.len());
    for (&at, &count) in at.iter().zip(counts) {
        args.push(wiring.hidden(Source::constant(at as f64)));
        args.push(count.port(wiring));
    }
    args.extend(entries.into_iter().map(|w| wiring.hidden_wire(w)));
    let head = wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::PackLists {
            n: crate::limits::byte(n),
            lists: crate::limits::byte(counts.len()),
            cap: crate::limits::byte(cap),
        }),
        args,
    ));
    Ok(wiring.outputs(head, n).into_iter().map(Wire::own).collect())
}

/// The most entries a list with items after a collection's makes: each
/// chooses among all that may stand there.
const MAX_PACKED: usize = 4 * crate::components::operators::sort::MAX_LIVE_ITEMS + 32;

/// `entries`, those of a list with a collection's items at each of `at`,
/// `counts` of them live, and other items among them, each one after a
/// collection moved up to follow the last of the items it has: from where
/// a collection starts, entry `j` is its item `j` while there is one, else
/// the other entry as far past them. Each collection has `cap` items.
pub(crate) fn packed_entries(
    wiring: &mut ElemWiring,
    cap: usize,
    mut entries: Vec<Wire>,
    at: &[usize],
    counts: &[LiveCount],
) -> crate::error::Result<Vec<Wire>> {
    if entries.len() > MAX_PACKED {
        return Err(crate::error::Error::Unsupported(format!(
            "a list of more than {MAX_PACKED} items, some after a collection whose count a value gives"
        )));
    }
    let one = wiring.hidden(Source::constant(1.0));
    for (&at, &count) in at.iter().zip(counts).rev() {
        let mut items = entries.split_off(at);
        let after = items.split_off(cap);
        if after.is_empty() {
            entries.append(&mut items);
            continue;
        }
        let count = count.port(wiring);
        let after: Vec<_> = after.into_iter().map(|w| wiring.hidden_wire(w)).collect();
        let slots = cap + after.len();
        let items = items
            .into_iter()
            .chain(std::iter::repeat_with(Wire::missing));
        for (j, item) in items.take(slots).enumerate() {
            let item = wiring.hidden_wire(item);
            let j = wiring.hidden(Source::constant((j + 1) as f64));
            // 1 for the item, 2 on for the others.
            let past = wiring.hidden(Source::computed(OpSpec::Sub, vec![j, count]));
            let pick = wiring.hidden(Source::computed(OpSpec::Add, vec![one, past]));
            let pick = wiring.hidden(Source::computed(OpSpec::Max, vec![one, pick]));
            let mut among = vec![item];
            among.extend(&after);
            entries.push(chosen(wiring, pick, among));
        }
    }
    Ok(entries)
}

/// Entry `pick` (from 1) of `among`, the missing value past them: one
/// choice, or a choice of the first [`MAX_VEC_IN`](crate::limits::MAX_VEC_IN)
/// or of the rest.
fn chosen(wiring: &mut ElemWiring, pick: Port, mut among: Vec<Port>) -> Wire {
    let choose = |pick, among: Vec<Port>| {
        let n = crate::limits::byte(among.len());
        let mut args = vec![pick];
        args.extend(among);
        Wire::computed(OpSpec::Vec(VecOp::Choose { n }), args)
    };
    const MOST: usize = crate::limits::MAX_VEC_IN - 1;
    if among.len() <= MOST {
        return choose(pick, among);
    }
    let rest = among.split_off(MOST);
    let most = wiring.hidden(Source::constant(MOST as f64));
    let past = wiring.hidden(Source::computed(OpSpec::Sub, vec![pick, most]));
    let rest = chosen(wiring, past, rest);
    let (first, rest) = (choose(pick, among), rest);
    let (first, rest) = (wiring.hidden_wire(first), wiring.hidden_wire(rest));
    let one = wiring.hidden(Source::constant(1.0));
    let over = wiring.hidden(Source::computed(OpSpec::Lt, vec![most, pick]));
    let which = wiring.hidden(Source::computed(OpSpec::Add, vec![one, over]));
    choose(which, vec![first, rest])
}

/// `entries`, what the attribute `attr` lists (a chart's `categories`), as
/// a list of texts reads them: each a text, a number or a boolean its
/// text; and how many are live, a cell where only the run knows.
pub(crate) fn texts_of_attribute(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    attr: crate::compile::api::Attr,
    pieces: Vec<ListPiece>,
) -> crate::error::Result<(Vec<Port>, Option<Port>)> {
    use crate::components::operators::sort::{live_count, live_operands_of};
    let entries = ctx.list_entries(pieces, f64::INFINITY)?;
    let cap = ctx.live_cap();
    let (entries, counts, trailing, at) = live_operands_of(ctx, entries, true);
    let n = entries.len();
    let mut wires = Vec::with_capacity(n);
    for (j, entry) in entries.into_iter().enumerate() {
        wires.push(match entry {
            ListEntry::Text(_, text) => {
                Wire::given_text(GivenId::Attr(attr, j as u32), ctx.intern(text.trim()))
            }
            ListEntry::Ref(p) => match fit_entry(ctx, wiring, EntryKind::Text, p)? {
                Some(source) => source.into(),
                None => entry_wire(ctx, wiring, EntryKind::Text, false, entry),
            },
            ListEntry::Math(_) => {
                return Err(crate::error::Error::Unsupported(format!(
                    "a reference inside brackets among the texts an attribute of <{}> lists",
                    ctx.component_type().tag()
                )));
            }
        });
    }
    if !trailing {
        wires = packed_entries(wiring, cap, wires, &at, &counts)?;
    }
    let live =
        (!counts.is_empty()).then(|| live_count(wiring, cap, n - counts.len() * cap, &counts));
    let ports = wires.into_iter().map(|w| wiring.hidden_wire(w)).collect();
    Ok((ports, live))
}

/// The entries an attribute lists, before their ports are made: how many
/// they take is known without a wiring ([`PlanCtx::list_entries`],
/// `live_operands_of`).
pub(crate) struct AttributeNumbers {
    entries: Vec<ListEntry>,
    counts: Vec<LiveCount>,
    trailing: bool,
    at: Vec<usize>,
}

impl AttributeNumbers {
    /// What `pieces` lists; none for an attribute that lists nothing.
    pub(crate) fn of(
        ctx: &mut PlanCtx<'_, '_>,
        pieces: Vec<ListPiece>,
    ) -> crate::error::Result<Option<Self>> {
        let entries = ctx.list_entries(pieces, f64::INFINITY)?;
        if entries.is_empty() {
            return Ok(None);
        }
        let (entries, counts, trailing, at) =
            crate::components::operators::sort::live_operands_of(ctx, entries, true);
        Ok(Some(Self {
            entries,
            counts,
            trailing,
            at,
        }))
    }

    /// How many entries it takes at most.
    pub(crate) fn most(&self) -> usize {
        self.entries.len()
    }

    /// Each entry's number, and how many are live.
    pub(crate) fn wire(
        self,
        ctx: &mut PlanCtx<'_, '_>,
        wiring: &mut ElemWiring,
    ) -> crate::error::Result<(Vec<Wire>, Port)> {
        use crate::components::operators::sort::live_count;
        use crate::components::operators::{PieceKind, operands_up_to};
        let cap = ctx.live_cap();
        // Counted in a byte, with the live length.
        let ports = operands_up_to(ctx, wiring, self.entries, PieceKind::Math, false, 254)?;
        let mut wires: Vec<Wire> = ports.into_iter().map(Wire::own).collect();
        if !self.trailing {
            wires = packed_numbers(wiring, cap, wires, &self.at, &self.counts)?;
        }
        let others = wires.len() - self.counts.len() * cap;
        let live = live_count(wiring, cap, others, &self.counts);
        Ok((wires, live))
    }
}

/// The numbers `pieces`, an attribute's, lists (a chart's `bins`), as one
/// math the view reads: their list, one alone that number, none a blank.
pub(crate) fn numbers_of_attribute(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    pieces: Vec<ListPiece>,
) -> crate::error::Result<Wire> {
    let Some(numbers) = AttributeNumbers::of(ctx, pieces)? else {
        return Ok(Wire::absent());
    };
    let (wires, live) = numbers.wire(ctx, wiring)?;
    let n = crate::limits::two_bytes(wires.len());
    let mut args = vec![live];
    args.extend(wires.into_iter().map(|w| wiring.hidden_wire(w)));
    Ok(Wire::computed(
        crate::program::OpSpec::Sym(SymKind::LiveList {
            n,
            width: 1,
            bracket: crate::sym::Bracketed::None,
            kinds: 0,
        }),
        args,
    ))
}

/// The number math text `id` is, an entry of a number list: `i^2` as the
/// engine evaluates it, `i` being the imaginary unit, as in a `<number>`.
fn number_of_expr(
    ctx: &PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    id: crate::compile::api::ExprId,
) -> Source {
    if !ctx.expr_is_complex(id) {
        return Source::math(id);
    }
    let held = wiring.hidden(Source::sym_expr(id, Post::None));
    Source::computed(OpSpec::Sym(SymKind::Evaluate), vec![held])
}

/// The math `p` names, what the case shown of a conditional holds, as a
/// write may change it (CHOICES-1.8, ACTIONS-1.4): its expression, or its
/// number as written where the math of every case is a number, which takes a
/// math that is none as a symbolic number (ADR 0139).
pub(crate) fn math_of_case(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, p: RefId) -> Source {
    let id = ctx
        .entry_math(&ListEntry::Ref(p))
        .expect("a reference is math");
    let expr = wiring.hidden(Source::sym_expr(id, Post::None));
    let held = wiring.hidden(Source::Flow(crate::compile::ir::Flow::MathHandle(
        id,
        Post::None,
    )));
    let number = wiring.hidden(Source::reference(p));
    let written = OpSpec::Sym(SymKind::NumberAsWritten { symbolic: true });
    let written = wiring.hidden(Source::computed(written, vec![number, expr, expr]));
    Source::held_by(held, held, written)
}

/// Entry `entry` of a value list whose entries are `kind`, as its wire:
/// a reference an alias of what it names (a math cell read as the number
/// it holds in a number list), a piece of text a given value of `kind`.
fn entry_wire(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    kind: EntryKind,
    intervals: bool,
    entry: ListEntry,
) -> Wire {
    // A math the build lowers to numbers: as written, its number what a
    // write through the list lands on, or a symbolic number (ADR 0139,
    // amended). A template of it would leave the math no writer (#3610).
    if kind == EntryKind::Math
        && let ListEntry::Ref(p) = entry
        && let Some(source) = ctx.lowered_math(p)
    {
        return source.into();
    }
    {
        match entry {
            // A number (a `<number>`, a point's coordinate, #2989): its
            // number as math, which a write of a number through the list
            // lands on; a symbol it takes none of (a number is no math).
            ListEntry::Ref(p)
                if kind == EntryKind::Math
                    && ctx.entry_kind(&entry) == Some(crate::compile::api::ValueKind::Number) =>
            {
                Source::op(
                    OpSpec::Sym(SymKind::NumberAsMath {
                        writes: true,
                        symbolic: false,
                    }),
                    vec![crate::compile::ir::Arg::Ref(
                        p,
                        crate::compile::ir::Sel::Whole,
                    )],
                )
                .into()
            }
            ListEntry::Ref(p)
                if kind == EntryKind::Math
                    && ctx.entry_kind(&entry) == Some(crate::compile::api::ValueKind::Math)
                    && ctx.is_what_a_case_shows(p) =>
            {
                math_of_case(ctx, wiring, p).into()
            }
            ListEntry::Ref(_) if kind == EntryKind::Math => {
                let id = ctx.entry_math(&entry).expect("a reference is math");
                Source::sym_expr(id, Post::None).into()
            }
            // A math cell is read as the number it holds.
            ListEntry::Ref(p) if kind == EntryKind::Number => ctx.entry_number(wiring, p).into(),
            ListEntry::Ref(p) => Source::reference(p).into(),
            ListEntry::Math(id) if kind == EntryKind::Number => {
                number_of_expr(ctx, wiring, id).into()
            }
            ListEntry::Math(id) => {
                Source::sym_expr(id, Post::None.with_shapes(false, intervals)).into()
            }
            ListEntry::Text(k, text) => {
                let id = GivenId::Children(k);
                if matches!(kind, EntryKind::Number | EntryKind::Math) {
                    ctx.warn_of_half_expression(&text);
                }
                match kind {
                    EntryKind::Number => match text.parse::<f64>() {
                        Ok(v) => Wire::given(id, v),
                        // Math, numeric or not (`1+1`, `x`), or none (`@`).
                        Err(_) => match ctx.entry_math(&ListEntry::Text(k, text)) {
                            Some(expr) => number_of_expr(ctx, wiring, expr).into(),
                            // None: a blank (VALUES-2.3, #5770).
                            None => Wire::given(id, crate::program::MISSING),
                        },
                    },
                    EntryKind::Text => Wire::given_text(id, ctx.intern(&text)),
                    EntryKind::Boolean => {
                        let v = text_as_boolean(ctx, &text);
                        Wire::given(id, f64::from(u8::from(v)))
                    }
                    // As written: a given expression a write may change, or
                    // blank for text that is no math.
                    EntryKind::Math => {
                        // Read as its list's `splitSymbols` and
                        // `functionSymbols` say (#2986).
                        let opts = ctx.list_read_opts();
                        let tree = crate::sym::Engine::new()
                            .parse_tree_as(text.trim(), opts.as_ref())
                            .ok();
                        // A relation is no given math (`x=1`): read as a
                        // `<math>` reads its text, an expression of its
                        // own, which no write changes (ANSWERS-1.8).
                        if tree.is_none()
                            && let Some(expr) = ctx.entry_math(&ListEntry::Text(k, text.clone()))
                        {
                            return Source::sym_expr(
                                expr,
                                Post::None.with_shapes(false, intervals),
                            )
                            .into();
                        }
                        Wire::given_math(
                            id,
                            tree.map(|t| if intervals { t.intervals() } else { t }),
                        )
                    }
                    EntryKind::Point | EntryKind::Any => {
                        unreachable!("a value list's entries are values of a kind")
                    }
                }
            }
        }
    }
}

/// Reference `p`, an entry of a value list whose entries are `kind`, when
/// it names a value of another type (REFERENCES-2.2, ADR 0064 §3): shown as a text
/// in a text list; a type mix with a warning, the missing value where a
/// boolean meets a number or a math (VALUES-1.4), and false where a number,
/// a math, a text or a point meets a boolean (VALUES-1.4, VALUES-1.3); in a
/// number list, a text the
/// number it writes (`SymKind::TextAsNumber`). `None` for an entry of the
/// list's type, for a text in a math list, whose entry reads it as the
/// expression it writes, and for one the records don't type.
pub(crate) fn fit_entry(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    kind: EntryKind,
    p: RefId,
) -> crate::error::Result<Option<Source>> {
    if matches!(kind, EntryKind::Number | EntryKind::Math) {
        ctx.refuse_label_item(p)?;
    }
    if matches!(kind, EntryKind::Number | EntryKind::Math) && ctx.blank_label(p) {
        return Ok(Some(Source::constant(crate::program::MISSING)));
    }
    let Some(have) = ctx.entry_kind(&ListEntry::Ref(p)) else {
        // An object or notation with no value (a `<line>`, an `<m>`) among
        // booleans: false, with a warning, as in a `<boolean>` (#3163).
        if kind == EntryKind::Boolean
            && let Ok(Some(ty)) = ctx.reference_type(p)
            && boolean::valueless(ty.tag())
        {
            let message = format!(
                "{} is a <{}>, not true or false",
                ctx.ref_shown(p),
                ty.tag()
            );
            ctx.type_mix(Some(p), &message);
            return Ok(Some(Source::constant(0.0)));
        }
        return Ok(None);
    };
    Ok(match (kind, have) {
        (_, ValueKind::List) => None,
        (EntryKind::Number | EntryKind::Math, ValueKind::Boolean) => {
            let message = ctx.boolean_as_number(p);
            Some(ctx.type_mix(Some(p), &message))
        }
        // A text is the number it writes, as math reads it, else NaN, as in
        // a `<number>` (VALUES-2.8).
        (EntryKind::Number, ValueKind::Text) => {
            let held = wiring.hidden(Source::reference(p));
            let op = crate::program::OpSpec::Sym(SymKind::TextAsNumber {
                nan: true,
                latex: ctx.read_text_as_written(p).reads_latex(),
            });
            Some(Source::computed(op, vec![held]))
        }
        // A text in a math list is the expression it writes, which the
        // entry's math reads as a text leaf (`SymKind::TextAsMath`).
        (EntryKind::Math, ValueKind::Text) => None,
        (EntryKind::Boolean, ValueKind::Boolean) => None,
        // A boolean is never blank (VALUES-1.3): the mix is false, as in a
        // `<boolean>`.
        (EntryKind::Boolean, other) => {
            let message = ctx.not_a_boolean(p, other);
            ctx.type_mix(Some(p), &message);
            Some(Source::constant(0.0))
        }
        (EntryKind::Text, ValueKind::Text) => None,
        (EntryKind::Text, other) => text::shown(ctx, wiring, p, other),
        _ => None,
    })
}

/// The text of `entries` joined with commas, each as it reads (a `Join`,
/// ADR 0053): a hidden port per entry, a reference's alias. A string made
/// in the tick when an entry is not constant.
pub(crate) fn joined(wiring: &mut ElemWiring, entries: Vec<ListEntry>, booleans: bool) -> Source {
    let ports: Vec<_> = entries
        .into_iter()
        .filter_map(|e| match e {
            ListEntry::Ref(p) => Some(wiring.hidden(Source::reference(p))),
            _ => None,
        })
        .collect();
    if ports.is_empty() {
        return Source::constant(crate::program::MISSING);
    }
    join_any(wiring, ports, booleans)
}

/// The text of `entries`, each as a reader sees it (text.values): joined
/// with commas, or with nothing between them when not `commas`, as a list
/// written `displayWithCommas="false"` shows them (LISTS-1.1, #4311).
pub(crate) fn joined_as(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    entries: Vec<ListEntry>,
    commas: bool,
) -> Source {
    let mut ports = Vec::with_capacity(entries.len());
    for e in entries {
        let ListEntry::Ref(p) = e else { continue };
        let text = match ctx.entry_kind(&e) {
            Some(kind) => text::shown(ctx, wiring, p, kind),
            None => None,
        };
        ports.push(wiring.hidden(text.unwrap_or_else(|| Source::reference(p))));
    }
    if ports.is_empty() {
        return Source::constant(crate::program::MISSING);
    }
    if commas {
        // One list whole takes a change, each item its part (text.change).
        return match u8::try_from(ports.len()) {
            Ok(n) => {
                let op = crate::program::OpSpec::Sym(SymKind::Join {
                    n,
                    kinds: 0,
                    booleans: false,
                    writes: true,
                });
                Source::computed(op, ports)
            }
            Err(_) => join_any(wiring, ports, false),
        };
    }
    in_chunks(wiring, ports, |ports, _| {
        let op = crate::program::OpSpec::Sym(SymKind::JoinWith {
            n: crate::limits::byte(ports.len()),
            kinds: 0,
            sep: crate::program::texts::Sep::Empty,
        });
        Source::computed(op, ports)
    })
}

/// [`join`] of any number of ports: of more than one operator reads, the
/// text of each run of them, joined.
fn join_any(wiring: &mut ElemWiring, ports: Vec<Port>, booleans: bool) -> Source {
    in_chunks(wiring, ports, |ports, texts| {
        join(ports, booleans && !texts)
    })
}

/// `join` of `ports`, each run of as many as an operator reads made a
/// hidden port first where there are more. `join` is told whether what it
/// is given are such texts.
fn in_chunks(
    wiring: &mut ElemWiring,
    ports: Vec<Port>,
    join: impl Fn(Vec<Port>, bool) -> Source,
) -> Source {
    const MOST: usize = u8::MAX as usize;
    if ports.len() <= MOST {
        return join(ports, false);
    }
    let texts: Vec<Port> = ports
        .chunks(MOST)
        .map(|run| wiring.hidden(join(run.to_vec(), false)))
        .collect();
    join(texts, true)
}

/// `ports` joined into one text, as a list's text joins its entries.
pub(crate) fn join(ports: Vec<Port>, booleans: bool) -> Source {
    let op = crate::program::OpSpec::Sym(SymKind::Join {
        n: crate::limits::byte(ports.len()),
        kinds: 0,
        booleans,
        writes: false,
    });
    Source::computed(op, ports)
}

/// A value list's `text`: its `n` entries joined, as [`joined`] joins
/// them (the current core's `text` of a list).
pub(crate) fn joined_entries(wiring: &mut ElemWiring, n: usize, booleans: bool) -> Source {
    if n == 0 {
        // No entries: the missing value (ADR 0041 decision 5).
        return Source::constant(crate::program::MISSING);
    }
    let ports = (0..n).map(|k| wiring.entry(k)).collect();
    join_any(wiring, ports, booleans)
}

/// The `text` of a value list of which only the first `count` of its `n`
/// entries are live: those joined, as [`joined_entries`] joins them.
pub(crate) fn live_entries(
    wiring: &mut ElemWiring,
    n: usize,
    booleans: bool,
    count: Port,
) -> Source {
    // More than one operator reads: as a list of a fixed count.
    let Ok(inputs) = u8::try_from(n + 1) else {
        return joined_entries(wiring, n, booleans);
    };
    let mut ports: Vec<Port> = (0..n).map(|k| wiring.entry(k)).collect();
    ports.push(count);
    let join = SymKind::JoinWith {
        n: inputs,
        kinds: 0,
        sep: crate::program::texts::Sep::Live { booleans },
    };
    Source::computed(OpSpec::Sym(join), ports)
}

/// The count attribute `name` gives as `v`, rounded as an integer
/// attribute is (a half up), when it is in `takes`; else None, an error
/// at the attribute saying what it takes,
/// and the element is made as if it were not written (DIAGNOSTICS-2.8).
pub(crate) fn whole_count(
    ctx: &mut PlanCtx<'_, '_>,
    name: &'static str,
    v: f64,
    takes: std::ops::RangeInclusive<usize>,
) -> Option<usize> {
    let n = crate::program::js_round(v);
    if n >= *takes.start() as f64 && n <= *takes.end() as f64 {
        return Some(n as usize);
    }
    let text = ctx
        .written_attr_nodes(name)
        .and_then(|nodes| ctx.literal_text(&nodes))
        .map_or_else(|| v.to_string(), |t| t.trim().to_string());
    ctx.error_not_boxing(&crate::Error::BadParameter {
        attr: name.into(),
        text,
        wanted: crate::error::Wanted::Whole(*takes.start(), *takes.end()),
    });
    None
}

/// The display settings of a value (ADR 0058), which a list's made rows
/// take from the list (#4176).
pub(crate) const DISPLAY_SETTINGS: [&str; 6] = [
    "displayDigits",
    "displayDecimals",
    "displaySmallAsZero",
    "padZeros",
    "avoidScientificNotation",
    "displayBlanks",
];

/// `<number>`: a numeric value.
pub mod number {
    use super::*;

    component! {
        /// `<number>`.
        tags: ["number"],
        flags: [copyable, warns_at_blank_content],
        roles: [Index, Value],
        value: Number,
        props {
            value: children { rendered },
            // How its value shows (ADR 0058).
            displayDigits: display,
            displayDecimals: display,
            displaySmallAsZero: display,
            padZeros: display,
            avoidScientificNotation: display,
            displayBlanks: display,
            // Shown neither drawn nor in its parent's text; planned as a
            // display setting is (ADR 0071).
            hide: display,
            ..anchor
        }
        // Drawn as math rather than text: the renderer's (#2987).
        presentation { renderAsMath }
        attributes {
            // Read where its children are planned: a boolean in them is 1
            // or 0, the one place one is (VALUES-1.4).
            convertBoolean: On,
            // Numbers in scientific notation (`1E3`), read where its
            // children are planned, as a `<math>`'s are (ADR 0104).
            parseScientificNotation: Bool(false),
            // Its value when it would be `＿` (VALUES-2.5).
            valueOnBlank: Scalar,
            // Its value when it isn't a number, `＿` too (#2987).
            valueOnNaN: Scalar,
            // Its first value, read once when it is made and then its own
            // (COPIES-1.7, #3244): parsed as its content would be.
            initialValue: Written,
        }
        // A click or a focus: what waits on it acts (ADR 0092).
        actions {
            numberClicked: crate::components::geometry::point::nothing [Click],
            numberFocused: crate::components::geometry::point::nothing [Focus],
        }
        children: Value,
        planner: Props,
    }
}

/// `mathValue`: a `$ref` child naming a math cell that stands for no
/// component's expression, an entry of a math list (ADR 0041).
pub(crate) mod math_value {
    use super::*;

    component! {
        /// What `$ml[2]` shows as: the expression its one cell holds, or
        /// the number where the entry aliases one. Made by the builder.
        tags: ["mathValue"],
        flags: [copyable, internal],
        roles: [MathValue],
        value: Held,
        props {
            value: attr(NO_VALUE) { rendered },
            // How its value shows: its list's (ADR 0058, #4176).
            displayDigits: display,
            displayDecimals: display,
            displaySmallAsZero: display,
            padZeros: display,
            avoidScientificNotation: display,
            displayBlanks: display,
            ..anchor
        }
        // A click or a focus, as a `<math>`'s: what waits on it acts (ADR
        // 0092); an entry of a list of maths is one (LISTS-2.6, #4695).
        actions {
            mathClicked: crate::components::geometry::point::nothing [Click],
            mathFocused: crate::components::geometry::point::nothing [Focus],
        }
        planner: Props,
    }
}

pub(crate) mod evaluate {
    use super::*;
    use crate::compile::api::{InputsGiven, Port};
    use crate::components::{ComponentType, ConstrainTarget, FUNCTION_PROPS};
    use crate::error::Result;

    component! {
        /// `<evaluate function="$f" input="$a"/>`: the function (ADR 0049)
        /// at its inputs, missing outside its domain; of a math, its
        /// expression in `x`. Symbolic or numeric as the function is
        /// (ADR 0081), as an operator over math is (ADR 0043): `expr`
        /// its expression with the inputs substituted when the function's
        /// `symbolicExpr` is math, else no value, and `value` its number,
        /// the expression's or the function's at the input's value.
        /// `forceSymbolic` and `forceNumeric` decide instead. Shown as
        /// its expression, else its number (a function macro `$$f(x)` in
        /// text, ADR 0075).
        tags: ["evaluate"],
        flags: [copyable],
        value: Math(expr),
        props {
            function: by_planner,
            input: by_planner,
            expr: by_planner { rendered, expr_of: expr },
            value: by_planner { rendered, expr_of: expr },
            // Its function at its inputs as an expression, symbolic
            // whatever `forceNumeric` says, as the current core's
            // `formula`. Made only where read (ADR 0127).
            formula: by_planner { derived, expr_of: formula },
            // Its value as a function's formula made of it reads it
            // (`$$h(x)+1`, `SymKind::Applied`).
            applied: by_planner,
            // How its value shows (ADR 0058): its own, else its
            // function's (ADR 0095).
            displayDigits: display,
            displayDecimals: display,
            displaySmallAsZero: display,
            padZeros: display,
            avoidScientificNotation: display,
            displayBlanks: display,
            // Attributes read back as the current core shows them (ADR 0124).
            format: echo_choice(&["text", "latex"]),
            simplify: echo_choice(crate::components::values::math::SIMPLIFY),
            expand: echo("false"),
            renderMode: echo_choice(&["inline", "display"]),
            unordered: echo("false"),
            createVectors: echo("false"),
            createIntervals: echo("false"),
            splitSymbols: echo("true"),
            parseScientificNotation: echo("false"),
            positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
            forceSymbolic: echo("false"),
            forceNumeric: echo("false"),
            ..anchor
        }
        attributes {
            function: Ref,
            input: Entries,
            forceSymbolic: On,
            forceNumeric: On,
            // Done to its value after the function's own, as a math's
            // (the current core's `<evaluate>` is a math).
            simplify: Text,
            expand: OnOrRef,
            // How its value is typeset, as a `<math>`'s.
            renderMode: ChoiceOrRef(&["inline", "display"]),
            // A math's, which the current core's `<evaluate>` does not
            // apply (its value is the function's, a vector or not as it
            // is): accepted and read back (#2866).
            createVectors: On,
            createIntervals: On,
            // Read where it is compared (ADR 0041, decision 7), as a
            // `<math>`'s: its entries match in any order.
            unordered: Flag(false),
            // How the text of its `input` is read, as a `<math>`'s (ADR
            // 0083, 0104), as the current core's; its `format`, which reads
            // only a math's own text, and an `<evaluate>` has none, changes
            // nothing: accepted and read back (#2866).
            format: Text,
            splitSymbols: Bool(true),
            functionSymbols: Text,
            parseScientificNotation: Bool(false),
        }
        planner: Plan(plan),
    }

    /// Whether a type's table has the prop `name`.
    fn has_prop(ty: ComponentType, name: &str) -> bool {
        ty.prop_defs().iter().any(|d| d.name == name)
    }

    /// The inputs `input` writes (ADR 0081), as a list's entries are
    /// read (`2 3`, `$a $b`, `$l`), text split at its commas too (`$$f(2,
    /// 3)` is written `input="2, 3"`), each a math cell.
    fn inputs(ctx: &mut PlanCtx<'_, '_>, pieces: Vec<ListPiece>) -> Result<(Vec<Wire>, Count)> {
        let mut out = Vec::new();
        let mut count = Count {
            fixed: true,
            by_value: false,
            tuple: false,
            blank: false,
            at_times: Vec::new(),
            lists: 0,
            varies: None,
        };
        // Its text read as a `<math>`'s, by its `splitSymbols`,
        // `functionSymbols` and `parseScientificNotation`, as the current
        // core's; its `format` not (#2866).
        let read = crate::components::operators::over_math::reading(ctx, &[])
            .map(|mut opts| {
                opts.latex = false;
                opts
            })
            .filter(|opts| !opts.is_default());
        // A list whose items are no values a function takes, given whole:
        // a blank, with a warning at it (#4581).
        let mut pieces: Vec<ListPiece> = pieces.into_iter().flat_map(split_arguments).collect();
        // One standing alone among a math's arguments (`$$f($cl, 3)`,
        // `$$g(($cl))`): it names nothing, the blank where it stands.
        for piece in &pieces {
            if let ListPiece::Math(frags) = piece {
                for (k, frag) in frags.iter().enumerate() {
                    let PieceFrag::Ref(p) = frag else { continue };
                    let before = match k.checked_sub(1).map(|j| &frags[j]) {
                        None => true,
                        Some(PieceFrag::Text(t)) => {
                            matches!(t.trim_end().chars().last(), None | Some('(' | ','))
                        }
                        Some(PieceFrag::Ref(_)) => false,
                    };
                    let after = match frags.get(k + 1) {
                        None => true,
                        Some(PieceFrag::Text(t)) => {
                            matches!(t.trim_start().chars().next(), None | Some(')' | ','))
                        }
                        Some(PieceFrag::Ref(_)) => false,
                    };
                    if before && after && ctx.argument_not_a_value(*p).is_some() {
                        ctx.names_nothing(*p);
                        count.blank = true;
                    }
                }
            }
        }
        let mut blanks = Vec::new();
        for (k, piece) in pieces.iter().enumerate() {
            if let ListPiece::Reference(p) = piece
                && let Some(blank) = ctx.argument_not_a_value(*p)
            {
                blanks.push((k, blank));
            }
        }
        if !blanks.is_empty() {
            count.blank = true;
            let at: Vec<usize> = blanks.iter().map(|b| b.0).collect();
            let kept: Vec<ListPiece> = pieces
                .drain(..)
                .enumerate()
                .filter(|(k, _)| !at.contains(k))
                .map(|(_, piece)| piece)
                .collect();
            // In order: each piece kept planned alone, each blank in its place.
            let mut blanks = blanks.into_iter().peekable();
            let mut k = 0;
            for piece in kept {
                while let Some((_, blank)) = blanks.next_if(|b| b.0 == k) {
                    out.push(blank.into());
                    k += 1;
                }
                let (more, of) = inputs(ctx, vec![piece])?;
                count.lists |= of.lists.checked_shl(out.len() as u32).unwrap_or(0);
                out.extend(more);
                count.at_times.extend(of.at_times);
                k += 1;
            }
            out.extend(blanks.map(|(_, blank)| blank.into()));
            return Ok((out, count));
        }
        let pieces = pieces
            .into_iter()
            .flat_map(|piece| match piece {
                // One every condition of which is written false gives no
                // input, ever (CHOICES-1.8).
                ListPiece::Reference(p) if ctx.never_shows(p) => Vec::new(),
                ListPiece::Reference(p) => {
                    // Cases that give different numbers of inputs: how
                    // many is decided by which is shown (#5180).
                    if count.varies.is_none() && ctx.counts_vary(p) {
                        count.varies = Some(ctx.ref_shown(p));
                    }
                    // A list of `<m>`s is their maths (REFERENCES-2.2).
                    if let Some(items) = ctx.maths_shown_by_items(p) {
                        return items.into_iter().map(ListPiece::Reference).collect();
                    }
                    // A conditional is the one value it shows, and gives
                    // no input while it shows nothing (CHOICES-1.8).
                    match ctx.value_shown(p).or_else(|| ctx.list_shown(p)) {
                        Some(q) => {
                            let at_times = ctx.shows_nothing_at_times(q);
                            let q = vec![ListPiece::Reference(q)];
                            if at_times {
                                let n = ctx.list_entries(q.clone(), f64::INFINITY);
                                count.at_times.push((p, n.map_or(1, |n| n.len())));
                            }
                            q
                        }
                        None => vec![piece],
                    }
                }
                _ => vec![piece],
            })
            .collect();
        let entries = ctx.list_entries(pieces, f64::INFINITY)?;
        count.tuple = entries.len() == 1 && ctx.attr_written_tuple("input");
        for entry in entries {
            // A point's coordinates read whole (`$v.xs`): each one an
            // input, as many as it has (#2989).
            let parts = match &entry {
                ListEntry::Ref(p) => ctx.list_part_refs(*p),
                _ => None,
            };
            let coordinates = parts.is_some();
            let entries = match &entry {
                _ if let Some(parts) = parts => parts.into_iter().map(ListEntry::Ref).collect(),
                ListEntry::Text(k, text) => split_top_commas(text)
                    .into_iter()
                    .map(|t| ListEntry::Text(*k, t))
                    .collect(),
                _ => vec![entry],
            };
            for entry in entries {
                // What is no value a function takes: a blank, with a
                // warning at it (#4581).
                if let ListEntry::Ref(p) = &entry
                    && !coordinates
                    && let Some(blank) = ctx.argument_not_a_value(*p)
                {
                    count.blank = true;
                    out.push(blank.into());
                    continue;
                }
                match &entry {
                    // A coordinate of those: one input each, which the
                    // current core says nothing of.
                    ListEntry::Ref(_) if coordinates => count.fixed = false,
                    // What a reader enters in an input (`$t` of a math
                    // input) is one math, so one input whatever it is, a
                    // tuple too (LISTS-1.7, #5234); a list input's entries
                    // are inputs each, its value deciding how many.
                    ListEntry::Ref(p)
                        if ctx.ref_prop_name(*p).is_none()
                            && ctx
                                .reference_type(*p)
                                .ok()
                                .flatten()
                                .is_some_and(|ty| ty.is_input()) =>
                    {
                        if !ctx.is_one_argument(*p) {
                            count.by_value = true;
                        }
                    }
                    // A tuple written with references is one input.
                    ListEntry::Math(_) if count.tuple => {}
                    // An entry, a value and a point are each one input
                    // (LISTS-1.7).
                    ListEntry::Ref(p) if ctx.is_one_argument(*p) => {}
                    // Any other reference (a list, a collect) or a math
                    // written with references may give any count.
                    ListEntry::Ref(_) | ListEntry::Math(_) => count.fixed = false,
                    ListEntry::Text(..) => {}
                }
                let id = match (&entry, &read) {
                    (ListEntry::Text(_, text), Some(opts)) => {
                        Some(ctx.text_math_as(text, opts.clone()))
                    }
                    _ => ctx.entry_math(&entry),
                };
                if let Some(id) = id {
                    if let ListEntry::Ref(p) = &entry
                        && ctx.is_a_list_given(*p)
                    {
                        count.lists |= 1u64.checked_shl(out.len() as u32).unwrap_or(0);
                    }
                    out.push(Source::sym_expr(id, Post::None).into());
                }
            }
        }
        Ok((out, count))
    }

    /// The inputs a piece of `input` writes with references, split at its
    /// commas outside any bracket pair (`$$f($a, $b)`), so each is read as
    /// one written apart.
    fn split_arguments(piece: ListPiece) -> Vec<ListPiece> {
        let ListPiece::Math(frags) = piece else {
            return vec![piece];
        };
        let mut out: Vec<Vec<PieceFrag>> = vec![Vec::new()];
        let mut depth = 0i32;
        for frag in &frags {
            let PieceFrag::Text(text) = frag else {
                out.last_mut().expect("one").push(frag.clone());
                continue;
            };
            let mut run = String::new();
            for c in text.chars() {
                match c {
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' => depth -= 1,
                    ',' if depth == 0 => {
                        let done = std::mem::take(&mut run);
                        if !done.trim().is_empty() {
                            out.last_mut().expect("one").push(PieceFrag::Text(done));
                        }
                        out.push(Vec::new());
                        continue;
                    }
                    _ => {}
                }
                run.push(c);
            }
            if !run.trim().is_empty() {
                out.last_mut().expect("one").push(PieceFrag::Text(run));
            }
        }
        // Brackets that don't pair, or an input left out: read whole.
        if depth != 0 || out.iter().any(Vec::is_empty) {
            return vec![ListPiece::Math(frags)];
        }
        out.into_iter()
            .map(|frags| match &frags[..] {
                [PieceFrag::Ref(p)] => ListPiece::Reference(*p),
                [PieceFrag::Text(text)] => ListPiece::Text(text.trim().to_string()),
                _ => ListPiece::Math(frags),
            })
            .collect()
    }

    /// How the count of an `<evaluate>`'s inputs is decided: `fixed` where
    /// no list among them may give any count, and `tuple` where it is one
    /// written tuple.
    struct Count {
        fixed: bool,
        /// A list input's value decides the count.
        by_value: bool,
        tuple: bool,
        /// One is no value a function takes, a blank already warned of
        /// (#4581): the evaluation is the blank, and no count is said.
        blank: bool,
        /// The conditionals given that show nothing at times, and how many
        /// inputs fewer there are then.
        at_times: Vec<(RefId, usize)>,
        /// Which inputs are lists given whole (bit `i` for input `i`), as
        /// many inputs as they hold: none for an empty one.
        lists: u64,
        /// A conditional given whose cases give different numbers of
        /// inputs, as shown: what the document's values decide (#5180).
        varies: Option<String>,
    }

    /// `doenet-w0249` (LISTS-1.7, #4759): an `<evaluate>` given `given`
    /// inputs where its function takes `takes`, as `by` gives it, a blank:
    /// an info where what a reader enters decides either count
    /// (DIAGNOSTICS-2.2), a warning where a fixed value read by a reference
    /// decides how many it takes; else it can never work, another input's
    /// value being one input whatever it is, so an error, at a call or at
    /// an `<evaluate>`'s `input` (#5981).
    fn argument_count(
        ctx: &mut PlanCtx<'_, '_>,
        given: usize,
        (takes, by): (usize, InputsGiven),
        count: &Count,
    ) {
        let call = ctx.written_as_call();
        let called = call.is_some();
        let (message, args) = argument_count_words(given, takes, count.tuple, call);
        if count.by_value || by == InputsGiven::ByReader {
            ctx.info_at_attribute(None, "doenet-w0249", &message, &[]);
        } else if by == InputsGiven::ByReference {
            ctx.warn_decided("doenet-w0249", &message, &args);
        } else if called {
            ctx.error_listing("doenet-w0249", &message, &args, Vec::new());
        } else {
            ctx.error_at_attribute("input", "doenet-w0249", &message, &args);
        }
    }

    /// What `doenet-w0249` says, and its values: `given` inputs, one of them
    /// alone a tuple where `tuple`, for a function that takes `takes`, in an
    /// `<evaluate>` or in the call `call` (`Dast::call_written`).
    pub(crate) fn argument_count_words(
        given: usize,
        takes: usize,
        tuple: bool,
        call: Option<[String; 2]>,
    ) -> (String, Vec<(&'static str, String)>) {
        let plural =
            |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
        if let Some([function, input]) = call {
            let input = input.trim();
            let entries = input.strip_prefix('(').and_then(|s| s.strip_suffix(')'));
            let separate = format!("{function}({})", entries.unwrap_or(input));
            let advice = match takes {
                _ if tuple => format!(
                    "A tuple is one argument. To give its entries as the arguments, write them separately, as in `{separate}`."
                ),
                0 => "Give it no arguments.".to_string(),
                1 => "Give it 1 argument.".to_string(),
                _ => format!(
                    "Give it {takes} arguments, separated by commas, or a list of {takes} items."
                ),
            };
            let reference = format!("{function}({input})");
            let message = format!(
                "`{reference}` gives the function {}, and it takes {takes}, so it is a blank. {advice}",
                plural(given, "argument", "arguments")
            );
            let args = vec![
                ("form", "call".to_string()),
                ("reference", reference),
                ("given", given.to_string()),
                ("count", takes.to_string()),
                ("kind", if tuple { "tuple" } else { "other" }.to_string()),
                ("separate", separate),
                ("list", "none".to_string()),
            ];
            return (message, args);
        }
        let advice = if tuple {
            "A tuple is one input. To give its entries, write them separately in `input`, or give a list of them.".to_string()
        } else if takes == 0 {
            "Give `input` no values.".to_string()
        } else {
            format!(
                "Give `input` {}{}.",
                plural(takes, "value", "values"),
                if takes > 1 {
                    format!(", or a list of {takes} items")
                } else {
                    String::new()
                }
            )
        };
        let message = format!(
            "This `<evaluate>` gives the function {}, and it takes {takes}, so it is a blank. {advice}",
            plural(given, "input", "inputs")
        );
        let args = vec![
            ("form", "tag".to_string()),
            ("given", given.to_string()),
            ("count", takes.to_string()),
            ("kind", if tuple { "tuple" } else { "other" }.to_string()),
        ];
        (message, args)
    }

    /// The inputs as math cells, and the evaluation two ways (ADR 0081):
    /// the function of one variable at the input's value (`EvalFunction`,
    /// or `x` set in a math's expression), a number, and the function at
    /// the inputs (`SubstituteFunction`), symbolic or numeric as its first
    /// input says, an expression; `value` is the one the function's kind
    /// picks, or the element's `force`.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        // `$$s` with no inputs evaluates nothing: an error where it is
        // written, not read as `$s` (NAMES-1.3, #5118).
        if let Some(written) = ctx.bare_call_written() {
            return Err(crate::error::Error::EvaluatesNothing(written));
        }
        let attrs = Attrs::of(ctx.record());
        let at = Props::PORTS;
        let mut wiring = ElemWiring::of(ctx.component_type());
        let (mut given, mut count) = inputs(ctx, attrs.input)?;
        let k = given.len();
        let input = if k == 1 {
            given.remove(0)
        } else {
            Wire::absent()
        };
        let mut rest: Vec<Port> = given.into_iter().map(|w| wiring.hidden_wire(w)).collect();
        let Some(p) = attrs.function else {
            wiring.set_planned(Planned {
                function: Wire::absent(),
                input,
                expr: Wire::absent(),
                value: Wire::absent(),
                // The blank, as the current core's.
                formula: Wire::missing(),
                applied: Wire::absent(),
            });
            return Ok(wiring);
        };
        if k == 1 {
            rest = vec![at.input];
        }
        // Given more or fewer inputs than its function takes, both fixed:
        // a blank, said at compile.
        let mut miscounted = false;
        if count.fixed
            && !count.blank
            && (k > 0 || ctx.written_as_call().is_some())
            && let Some((takes, by)) = ctx.referent_num_inputs(p)
            && takes != k
        {
            // One input too many only while a conditional shows one.
            let fewer = count.at_times.iter().fold(vec![k], |fewer, (_, n)| {
                let without = fewer.iter().filter_map(|k| k.checked_sub(*n));
                fewer.iter().copied().chain(without).collect()
            });
            if fewer.contains(&takes) {
                return Err(crate::error::Error::Unsupported(
                    "a function given a conditional that shows nothing in place of an input".into(),
                ));
            }
            argument_count(ctx, k, (takes, by), &count);
            // A reader gives its variable: an info (DIAGNOSTICS-2.2, #5354).
            count.by_value |= by == InputsGiven::ByReader;
            // One math is one input even where its value is a list, which
            // the evaluation would take apart (LISTS-1.7).
            miscounted = k == 1 && !count.by_value;
        } else if !count.blank
            && let Some(shown) = &count.varies
        {
            // How many inputs a conditional gives is decided by which case
            // a reader's values show: an info at load, whatever is shown
            // then (DIAGNOSTICS-2.9, #5180).
            let takes = ctx
                .referent_num_inputs(p)
                .map_or("as many as it takes".to_string(), |(n, _)| n.to_string());
            let message = format!(
                "This `<evaluate>` gives the function a number of inputs that depends on what `{shown}` shows, which the document's values decide: while that is not {takes}, it is a blank."
            );
            ctx.info_at_attribute(None, "doenet-w0249", &message, &[]);
        }
        // A function whose `numInputs` a value gives (#5383): a blank while
        // that isn't how many inputs this gives it, an info at load where a
        // reader decides it (DIAGNOSTICS-2.9).
        let live_takes = if count.fixed
            && !count.blank
            && k > 0
            && ctx.referent_num_inputs(p).is_none()
            && ctx.ref_written_tag(p).is_some()
            && ctx.ref_attr_written(p, "numInputs").is_none()
        {
            // Past the most such a function takes it never fits: refused.
            let most = curve::LIVE_INPUTS_MOST;
            if k > most {
                return Err(crate::error::Error::Unsupported(format!(
                    "an evaluation giving {k} inputs to a function whose numInputs a value gives: it takes at most {most}"
                )));
            }
            if ctx.referent_attr_reads_an_input(p, "numInputs") {
                let message = format!(
                    "This `<evaluate>` gives the function {k} input{}, and how many it takes is read from what a reader enters: while that isn't {k}, it is a blank.",
                    if k == 1 { "" } else { "s" }
                );
                ctx.info_at_attribute(None, "doenet-w0249", &message, &[]);
            }
            Some(ctx.with_prop(p, "numInputs")?)
        } else {
            None
        };
        if k > u8::MAX as usize - 8 {
            return Err(crate::error::Error::Unsupported(
                "an <evaluate> of more than 200 inputs".into(),
            ));
        }
        // A function a conditional or a select chooses, or one in a group
        // of one: that one, by its own variables and domain (CHOICES-1.8).
        let (p, chosen) = ctx.function_chosen(p)?;
        // While the conditional shows no case there is no function: a blank.
        let shown = chosen.and_then(|_| ctx.may_show_none(p));
        let ty = match ctx.reference_type(p)? {
            Some(ty) => Some(ty),
            // One in an iteration, by its index (`$r[2].f`), too.
            None => chosen.or_else(|| ctx.ref_elem_type(p)),
        };
        let target = ty.and_then(|ty| ty.def().constrain_target);
        let reference = |ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, name| {
            Ok::<Port, crate::error::Error>(
                wiring.hidden(Source::reference(ctx.with_prop(p, name)?)),
            )
        };
        let constant = |wiring: &mut ElemWiring, v: f64| wiring.hidden_wire(Wire::constant(v));
        // What the function is: its expression, what a numeric evaluation
        // of one variable reads as its one piece, its variable and all its
        // variables, its domain, whether it is symbolic and what a symbolic
        // evaluation does after substituting, and the port whose type
        // decides which an evaluation is; of a math, its expression in `x`
        // on the whole line, symbolic when the math is.
        let (expr, f) = match (ty, target) {
            (
                Some(ty),
                Some(ConstrainTarget::Graph {
                    expr,
                    function: true,
                    flipped: crate::components::Flipped::No,
                }),
            ) => {
                let mut fp = Vec::new();
                for name in FUNCTION_PROPS {
                    fp.push(reference(ctx, &mut wiring, name)?);
                }
                let expr_port = reference(ctx, &mut wiring, expr)?;
                let optional = |ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, name| {
                    has_prop(ty, name)
                        .then(|| reference(ctx, wiring, name))
                        .transpose()
                };
                let eval_expr = optional(ctx, &mut wiring, "evalExpr")?.unwrap_or(expr_port);
                let variables = optional(ctx, &mut wiring, "variablesExpr")?.unwrap_or(fp[0]);
                let domains = optional(ctx, &mut wiring, "domainsExpr")?;
                let post = optional(ctx, &mut wiring, "substitutePost")?;
                let symbolic = optional(ctx, &mut wiring, "symbolic")?;
                let kind = if attrs.forceNumeric {
                    optional(ctx, &mut wiring, "multiExpr")?
                } else {
                    optional(ctx, &mut wiring, "symbolicExpr")?
                };
                (
                    expr,
                    Of {
                        expr: expr_port,
                        eval_expr,
                        variable: fp[0],
                        variables,
                        domain: Some([fp[1], fp[2], fp[3], fp[4]]),
                        domains,
                        symbolic,
                        post,
                        kind,
                    },
                )
            }
            // inputs-ode group
            // A math prop (`$ode.numericalSolution`, ADR 0118): itself,
            // an expression in `x`.
            _ if ctx.with_prop(p, "expr").is_err() && ctx.ref_kind(p) == Some(ValueKind::Math) => {
                let expr_port = wiring.hidden(Source::reference(p));
                let x = wiring.hidden(ctx.symbol("x"));
                (
                    "",
                    Of {
                        expr: expr_port,
                        eval_expr: expr_port,
                        variable: x,
                        variables: x,
                        domain: None,
                        domains: None,
                        symbolic: None,
                        post: None,
                        kind: (!attrs.forceNumeric).then_some(expr_port),
                    },
                )
            }
            _ => {
                let expr_port = reference(ctx, &mut wiring, "expr")?;
                // A piecewise function evaluates numerically its pieces
                // (`evalExpr`), which its formula can't write when one is
                // interpolated.
                let eval_expr = match ty.filter(|&ty| has_prop(ty, "evalExpr")) {
                    Some(_) => reference(ctx, &mut wiring, "evalExpr")?,
                    None => expr_port,
                };
                // Its own variable and domain where it has them (a
                // piecewise function's: its first piece's variable), else
                // `x` on the whole line.
                let own = ty.filter(|&ty| has_prop(ty, "variable") && has_prop(ty, "domainMin"));
                let (x, domain) = match own {
                    Some(_) => {
                        let mut fp = Vec::new();
                        for name in FUNCTION_PROPS {
                            fp.push(reference(ctx, &mut wiring, name)?);
                        }
                        (fp[0], Some([fp[1], fp[2], fp[3], fp[4]]))
                    }
                    None => (wiring.hidden(ctx.symbol("x")), None),
                };
                (
                    "expr",
                    Of {
                        expr: expr_port,
                        eval_expr,
                        variable: x,
                        variables: x,
                        domain,
                        domains: None,
                        symbolic: None,
                        post: None,
                        // A type evaluated numerically (a piecewise function) is
                        // a number at its input, unless forced symbolic.
                        kind: (!attrs.forceNumeric
                            && !ty.is_some_and(|ty| ty.def().flags.evaluated_numerically))
                        .then_some(expr_port),
                    },
                )
            }
        };
        // While a conditional given shows nothing there is an input fewer
        // than the function takes: a blank, as of a function that is one.
        let mut f = f;
        // Whether the function's conditional shows one: 2, else 1.
        let mut shows_one = None;
        if miscounted || shown.is_some() || !count.at_times.is_empty() || live_takes.is_some() {
            let blank = wiring.hidden(match ctx.entry_math(&ListEntry::Text(0, String::new())) {
                Some(id) => Source::sym_expr(id, Post::None),
                None => Source::constant(crate::program::MISSING),
            });
            if miscounted {
                (f.expr, f.eval_expr) = (blank, blank);
            }
            if let Some(takes) = live_takes {
                let takes = wiring.hidden(Source::reference(takes));
                let given = wiring.hidden(Source::computed_k(OpSpec::Eq, takes, k as f64));
                let pick = wiring.hidden(Source::computed_k(OpSpec::Add, given, 1.0));
                for expr in [&mut f.expr, &mut f.eval_expr] {
                    let op = OpSpec::Vec(crate::program::VecOp::Choose { n: 2 });
                    *expr = wiring.hidden(Source::computed(op, vec![pick, blank, *expr]));
                }
            }
            for c in count.at_times.iter().map(|(c, _)| c).chain(&shown) {
                let case = wiring.hidden(Source::reference(ctx.with_prop(*c, "choice")?));
                let one = constant(&mut wiring, 1.0);
                let any = wiring.hidden(Source::computed(OpSpec::Min, vec![case, one]));
                let pick = wiring.hidden(Source::computed_k(OpSpec::Add, any, 1.0));
                if shown == Some(*c) {
                    shows_one = Some(pick);
                }
                for expr in [&mut f.expr, &mut f.eval_expr] {
                    let op = OpSpec::Vec(crate::program::VecOp::Choose { n: 2 });
                    *expr = wiring.hidden(Source::computed(op, vec![pick, blank, *expr]));
                }
            }
        }
        let function = match expr {
            "" => Wire::from(Source::reference(p)),
            expr => Wire::from(Source::reference(ctx.with_prop(p, expr)?)),
        };
        let whole = |wiring: &mut ElemWiring| curve::whole_line().map(|w| wiring.hidden_wire(w));
        let numeric = |wiring: &mut ElemWiring| {
            let number = wiring.hidden(Source::computed(
                OpSpec::Sym(SymKind::Evaluate),
                vec![at.input],
            ));
            match f.domain {
                Some(domain) => {
                    let mut inputs = vec![number];
                    inputs.extend(curve::one_piece(wiring, f.eval_expr, f.variable, domain));
                    wiring.hidden(Source::computed(OpSpec::Sym(SymKind::EvalFunction), inputs))
                }
                None => wiring.hidden(Source::computed(
                    OpSpec::Sym(SymKind::EvalAt),
                    vec![f.eval_expr, number],
                )),
            }
        };
        let at_inputs = |wiring: &mut ElemWiring, mode: Option<f64>| {
            let mode = match (mode, f.symbolic) {
                (None, Some(symbolic)) => symbolic,
                (mode, _) => constant(wiring, mode.unwrap_or(1.0)),
            };
            // Its own `simplify` or `expand` when written (ADR 0104),
            // else the function's.
            let own = curve::post_code(attrs.simplify.as_deref(), attrs.expand, false);
            let post = match f.post {
                _ if own != 0.0 => constant(wiring, own),
                Some(post) => post,
                None => constant(wiring, 1.0),
            };
            let domain = f.domain.unwrap_or_else(|| whole(wiring));
            let domains = f
                .domains
                .unwrap_or_else(|| wiring.hidden_wire(Wire::absent()));
            let mut inputs = vec![mode, post];
            inputs.extend(domain);
            inputs.extend([domains, f.expr, f.variables, f.eval_expr]);
            inputs.extend(&rest);
            wiring.hidden(Source::computed(
                OpSpec::Sym(SymKind::SubstituteFunction {
                    k: k as u8,
                    lists: count.lists,
                }),
                inputs,
            ))
        };
        let expr = match f.kind {
            _ if attrs.forceSymbolic && !attrs.forceNumeric => {
                Wire::own(at_inputs(&mut wiring, Some(1.0)))
            }
            Some(kind) => {
                let mode = attrs.forceNumeric.then_some(0.0);
                let symbolic = at_inputs(&mut wiring, mode);
                let none = wiring.hidden_wire(Wire::absent());
                Source::held_by(kind, symbolic, none).into()
            }
            None => Wire::absent(),
        };
        // A type evaluated numerically (a piecewise function) has no
        // formula: the blank, as the current core's.
        let formula = if !ctx.reads_prop("formula") {
            Wire::absent()
        } else if ty.is_some_and(|ty| ty.def().flags.evaluated_numerically) {
            Wire::missing()
        } else {
            Wire::own(at_inputs(&mut wiring, Some(1.0)))
        };
        let numeric = numeric(&mut wiring);
        // Of no function a number is missing too, not NaN (#5205).
        let numeric = match shows_one {
            Some(pick) => {
                let missing = wiring.hidden(Source::constant(crate::program::MISSING));
                let op = OpSpec::Vec(crate::program::VecOp::Choose { n: 2 });
                wiring.hidden(Source::computed(op, vec![pick, missing, numeric]))
            }
            None => numeric,
        };
        // Of one input; of several, its expression within its domains, and
        // one with no formula its expression, the blank.
        let applied = if k == 1 {
            let symbolic = f.symbolic.unwrap_or_else(|| constant(&mut wiring, 1.0));
            let domain = f.domain.unwrap_or_else(|| whole(&mut wiring));
            let mut inputs = vec![at.expr, symbolic, at.input];
            inputs.extend(curve::one_piece(
                &mut wiring,
                f.eval_expr,
                f.variable,
                domain,
            ));
            Wire::computed(OpSpec::Sym(SymKind::Applied), inputs)
        } else if let Some(domains) = f.domains.filter(|_| rest.len() == k) {
            let mut inputs = vec![at.expr, domains];
            inputs.extend(&rest);
            Wire::computed(OpSpec::Sym(SymKind::Within { k: k as u8 }), inputs)
        } else {
            Wire::own(at.expr)
        };
        wiring.set_planned(Planned {
            function,
            input,
            expr,
            formula,
            applied,
            value: Source::value_of(at.expr, numeric).into(),
        });
        Ok(wiring)
    }

    /// `text` split at its commas outside any bracket pair, each piece
    /// trimmed, the empty ones left out.
    fn split_top_commas(text: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut depth = 0i32;
        let mut piece = String::new();
        for c in text.chars() {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                ',' if depth == 0 => {
                    out.push(std::mem::take(&mut piece));
                    continue;
                }
                _ => {}
            }
            piece.push(c);
        }
        out.push(piece);
        out.into_iter()
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect()
    }

    /// What an `<evaluate>` reads of what it evaluates, each a hidden
    /// port: its expression, what a numeric evaluation of one variable
    /// reads as its one piece, its first variable and all of them (one
    /// math cell), its domain (none for the whole line), whether it is
    /// symbolic (none: it is), what a symbolic evaluation does after
    /// substituting (none: simplify), and the port whose type decides
    /// which an evaluation is (none: numeric).
    struct Of {
        expr: Port,
        eval_expr: Port,
        variable: Port,
        variables: Port,
        domain: Option<[Port; 4]>,
        domains: Option<Port>,
        symbolic: Option<Port>,
        post: Option<Port>,
        kind: Option<Port>,
    }
}

/// `response`: one response an answer submits.
pub mod response {
    use super::*;

    component! {
        /// One response of an answer whose awards reference an input:
        /// `response` aliases the input's live expression, `submitted` is the
        /// essential copy a submit takes, and `value` evaluates it. A `$mi`
        /// inside a `<when>` resolves here, so credit changes only on submit.
        /// `creditAchieved` is its input's own credit when its answer colors
        /// inputs separately (`colorInputsSeparately`, ADR 0077): the best
        /// credit the awards reading it earn over the most they give, absent
        /// otherwise and when none reads it. Made by the builder.
        tags: ["response"],
        flags: [internal, owned],
        renders: Never,
        roles: [Response],
        submit: Copies(response, submitted, responseEntries, submittedEntries),
        default_prop: value,
        // A list of texts marked isResponse (#3668): its
        // entries, live and as submitted, one cell each; `response` and
        // `submitted` are then the entries joined. Of booleans: the same,
        // in `responseFlags` and `submittedFlags`. Empty otherwise.
        sequence: [responseEntries, submittedEntries, responseFlags, submittedFlags]
            quiet [responseEntries, submittedEntries, responseFlags, submittedFlags]
            written [submittedEntries, submittedFlags],
        props {
            response: by_planner { read_by_action },
            // A submit writes it (its answer's `submitAnswer`).
            submitted: by_planner { written_by_action, infinite, expr_of: submitted },
            value: by_planner { expr_of: submitted },
            // A score: what a renderer colors its input by.
            creditAchieved: by_planner { score },
            // A fraction input's denominator's, where an award reads one of
            // its boxes: `creditAchieved` is its numerator's then (#5821).
            denominatorCredit: by_planner { score, private },
            // Of a value the answer records, no input's: the type a host
            // is told it is, and the name of the component it is the value
            // of, a space between.
            recorded: by_planner { text, private, read_by_action },
        }
        actions { submit: submit }
        owner: Answer,
    }

    /// `submit`, which its answer's submit calls: copies the live response
    /// into the submitted cell, and its entries, if it has any, entry by
    /// entry.
    fn submit(view: &crate::document::ActionView<'_>, _args: &[f64]) -> Vec<crate::tick::Request> {
        let at = Props::AT;
        let mut requests = vec![view.request(at.submitted, view.submitted_value(at.response))];
        requests.extend(view.copy_sequence(0, 1));
        requests.extend(view.copy_sequence(2, 3));
        requests
    }
}

pub(crate) mod clamp_number {
    use super::*;

    component! {
        /// `<clampNumber lowerValue="0" upperValue="1">x</clampNumber>`: its
        /// children held between the bounds. A request on `value` inverts
        /// through the bounds' projections to the unclamped number.
        tags: ["clampNumber"],
        flags: [copyable],
        value: Number,
        default_prop: value,
        props {
            unclamped: children,
            lowerValue: attr(0.0),
            upperValue: attr(1.0),
            atLeastLower: computed(OpSpec::Max, [unclamped, lowerValue]),
            value: computed(OpSpec::Min, [atLeastLower, upperValue]) { rendered },
            // Its value as a math, read by its math shape's props, as the
            // current core's (a math there, #2866).
            asMath: computed(OpSpec::Sym(crate::program::SymKind::NumberAsMath { writes: false, symbolic: false }), [value]) { private },
            // Attributes read back as the current core shows them (ADR 0124).
            format: echo_choice(&["text", "latex"]),
            simplify: echo_choice(crate::components::values::math::SIMPLIFY),
            expand: echo("false"),
            renderMode: echo_choice(&["inline", "display"]),
            createVectors: echo("false"),
            createIntervals: echo("false"),
            splitSymbols: echo("true"),
            parseScientificNotation: echo("false"),
            // How its value shows (ADR 0058), as a `<math>`'s.
            displayDigits: display,
            displayDecimals: display,
            displaySmallAsZero: display,
            padZeros: display,
            avoidScientificNotation: display,
            displayBlanks: echo("true"),
            // Whether its value is compared in any order, as a `<math>`'s: as
            // written, else a sole reference child's (ADR 0104).
            unordered: display,
            positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
            ..anchor
        }
        attributes {
            // How its value is typeset, as a `<math>`'s.
            renderMode: ChoiceOrRef(&["inline", "display"]),
            unordered: Flag(false),
            // How its text is read, as a `<math>`'s (ADR 0104):
            // `parseScientificNotation` reads `1E3` as one number. The
            // others change no number (a symbol in it is NaN however it
            // is read): accepted and read back, as the current core's
            // (#2866). `format="latex"` reads its text as LaTeX.
            format: Text,
            parseScientificNotation: Bool(false),
            splitSymbols: Bool(true),
            simplify: Text,
            expand: OnOrRef,
            createVectors: On,
            createIntervals: On,
        }
        refuses: impossible,
        children: Value,
        planner: Props,
    }

    /// The error of a `<clampNumber>` whose bounds, as the DoenetML shows
    /// them, are the wrong way round (clampNumber.impossible). Bounds read
    /// from elsewhere, or an extend's, are its props' to decide.
    pub(super) fn impossible(
        d: &crate::dast::Dast,
        node: crate::dast::NodeId,
    ) -> Option<crate::error::Error> {
        empty_range(d, node, "clampNumber")
    }

    /// The error of a clamp `tag` at `node` whose written bounds hold no
    /// value: the lower above the upper.
    pub(crate) fn empty_range(
        d: &crate::dast::Dast,
        node: crate::dast::NodeId,
        tag: &'static str,
    ) -> Option<crate::error::Error> {
        let (lower, upper) = written_bounds(d, node)?;
        (lower > upper).then(|| crate::error::Error::ClampEmptyRange {
            tag,
            lower: crate::program::texts::js_number_text(lower),
            upper: crate::program::texts::js_number_text(upper),
        })
    }

    /// The error of a wrap `tag` at `node` whose written bounds leave no
    /// period: the lower not below the upper.
    pub(crate) fn no_period(
        d: &crate::dast::Dast,
        node: crate::dast::NodeId,
        tag: &'static str,
    ) -> Option<crate::error::Error> {
        let (lower, upper) = written_bounds(d, node)?;
        (lower >= upper).then(|| crate::error::Error::WrapEmptyRange {
            tag,
            lower: crate::program::texts::js_number_text(lower),
            upper: crate::program::texts::js_number_text(upper),
        })
    }

    /// The `lowerValue` and `upperValue` element `node` shows, each written
    /// as a number, or not written, its default (0 and 1); none where one
    /// is read from elsewhere, or is an extend's or a copy's.
    fn written_bounds(d: &crate::dast::Dast, node: crate::dast::NodeId) -> Option<(f64, f64)> {
        if ["extend", "copy"]
            .iter()
            .any(|a| d.attr_peek(node, a).is_some())
        {
            return None;
        }
        let bound = |name: &str, default: f64| match d.attr_peek(node, name) {
            None => Some(default),
            Some(a) => {
                let mut text = String::new();
                for &n in d.attr_children(a) {
                    if d.kind(n) != crate::dast::NodeKind::Text {
                        return None;
                    }
                    text.push_str(d.str(n));
                }
                text.trim().parse::<f64>().ok().filter(|v| v.is_finite())
            }
        };
        Some((bound("lowerValue", 0.0)?, bound("upperValue", 1.0)?))
    }
}

/// Most entries a tuple holds.
pub use crate::limits::MAX_TUPLE;

/// `tuple`: a tuple of numbers, up to [`MAX_TUPLE`] entries.
pub mod tuple {
    use super::*;
    use crate::compile::api::{ElemWiring, Source, Wire};
    use crate::components::ComponentType;

    component! {
        /// A tuple of numbers: a `<math>` that is `(a, b, c)` with three or
        /// more entries (two make a point), and the iterates of a
        /// `<functionIterates>`. `n` is how many entries it has; `x1`, ... the
        /// entries, unused ones NaN. `coords` combines the entries, so `$t[2]`
        /// is `x2`. Its `value`, what a reference to it reads, is its `n`
        /// entries: the one number of a tuple of one, else the tuple of
        /// them (#3417), as the current core's iterates are.
        tags: ["tuple"],
        flags: [copyable, internal, owned],
        roles: [Item],
        text: Held(value),
        default_prop: value,
        props {
            n: by_planner { rendered },
            x1: by_planner { rendered },
            x2: by_planner { rendered },
            x3: by_planner { rendered },
            x4: by_planner { rendered },
            x5: by_planner { rendered },
            x6: by_planner { rendered },
            x7: by_planner { rendered },
            x8: by_planner { rendered },
            value: by_planner { rendered },
        }
        combined_props {
            coords: [x1, x2, x3, x4, x5, x6, x7, x8],
        }
    }

    // `n`, one entry for each of the `MAX_TUPLE` a tuple holds, and its
    // value.
    const _: () = assert!(
        PROPS_LEN == 2 + MAX_TUPLE,
        "a tuple holds MAX_TUPLE entries"
    );

    /// A tuple's props: its entry count, its entries, and NaN in the
    /// entries past them.
    pub(crate) fn props_of(entries: Vec<Source>) -> Vec<Source> {
        wiring_of(entries).finish().0
    }

    /// A tuple's props whose `entries` and `value` read the hidden ports
    /// of `wiring`: an iterate that is an evaluation.
    pub(crate) fn props_with(
        wiring: ElemWiring,
        entries: Vec<Source>,
        value: Source,
    ) -> Vec<Source> {
        wire(wiring, entries, value.into()).finish().0
    }

    /// A tuple's wiring (`props_of`).
    fn wiring_of(entries: Vec<Source>) -> ElemWiring {
        let k = entries.len();
        let at = Props::PORTS;
        let xs = [at.x1, at.x2, at.x3, at.x4, at.x5, at.x6, at.x7, at.x8];
        let value = match k {
            0 => Wire::absent(),
            1 => Wire::computed(
                OpSpec::Sym(SymKind::NumberAsMath {
                    writes: false,
                    symbolic: false,
                }),
                vec![xs[0]],
            ),
            _ => Wire::computed(
                OpSpec::Sym(SymKind::Tuple {
                    n: crate::limits::byte(k),
                    kinds: 0,
                }),
                xs[..k].to_vec(),
            ),
        };
        wire(ElemWiring::of(ComponentType::Tuple), entries, value)
    }

    /// `wiring` with a tuple's props planned.
    fn wire(mut wiring: ElemWiring, entries: Vec<Source>, value: Wire) -> ElemWiring {
        debug_assert!(entries.len() <= MAX_TUPLE, "checked against MAX_TUPLE");
        let n = Wire::constant(entries.len() as f64);
        let mut entries = entries
            .into_iter()
            .map(Wire::from)
            .chain(std::iter::repeat_with(Wire::absent));
        let mut next = || entries.next().expect("an endless supply");
        wiring.set_planned(Planned {
            n,
            x1: next(),
            x2: next(),
            x3: next(),
            x4: next(),
            x5: next(),
            x6: next(),
            x7: next(),
            x8: next(),
            value,
        });
        wiring
    }
}

/// Whether bare text among booleans, as an entry or an item, is `true`. A
/// number or another word is neither true nor false (VALUES-1.4): an error
/// at the tag, and not true (#5734, #5763).
pub(crate) fn text_as_boolean(ctx: &mut PlanCtx<'_, '_>, text: &str) -> bool {
    let word = text.trim();
    let is = |b: &str| word.eq_ignore_ascii_case(b);
    if !is("true") && !is("false") {
        let number = word.parse::<f64>().is_ok();
        if number || word.chars().all(char::is_alphanumeric) {
            let what = if number { "a number, " } else { "" };
            let message = format!(
                "`{word}` is {what}not true or false: write `true` or `false`, or compare it"
            );
            ctx.type_mix(None, &message);
        }
    }
    is("true")
}
