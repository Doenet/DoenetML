//! `<updateValue>`: a button that sets another component's value.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::OrRef;
use crate::components::Role;
use crate::components::define::*;
use crate::components::values::list::Joined;
use crate::components::values::math::SIMPLIFY;
use crate::document::ActionView;
use crate::error::Result;
use crate::program::{Post, SymKind};
use crate::tick::Request;

component! {
    /// `<updateValue target="$a" newValue="$b"/>`: `target` aliases the
    /// target's value cell, so pressing it is a request on that cell for
    /// `newValue`'s current value; `targetExpr` the target's expression,
    /// which an expression is requested on when the target has one (a
    /// symbolic `<math>`). A button with its `<label>` as its
    /// text; hidden when something else presses it (`triggerWhen`,
    /// `triggerWith`, a click or focus on what it names, ADR 0042).
    tags: ["updateValue"],
    flags: [copyable, warns_when_dropped, worked],
    triggers { when: triggerWhen }
    props {
        // Pressing it, or its `<triggerSet>`, requests it (`trigger`).
        target: by_planner { written_by_action },
        newValue: by_planner { read_by_action },
        // Read by the core when a tick settles (ADR 0042).
        triggerWhen: by_planner { read_by_action },
        hide: by_planner { rendered },
        // The target's expression, where it has one (ADR 0043).
        targetExpr: by_planner { written_by_action },
        // Attributes read back as the current core shows them (ADR 0124).
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        labelIsName: echo("false"),
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        simplify: echo_choice(crate::components::values::math::SIMPLIFY),
        // Where it sits in a graph, as a text's (#4110).
        ..anchor
    }
    combined_props {
        anchor: [anchorX, anchorY],
    }
    attributes {
        target: Value,
        newValue: Content,
        r#type: Text,
        simplify: TextOrRef,
        triggerWhen: Content,
        triggerWith: After(Act),
        triggerWhenObjectsClicked: After(Click),
        triggerWhenObjectsFocused: After(Focus),
        hide: Flag(false),
    }
    actions { trigger: update, updateValue: update }
    children: None,
    planner: Plan(plan),
}

/// The error of an `<updateValue>` that can never act, for `why`: `reason`
/// and `args` fill the message of its code (#4120).
fn cannot_act(
    reason: &'static str,
    why: &str,
    args: Vec<(&'static str, String)>,
) -> crate::error::Error {
    crate::error::Error::ActionCannotAct {
        tag: ComponentType::UpdateValue.tag(),
        why: why.to_string(),
        reason,
        args,
    }
}

/// The error of a new value written with `found` coordinates, for a target
/// written with `expected`.
fn wrong_dimension(found: usize, expected: usize) -> crate::error::Error {
    let s = if found == 1 { "" } else { "s" };
    cannot_act(
        "dimension",
        &format!(
            "its newValue has {found} coordinate{s}, and its target, written with {expected}, can't change its dimension."
        ),
        vec![
            ("found", found.to_string()),
            ("expected", expected.to_string()),
        ],
    )
}

/// The size of literal math `text` read as a matrix input reads a value
/// (a tuple a column), where it reads.
fn literal_matrix_size(text: &str) -> Option<(u32, u32)> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let tree = super::literal_math(text, &crate::sym::ParseOpts::default()).ok()?;
    let mut engine = crate::sym::Engine::new();
    let h = engine.import(&tree);
    Some(engine.matrix_size(h))
}

/// The size of the matrix input `p` names, as written: its `numRows` and
/// `numColumns` where written as whole numbers, else its prefill's, else 1
/// by 1. None where any of them is not literal.
fn written_matrix_size(ctx: &PlanCtx<'_, '_>, p: RefId) -> Option<(u32, u32)> {
    let prefill = match ctx.ref_attr_written(p, "prefill")? {
        Some(text) => literal_matrix_size(&text)?,
        None => (1, 1),
    };
    let count = |name: &str, of_prefill: u32| match ctx.ref_attr_written(p, name)? {
        Some(text) => {
            let n: f64 = text.trim().parse().ok()?;
            (n.is_finite() && n >= 0.0).then(|| n.round() as u32)
        }
        None => Some(of_prefill),
    };
    Some((
        count("numRows", prefill.0)?,
        count("numColumns", prefill.1)?,
    ))
}

/// Its target and new value, read as a table's attributes are, and what
/// presses it.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut attrs = Attrs::of(ctx.record());
    // A target the DoenetML never shows (a `<conditionalContent>` whose
    // conditions are all `false` written, with no `<else>`) can never act
    // (#4120, ACTIONS-1.6).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && ctx.ref_never_shown(*p)
    {
        return Err(cannot_act(
            "neverShown",
            "its target is never shown, as its conditions are false as written.",
            vec![],
        ));
    }
    // A target a value can hide: an info at load, there for good, since
    // the click while it is hidden changes nothing (#5179, ACTIONS-1.5).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && (ctx.ref_may_be_hidden(*p) || ctx.ref_may_show_no_case(*p))
    {
        let reference = ctx
            .attr_ref_written("target")
            .unwrap_or_else(|| ctx.ref_shown(*p));
        ctx.info_at_attribute(
            None,
            "doenet-i0060",
            &format!(
                "this <updateValue> does nothing while its target, `{reference}`, is not shown, which a value that can change decides"
            ),
            &[
                ("componentType", "updateValue".to_string()),
                ("reference", reference.clone()),
            ],
        );
    }
    // A `<matrixInput>` that keeps its size, given what a reader enters:
    // one of another size changes nothing, an info at load (#5179,
    // ACTIONS-1.4).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && ctx.ref_is_fixed_size_matrix(*p)
        && let Some(ChildValue::Reference(q)) = attrs.newValue.as_ref().map(|v| &v.value)
        && ctx.ref_prop_is_none(*q)
        && ctx.reference_type(*q).ok().flatten() == Some(ComponentType::MathInput)
    {
        let reference = ctx
            .attr_ref_written("target")
            .unwrap_or_else(|| ctx.ref_shown(*p));
        ctx.info_at_attribute(
            None,
            "doenet-w0223",
            &format!(
                "this <updateValue> may change nothing: its target, `{reference}`, keeps its size, and what a reader enters in its newValue may be of another"
            ),
            &[],
        );
    }
    // An entry past the end of a list written in it, which a click may
    // grow: an info at load, as nothing changes until it is there (#5179,
    // DIAGNOSTICS-2.9).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && let Some((k, count)) = ctx.ref_entry_past_end(*p)
    {
        let reference = ctx
            .attr_ref_written("target")
            .unwrap_or_else(|| ctx.ref_shown(*p));
        let s = if count == 1 { "y" } else { "ies" };
        ctx.info_at_attribute(
            None,
            "doenet-w0043",
            &format!(
                "this <updateValue> changes nothing until its target, `{reference}`, is there: the list has {count} entr{s} at load, and only a change to it adds entry {k}"
            ),
            &[
                ("source", "updateValue".to_string()),
                ("reference", reference.clone()),
            ],
        );
    }
    // A wrapper of one (a group, a pick, a case) as a target is its
    // component (ACTIONS-1.6, LISTS-2.4), and a choice of lists written
    // whole the list it shows (ACTIONS-1.4, CHOICES-1.8).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &mut attrs.target {
        *p = ctx.through_one(*p).unwrap_or(*p);
        *p = ctx.one_pick_whole(*p).unwrap_or(*p);
    }
    // A `<latex>` takes a text (latex.change, #5506).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &mut attrs.target
        && let Some(q) = crate::components::containers::layout::text_of_latex(ctx, *p)
    {
        *p = q;
    }
    // Its `hidden` is set through its own `hide`, as the current core
    // sets it (INTERACTION-1.2, #4771): what an ancestor hides stays
    // hidden.
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &mut attrs.target
        && ctx.ref_prop_name(*p).is_some_and(|n| n == "hidden")
        && let Some(q) = ctx.ref_of_elem(*p).and_then(|e| ctx.ref_prop(e, "hide"))
    {
        *p = q;
    }
    // A wrapper of several names no one component to change (#4120,
    // ACTIONS-1.6).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && let Some((target, one)) = ctx.names_several(*p)
    {
        let shown = match &one {
            Some(one) => format!("`{one}`"),
            None => "the name of one of them".to_string(),
        };
        let mut args = vec![("target", target.clone())];
        args.push((
            "hasSuggestion",
            if one.is_some() { "true" } else { "other" }.into(),
        ));
        args.extend(one.map(|one| ("suggestion", one)));
        return Err(cannot_act(
            "several",
            &format!(
                "its target `{target}` holds several components, and an action changes one. Write the one to change, as {shown}."
            ),
            args,
        ));
    }
    // A matrix input bound to a vector or a matrix keeps their size: a
    // target that sets it can never act (matrixInput.bound-fixed-size,
    // #5249, ACTIONS-1.4).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && ctx
            .ref_prop_name(*p)
            .is_some_and(|n| matches!(&*n, "numRows" | "numColumns" | "matrixSize"))
        && let Some(tag) = ctx.ref_matrix_input_fixed_bound(*p)
    {
        let target = ctx
            .attr_ref_written("target")
            .unwrap_or_else(|| ctx.ref_shown(*p));
        return Err(cannot_act(
            "boundSize",
            &format!(
                "`{target}` is the size of the <{tag}> its matrix input is bound to, which can't change."
            ),
            vec![("target", target), ("targetType", tag.to_string())],
        ));
    }
    // A matrix input that keeps its size (`showSizeControls="false"`) takes
    // no matrix of another written as the newValue (#4939, ACTIONS-1.4).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && ctx.ref_prop_name(*p).is_none()
        && ctx.ref_is_fixed_size_matrix(*p)
        && let Some(ChildValue::Text { text, .. }) = attrs.newValue.as_ref().map(|v| &v.value)
        && let Some(found) = literal_matrix_size(text)
        && let Some(expected) = written_matrix_size(ctx, *p)
        && found != expected
    {
        let target = ctx
            .attr_ref_written("target")
            .unwrap_or_else(|| ctx.ref_shown(*p));
        let by = |(r, c): (u32, u32)| format!("{r} by {c}");
        return Err(cannot_act(
            "matrixSize",
            &format!(
                "its newValue is a {} matrix, and `{target}` keeps its size, {}, as its showSizeControls is false.",
                by(found),
                by(expected)
            ),
            vec![
                ("target", target),
                ("found", by(found)),
                ("expected", by(expected)),
            ],
        ));
    }
    let mut wiring = ElemWiring::of(ComponentType::UpdateValue);
    let pressed_otherwise = super::in_trigger_set(ctx)
        || attrs.triggerWhen.is_some()
        || attrs.triggerWith
        || attrs.triggerWhenObjectsClicked
        || attrs.triggerWhenObjectsFocused;
    let when = super::trigger_when(ctx, attrs.triggerWhen, &mut wiring)?;
    // No target: it can never act (#4120, ACTIONS-1.6).
    if attrs.target.is_none() {
        return Err(cannot_act(
            "noTarget",
            "it has no target. Write the value it changes as its target.",
            vec![],
        ));
    }
    // A choice input is written by the texts it names, those chosen
    // (choiceInput.write, #3695).
    let mut choices_of = None;
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target {
        let p = *p;
        choices_of = Some((p, false));
        if let Some(written) = ctx.choices_written(p) {
            choices_of = Some((written.input, written.several));
            attrs.target = Some(written.texts);
        }
    }
    // A list target is set as a whole (ACTIONS-1.4): through its entries, or,
    // over a value (its own pieces, a list input's), through that value,
    // any count.
    // A list a `<sort>` or a `<shuffle>` computes takes no write whole
    // (ACTIONS-1.4): it can never act (#4120).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && let Ok(Some(ty)) = ctx.reference_type(*p)
        && ty.def().flags.takes_no_whole_write
    {
        return Err(cannot_act(
            "ordered",
            &format!(
                "a <{}>'s values take no change as a whole; change what it orders instead.",
                ty.tag()
            ),
            vec![("targetType", ty.tag().to_string())],
        ));
    }
    // Nor does what a `<collect>` gathers: each is changed where it is
    // written, or as an entry (ACTIONS-1.4, #4108).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && let Ok(Some(ty)) = ctx.reference_type(*p)
        && ty.gathers_components()
    {
        return Err(cannot_act(
            "collected",
            &format!(
                "what a <{}> gathers takes no change as a whole; change one of them, as `{}[1]`.",
                ty.tag(),
                ctx.ref_written(*p)
            ),
            vec![
                ("targetType", ty.tag().to_string()),
                ("target", ctx.ref_written(*p)),
            ],
        ));
    }
    let list_target = match &attrs.target {
        Some(source @ Source::Flow(Flow::Alias(Arg::Ref(p, _)))) if over_value(ctx, *p) => ctx
            .operand_expr(source)
            .map(|id| Wire::from(Source::Flow(Flow::MathHandle(id, Post::None)))),
        // A point's coordinates as a list (`$P.xs`) take a new value as
        // the point does, below (#2989).
        Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) if !ctx.ref_list_parts(*p) => {
            match ctx.reference_entries(*p) {
                // A list, so a write takes all of the new value or none of
                // it (ACTIONS-1.4, #4106).
                Some(entries) => Some(crate::components::values::list::entries_op(
                    ctx,
                    &mut wiring,
                    &entries,
                    true,
                )?),
                None => None,
            }
        }
        _ => None,
    };
    if let Some(target_expr) = list_target {
        let whole = matches!(
            &attrs.target,
            Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) if over_value(ctx, *p)
        );
        // Entries from elsewhere take as many values as they are, and a
        // list of its own at most a `maxNumber` written: a count the
        // DoenetML fixes at another can never act (ACTIONS-1.4, #4112).
        if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
            && let Some(given) = fixed_count(ctx, attrs.newValue.as_ref())?
        {
            let list = ctx.ref_written(*p);
            // One over a value whose items read others takes as many too.
            let items = ctx.ref_written_items(*p).filter(|_| whole);
            let why = if whole && items.is_none() {
                (ctx.ref_written_text(*p, "maxNumber"))
                    .and_then(|max| max.trim().parse::<f64>().ok())
                    .filter(|&max| given as f64 > max.max(0.0).floor())
                    .map(|max| {
                        (
                            "maxNumber",
                            max.max(0.0).floor() as usize,
                            format!("the `maxNumber` of `{list}` is {max}"),
                        )
                    })
            } else {
                items
                    .or_else(|| ctx.reference_entries(*p).map(|entries| entries.len()))
                    .filter(|&takes| takes != given)
                    .map(|takes| {
                        let mut why =
                            format!("`{list}` takes {takes}, one for each it reads from elsewhere");
                        let refs = ctx.ref_written_refs(*p);
                        if !refs.is_empty() {
                            let refs: Vec<String> = refs.iter().map(|r| format!("`{r}`")).collect();
                            why.push_str(&format!(" ({})", refs.join(", ")));
                        }
                        if given > takes {
                            why.push_str(". To add entries, write a list of its own in it, `<list name=\"more\"/>`, and set that one");
                        }
                        let reason = if given > takes {
                            "tooManyEntries"
                        } else {
                            "tooFewEntries"
                        };
                        (reason, takes, why)
                    })
            };
            if let Some((reason, takes, why)) = why {
                return Err(cannot_act(
                    reason,
                    &format!(
                        "its newValue has {given} {}, and {why}.",
                        if given == 1 { "entry" } else { "entries" }
                    ),
                    vec![
                        ("target", list),
                        ("found", given.to_string()),
                        ("expected", takes.to_string()),
                    ],
                ));
            }
        }
        // A list of numbers takes no blank, and nothing that is no number
        // (ACTIONS-1.3, #5688).
        if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
            && ctx.reference_type(*p)?.is_some_and(|ty| {
                ty == ComponentType::OverValueNumberList
                    || ty.list_entry() == Some(crate::components::EntryKind::Number)
            })
            && let Some((k, text)) = attrs.newValue.as_ref().and_then(entry_no_number)
        {
            let list = ctx.ref_written(*p);
            let what = match is_blank_tuple(&text) || text.is_empty() {
                true => "a blank".to_string(),
                false => format!("`{text}`, which is no number"),
            };
            return Err(cannot_act(
                "entryNumber",
                &format!(
                    "entry {k} of its newValue is {what}, and `{list}` holds numbers alone. Write a number."
                ),
                vec![("target", list), ("entry", k.to_string())],
            ));
        }
        // A count a value decides, given to a list that takes a count the
        // DoenetML fixes (its entries from elsewhere) or at most a
        // `maxNumber` written: an info at load, there for good, as a click
        // with another count changes nothing (#5179, ACTIONS-1.4).
        if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
            && let Some(v) = attrs.newValue.as_ref()
            && fixed_count(ctx, Some(v))?.is_none()
            && count_may_change(ctx, v)?
        {
            let list = ctx.ref_written(*p);
            let items = ctx.ref_written_items(*p).filter(|_| whole);
            let why = if whole && items.is_none() {
                (ctx.ref_written_text(*p, "maxNumber"))
                    .and_then(|max| max.trim().parse::<f64>().ok())
                    .map(|max| {
                        format!(
                            "the `maxNumber` of `{list}` is {max}, and a value that can change decides how many entries its newValue has"
                        )
                    })
            } else {
                items
                    .or_else(|| ctx.reference_entries(*p).map(|entries| entries.len()))
                    .map(|takes| {
                        format!(
                            "`{list}` takes {takes} entries, one for each it reads from elsewhere, and a value that can change decides how many its newValue has"
                        )
                    })
            };
            if let Some(why) = why {
                ctx.info_at_attribute(
                    None,
                    "doenet-w0223",
                    &format!("this <updateValue> may change nothing: {why}"),
                    &[("target", list)],
                );
            }
        }
        // An entry from elsewhere keeps its dimension: a new value whose
        // entry has another, both as the DoenetML writes them, can never
        // act, and the first such entry is named (ACTIONS-1.4,
        // INTERACTION-1.6, #4120).
        // So does a point or a vector a list over a value reads, one written
        // in it or a reference (#2989); its own text is its own.
        let written = match &attrs.target {
            Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) if whole => {
                ctx.list_written_dims(*p, false)
            }
            Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) => {
                ctx.reference_entries(*p).and_then(|entries| {
                    ctx.list_written_dims(*p, true)
                        .filter(|written| written.len() == entries.len())
                })
            }
            _ => None,
        };
        if let Some(written) = written.as_ref()
            && let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
            && let Some(given) = entry_dims(ctx, attrs.newValue.as_ref())?
            && given.len() == written.len()
        {
            for (k, (&dims, &found)) in written.iter().zip(&given).enumerate() {
                if let Some(found) = found
                    && let Some(dims) = dims
                    && found != dims
                {
                    let k = k + 1;
                    let s = |n: usize| if n == 1 { "" } else { "s" };
                    return Err(cannot_act(
                        "entryDimension",
                        &format!(
                            "the entries of its target `{}` come from elsewhere, and each keeps its own dimension: entry {k} has {dims} coordinate{}, and the new value's entry {k} has {found}, which can't change it.",
                            ctx.ref_written(*p),
                            s(dims)
                        ),
                        vec![
                            ("target", ctx.ref_written(*p)),
                            ("entry", k.to_string()),
                            ("found", found.to_string()),
                            ("expected", dims.to_string()),
                        ],
                    ));
                }
            }
        }
        // Where a value decides every entry's dimension and the new value
        // writes them, or a reader's entries are the new value of entries
        // the DoenetML decides, a click may change nothing: an info at
        // load naming the first entry, there for good (#5179,
        // INTERACTION-1.6).
        if let Some(written) = written.as_ref()
            && let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        {
            let p = *p;
            // An entry the DoenetML gives no dimension takes a reader's,
            // refused at load where it has another than the new value's
            // (and the entries the DoenetML decides agree, or the error
            // above is given): the first such entry.
            let given = entry_dims(ctx, attrs.newValue.as_ref())?;
            let entries = ctx.reference_entries(p);
            let by_values = match (given, entries) {
                (Some(given), Some(entries))
                    if given.len() == written.len() && entries.len() == written.len() =>
                {
                    written.iter().zip(&given).zip(&entries).position(|((w, g), e)| {
                        w.is_none()
                            && matches!(e, ListEntry::Ref(q)
                                if g.is_some_and(|g| ctx.ref_dims_at_load(*q).is_some_and(|now| now != g)))
                    })
                }
                _ => None,
            };
            let by_a_reader = !written.is_empty()
                && written.iter().all(Option::is_some)
                && match attrs.newValue.as_ref().map(|v| &v.value) {
                    Some(ChildValue::Reference(q)) => {
                        ctx.ref_prop_is_none(*q)
                            && ctx.reference_type(*q).ok().flatten()
                                == Some(ComponentType::MathInput)
                    }
                    _ => false,
                };
            let why = if let Some(k) = by_values {
                let k = k + 1;
                Some(format!(
                    "the entries of its target `{}` come from elsewhere, each keeping its own dimension, which what a reader enters decides: while entry {k}'s is another than its newValue's entry {k}'s, as it is at load, it changes nothing",
                    ctx.ref_written(p)
                ))
            } else if by_a_reader {
                Some(format!(
                    "the entries of its target `{}` come from elsewhere, each keeping its own dimension, and what a reader enters in its newValue decides the new entries': while entry 1's is another, it changes nothing",
                    ctx.ref_written(p)
                ))
            } else {
                None
            };
            if let Some(why) = why {
                ctx.info_at_attribute(
                    None,
                    "doenet-w0223",
                    &format!("this <updateValue> may change nothing: {why}"),
                    &[],
                );
            }
        }
        // An entry a reader enters may be no number, which a list of numbers
        // can't hold, and no part of the new value is set (#5179,
        // ACTIONS-1.4): an info at load, there for good.
        if attrs.r#type.is_none()
            && let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
            && holds_numbers(ctx, *p)
            && let Some(v) = attrs.newValue.as_ref()
            && let Some(input) = entered_entry(ctx, v)?
        {
            let (list, input) = (ctx.ref_written(*p), ctx.ref_written(input));
            ctx.info_at_attribute(
                None,
                "doenet-w0223",
                &format!(
                    "this <updateValue>, whose target is `{list}`, may change nothing: what a reader enters in `{input}` may be no number, which a list of numbers can't hold"
                ),
                &[],
            );
        }
        let new_value = list_new_value(ctx, &mut wiring, attrs.newValue, whole)?;
        wiring.set_planned(Planned {
            target: Wire::absent(),
            newValue: new_value,
            triggerWhen: when,
            hide: if pressed_otherwise {
                Wire::constant(1.0)
            } else {
                Wire::scalar(attrs.hide, GivenId::Attr(attr::hide, 0))
            },
            targetExpr: target_expr,
        });
        return Ok(wiring);
    }
    // The places chosen in a choice input, whole (`$ci.selectedIndices`),
    // take no change, as in the current core: read as how many there are, a
    // target that can't, with the warning at one.
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &mut attrs.target
        && ctx.ref_prop_name(*p).as_deref() == Some("selectedIndices")
        && let Some(q) = ctx.ref_of_elem(*p)
        && let Ok(q) = ctx.with_prop(q, "numSelectedIndices")
    {
        *p = q;
    }
    // A target that may hold an expression: that expression, as a bound
    // math input's (its math cell itself, which a request writes). A
    // point, two cells, only as the tuple of them (ADR 0089), which a
    // tuple writes coordinate by coordinate.
    // A point's coordinates as a list (`$P.xs`, #2989) take a new value
    // as the point does, coordinate by coordinate.
    let kind = match &attrs.target {
        Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) if ctx.ref_list_parts(*p) => {
            Some(ValueKind::Point)
        }
        Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) => ctx.entry_kind(&ListEntry::Ref(*p)),
        _ => None,
    };
    // An answer whose response's kind isn't known here, one of a select: a
    // number written where a math is held would be no expression.
    if kind.is_none()
        && let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && let Some(ty) = ctx.chosen_type(*p)
        && ty.def().machinery == Some(crate::components::Machinery::Answer)
    {
        return Err(crate::error::Error::Unsupported(format!(
            "an <updateValue> of `{}`, an answer named by the select it is in: name the answer, or an input in it",
            ctx.ref_written(*p)
        )));
    }
    // The coordinates as a list (`$P.xs`) take a list (ACTIONS-1.4,
    // #5419): its numbers apart by spaces (`3 4`) or commas (`3, 4`). One
    // tuple is one entry, no list of them: an error at load.
    let mut xs_list = None;
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && ctx.ref_list_parts(*p)
        && let Some(text) = attrs
            .newValue
            .as_ref()
            .and_then(|v| ctx.literal_text(&v.nodes))
    {
        if crate::compile::tuple_dims(&text).is_some() {
            return Err(cannot_act(
                "newValueTuple",
                &format!(
                    "its newValue `{}` is one tuple, and its target `{}` is a list of coordinates. Write the coordinates apart, as `5 6` or `5, 6`.",
                    text.trim(),
                    ctx.ref_written(*p)
                ),
                vec![
                    ("value", text.trim().to_string()),
                    ("target", ctx.ref_written(*p)),
                ],
            ));
        }
        let pieces = crate::sym::chemistry::sugar_pieces(&text);
        // One coordinate would change the dimension, which an action
        // never does (INTERACTION-1.6, #4120).
        if pieces.len() == 1
            && !text.contains(',')
            && ctx.ref_decided_dims(*p).is_some_and(|dims| dims > 1)
        {
            return Err(cannot_act(
                "newValueOneCoordinate",
                &format!(
                    "its newValue `{}` is one coordinate, and its target `{}` is a list of all of them: an action never changes the dimension.",
                    text.trim(),
                    ctx.ref_written(*p)
                ),
                vec![
                    ("value", text.trim().to_string()),
                    ("target", ctx.ref_written(*p)),
                ],
            ));
        }
        if pieces.len() > 1 && !text.contains(',') {
            let mut engine = crate::sym::Engine::new();
            if let Ok(tree) = engine.parse_given(&format!("({})", pieces.join(", "))) {
                xs_list = Some(Wire::from(Source::Leaf(Leaf::given_math(Some(tree)))));
            }
        }
    }
    let target_expr = match &attrs.target {
        Some(source) if kind == Some(ValueKind::Point) => ctx
            .operand_expr(source)
            .map(|id| Wire::from(Source::Flow(Flow::MathHandle(id, Post::None)))),
        // As an entry in a math input bound to it is: a coordinate takes a
        // math that is no number, and so does a `<math>3</math>`.
        Some(source) if matches!(kind, Some(ValueKind::Math | ValueKind::Number)) => {
            Some(super::math_input::bound_expr(ctx, &mut wiring, source))
        }
        _ => None,
    };
    // A number, a math or a point is one value: a newValue written with a
    // comma outside brackets is an error at it, as a math attribute's is,
    // and a click then changes nothing (#5831, LISTS-1.7, DIAGNOSTICS-2.8).
    // The coordinates as a list (`$P.xs`) take a list.
    let several = match (&attrs.target, attrs.newValue.as_ref()) {
        (Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))), Some(v))
            if matches!(
                kind,
                Some(ValueKind::Number | ValueKind::Math | ValueKind::Point)
            ) && !ctx.ref_list_parts(*p) =>
        {
            ctx.several_for_one(*p, &v.nodes)
        }
        _ => None,
    };
    let several_values = several.is_some();
    if let Some(items) = several {
        let message = crate::components::one_value::comma_message(
            ComponentType::UpdateValue.tag(),
            Some("newValue"),
            crate::components::one_value::CommaFix::Brackets,
            &items,
        );
        ctx.error_not_boxing(&crate::error::Error::MathCommas(message).at_attr("newValue"));
        // Read as not written, for the checks below too.
        attrs.newValue = None;
    }
    // A type that is none is an error at it, and the action is made as if it
    // were not written (DIAGNOSTICS-2.8, #4099).
    if let Some(ty) = attrs.r#type.as_deref()
        && !["number", "math", "text", "boolean"]
            .iter()
            .any(|known| ty.trim().eq_ignore_ascii_case(known))
    {
        ctx.error_not_boxing(&crate::error::Error::BadKeyword {
            attr: "type".into(),
            text: ty.trim().into(),
            allowed: "math, number, boolean, text".into(),
        });
        attrs.r#type = None;
    }
    // True or false for a number target is no number it can take
    // (ACTIONS-1.1, TYPES): a warning at load (`doenet-w0203`), and the
    // click changes nothing.
    // A newValue its target can never hold, as the DoenetML shows it, is
    // an error at load, boxing the action (#4120, ACTIONS-1.3): true or
    // false, or one reference to a boolean, for a number or a math; a
    // number written, or one reference to a number, a math or a text, for
    // a boolean.
    if attrs.r#type.is_none()
        && let Some(v) = attrs.newValue.as_ref()
    {
        let new_kind = match &v.value {
            ChildValue::Reference(p) => ctx.entry_kind(&ListEntry::Ref(*p)),
            _ => None,
        };
        let literal = match &v.value {
            ChildValue::Text { text, .. } => Some(text.trim()),
            _ => None,
        };
        let is_truth = |t: &str| t.eq_ignore_ascii_case("true") || t.eq_ignore_ascii_case("false");
        let reason = match kind {
            Some(ValueKind::Number | ValueKind::Math)
                if literal.is_some_and(is_truth)
                    || new_kind == Some(ValueKind::Boolean)
                    || (literal.is_none()
                        && !matches!(v.value, ChildValue::Reference(_) | ChildValue::Blank)
                        && kind == Some(ValueKind::Number)
                        && reads_as_condition(ctx, &v.nodes)) =>
            {
                Some((
                    "newValueBoolean",
                    "its newValue is true or false, which its number or math target can't hold",
                ))
            }
            Some(ValueKind::Boolean)
                if literal.is_some_and(|t| t.parse::<f64>().is_ok())
                    || matches!(
                        new_kind,
                        Some(ValueKind::Number | ValueKind::Math | ValueKind::Text)
                    ) =>
            {
                Some((
                    "targetBoolean",
                    "its newValue is a number, a math or a text, which its boolean target can't hold",
                ))
            }
            _ => None,
        };
        if let Some((reason, why)) = reason {
            let why = format!("{why}. Write a newValue of the target's type.");
            return Err(cannot_act(reason, &why, vec![]));
        }
    }
    // A setting of words (`$m.simplify`) holds one of them, in any case: a
    // newValue written as none of them can never act (ACTIONS-1.3).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && let Some(words) = ctx.ref_prop_words(*p)
        && let Some(v) = attrs.newValue.as_ref()
        && let Some(text) = ctx.literal_text(&v.nodes)
        && !is_setting_word(&text, words)
        && !["true", "false"].contains(&text.trim().to_ascii_lowercase().as_str())
    {
        let (value, words) = (text.trim().to_string(), words_listed(words));
        return Err(cannot_act(
            "noSuchWord",
            &format!("its newValue `{value}` is not {words}, which its target takes."),
            vec![("value", value), ("words", words)],
        ));
    }
    // A blank written (`()`) is no value a `<number>`, an `<integer>` or an
    // entry of a list of numbers takes (ACTIONS-1.3, #5669); a coordinate
    // takes one.
    if kind == Some(ValueKind::Number)
        && let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && let Some(v) = attrs.newValue.as_ref()
        && matches!(&v.value, ChildValue::Text { text, .. } if is_blank_tuple(text))
        && holds_number_alone(ctx, *p)?
    {
        return Err(cannot_act(
            "newValueBlank",
            "its newValue is a blank, which its number target can't hold. Write a number.",
            vec![],
        ));
    }
    // A newValue that would change a point's or a vector's dimension, both
    // written, can never act (#4120, INTERACTION-1.6): `(4,5,6)` for
    // `<point>(1,2)</point>`.
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && let Some(text) = attrs
            .newValue
            .as_ref()
            .and_then(|v| ctx.literal_text(&v.nodes))
        && let Some(new_dims) = crate::compile::tuple_dims(&text)
        && let Some(dims) = ctx.ref_decided_dims(*p)
        && new_dims != dims
    {
        return Err(wrong_dimension(new_dims, dims));
    }
    // So for one computed from points and tuples (`$P + (1, 1, 1)`), and
    // for a number (`7`), which is one coordinate; and a point is no value a
    // number can take.
    if attrs.r#type.is_none()
        && let Some(v) = attrs.newValue.as_ref()
        && let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
    {
        match kind {
            Some(ValueKind::Number) if reads_coordinates(ctx, &v.nodes)? => {
                return Err(cannot_act(
                    "newValuePoint",
                    "its newValue is a point, which its number target can't hold. Write a newValue of the target's type.",
                    vec![],
                ));
            }
            Some(ValueKind::Point) => {
                // A list is no point, whatever its count (LISTS-1.7,
                // #4120).
                if let ChildValue::Reference(q) = &v.value
                    && !ctx.ref_list_parts(*q)
                    && ctx.list_as_one_value(*q).is_some()
                {
                    let (written, target) = (ctx.ref_written(*q), ctx.ref_written(*p));
                    return Err(cannot_act(
                        "newValueList",
                        &format!(
                            "its newValue `{written}` is a list, and its target `{target}` is one point. Write one of them, as `{written}[1]`."
                        ),
                        vec![("value", written), ("target", target)],
                    ));
                }
                if let Some(dims) = ctx.ref_decided_dims(*p)
                    && let Some(of) = sum_dims(ctx, &v.nodes)
                    && let Some(bad) = of.into_iter().find(|&n| n != dims)
                {
                    return Err(wrong_dimension(bad, dims));
                }
            }
            _ => {}
        }
    }
    // A style number of what draws in a style's colors can't be 0, which
    // gives way to the style around it: a newValue of 0 written can never
    // act, an error at load; one a reader enters may be 0, an info at load
    // (ACTIONS-1.2, INHERITANCE-1.5, #4120, #5179).
    if let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
        && ctx
            .ref_prop_name(*p)
            .is_some_and(|n| n.eq_ignore_ascii_case("styleNumber"))
        && ctx.prop_refuses_zero(*p)
        && let Some(v) = attrs.newValue.as_ref()
    {
        let literal = ctx
            .literal_text(&v.nodes)
            .and_then(|t| t.trim().parse::<f64>().ok());
        if literal.is_some_and(|n| n.round() == 0.0) {
            return Err(cannot_act(
                "styleNumberZero",
                "its newValue is 0, and its target is the style number of what draws in a style's colors, which a 0 can't be. Write a style number of 1 or more.",
                vec![],
            ));
        }
        let entered = match &v.value {
            ChildValue::Reference(q) => ctx
                .reference_type(*q)
                .ok()
                .flatten()
                .is_some_and(|t| t.response().is_some()),
            _ => false,
        };
        if entered {
            ctx.info_at_attribute(
                None,
                "doenet-w0223",
                "this <updateValue> may change nothing: what a reader enters in its newValue may be 0, which the style number of what draws in a style's colors can't be",
                &[],
            );
        }
    }
    // A new value a reader decides that the target may not hold, or a
    // target whose dimension a value decides given a tuple: an info at
    // load, there for good, since a click with one it can't hold changes
    // nothing (#5179, ACTIONS-1.4, INTERACTION-1.6).
    if attrs.r#type.is_none()
        && let Some(v) = attrs.newValue.as_ref()
        && let Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) = &attrs.target
    {
        let p = *p;
        let input = match &v.value {
            ChildValue::Reference(q) if ctx.ref_prop_is_none(*q) => ctx
                .reference_type(*q)
                .ok()
                .flatten()
                .filter(|t| matches!(t, ComponentType::MathInput | ComponentType::TextInput)),
            _ => None,
        };
        let why = match (kind, input) {
            // A coordinate takes a text as a math does (INTERACTION-1.1).
            (Some(ValueKind::Number), Some(ComponentType::TextInput))
                if ctx.ref_prop_is_none(p)
                    && ctx.reference_type(p).ok().flatten() == Some(ComponentType::Number) =>
            {
                Some(
                    "what a reader enters in its newValue may be no number, which its number target can't hold",
                )
            }
            (Some(ValueKind::Point), Some(ComponentType::MathInput))
                if ctx.ref_decided_dims(p).is_some() =>
            {
                Some(
                    "what a reader enters in its newValue may have another dimension than its target, which keeps its own",
                )
            }
            (Some(ValueKind::Point), _)
                if ctx.ref_decided_dims(p).is_none()
                    && ctx.dims_from_a_value(p)
                    && ctx
                        .literal_text(&v.nodes)
                        .and_then(|t| crate::compile::tuple_dims(&t))
                        .is_some() =>
            {
                Some(
                    "its target's dimension is a value's that can change, and while it is another than its newValue's it keeps it",
                )
            }
            // Another action may set the whole list to points of another
            // dimension, which the entry then keeps (INTERACTION-1.6).
            (Some(ValueKind::Point), _)
                if ctx
                    .literal_text(&v.nodes)
                    .and_then(|t| crate::compile::tuple_dims(&t))
                    .is_some_and(|mine| {
                        ctx.entry_dims_set_elsewhere(p)
                            .iter()
                            .any(|&theirs| theirs != mine)
                    }) =>
            {
                Some(
                    "another action may set its target's list to points of another dimension than its newValue's, which its target then keeps",
                )
            }
            _ => None,
        };
        if let Some(why) = why {
            // Named as written (DIAGNOSTICS-2.3, #4101).
            let target = ctx
                .attr_ref_written("target")
                .unwrap_or_else(|| ctx.ref_shown(p));
            ctx.info_at_attribute(
                None,
                "doenet-w0223",
                &format!(
                    "this <updateValue>, whose target is `{target}`, may change nothing: {why}"
                ),
                &[],
            );
        }
    }
    // A written `type` that disagrees with the target's is an error at
    // it, and ignored: the target's is used. A number and a math agree
    // (`doenet-e0096`, ACTIONS-1.3).
    let target_type = match kind {
        Some(ValueKind::Number) => Some("number"),
        Some(ValueKind::Math) => Some("math"),
        Some(ValueKind::Text) => Some("text"),
        Some(ValueKind::Boolean) => Some("boolean"),
        _ => None,
    };
    let written_type = attrs
        .r#type
        .as_deref()
        .map(|t| t.trim().to_ascii_lowercase());
    let numeric = |t: &str| matches!(t, "number" | "math");
    // A known type other than the target's: ignored, the target's used;
    // an error unless both are numbers or maths.
    let overridden = match (written_type.as_deref(), target_type) {
        (Some(w), Some(t)) => matches!(w, "number" | "math" | "text" | "boolean") && w != t,
        _ => false,
    };
    let disagrees = overridden
        && !written_type
            .as_deref()
            .zip(target_type)
            .is_some_and(|(w, t)| numeric(w) && numeric(t));
    if disagrees && let (Some(w), Some(t)) = (attrs.r#type.as_deref(), target_type) {
        let target_tag = match &attrs.target {
            Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) => {
                ctx.ref_written_tag(*p).map(str::to_string)
            }
            _ => None,
        }
        .unwrap_or_else(|| t.to_string());
        ctx.error_not_boxing(
            &crate::error::Error::UpdateValueTypeDisagrees {
                written: w.trim().to_string(),
                target_tag,
                ty: t.to_string(),
            }
            .at_attr("type"),
        );
    }
    // A literal newValue naming none of a choice input target's written
    // choices, letter case and the spaces around ignored as its click
    // compares them (#3770), can never act: an error at load (#4120,
    // ACTIONS-1.6).
    if let Some((input, several)) = choices_of
        && ctx.reference_type(input).ok().flatten().is_some_and(|ty| {
            matches!(
                ty,
                ComponentType::ChoiceInput | ComponentType::MathChoiceInput
            )
        })
        && let Some(literal) = attrs
            .newValue
            .as_ref()
            .and_then(|v| ctx.literal_text(&v.nodes))
        && let Some(choices) = ctx.ref_written_choice_texts(input)
        && {
            let texts: Vec<&str> = choices.iter().flatten().map(String::as_str).collect();
            let named = |c: &&str| c.trim().eq_ignore_ascii_case(literal.trim());
            match several {
                true => crate::program::text_ops::items_named(&literal, &texts).is_empty(),
                false => !texts.iter().any(named),
            }
        }
    {
        // A choice whose text a value decides may become it: an info at
        // load, as the click chooses nothing until then (#5179).
        if choices.iter().any(Option::is_none) {
            ctx.info_at_attribute(
                None,
                "doenet-w0223",
                &format!(
                    "this <updateValue> may change nothing: its newValue \"{}\" is the text of none of its target's choices now, and a value that can change decides the text of one",
                    literal.trim()
                ),
                &[("value", literal.trim().to_string())],
            );
        } else {
            return Err(cannot_act(
                "noSuchChoice",
                &format!(
                    "its newValue \"{}\" is the text of none of its target's choices. Write the text of one of them.",
                    literal.trim()
                ),
                vec![("value", literal.trim().to_string())],
            ));
        }
    }
    // A list of texts or booleans of its own takes its new value as its
    // content is read (ACTIONS-1.4).
    let list_text = match (&attrs.target, attrs.newValue.as_ref()) {
        (Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))), Some(v))
            if ctx.ref_prop_is_none(*p)
                && ctx.reference_type(*p)?.is_some_and(|ty| {
                    ty.plays(Role::WrittenTexts) || ty.plays(Role::WrittenBooleans)
                }) =>
        {
            let given = GivenId::Attr(attr::newValue, 0);
            Some(crate::components::values::over_text::new_text(
                ctx,
                &mut wiring,
                v,
                given,
            )?)
        }
        _ => None,
    };
    let mut target = match attrs.target {
        // A point's coordinates are its expression's, `targetExpr`, which
        // a tuple writes; one of one coordinate (`$Q.xs`, #2989) holds no
        // math, and its value is its first coordinate.
        Some(Source::Flow(Flow::Alias(Arg::Ref(p, _)))) if kind == Some(ValueKind::Point) => {
            Wire::from(Source::coord(p, 0))
        }
        Some(_) if kind == Some(ValueKind::Point) => Wire::absent(),
        target => Wire::attr(attr::target, target).unwrap_or(Wire::absent()),
    };
    let (post, level) = match &attrs.simplify {
        Some(OrRef::Literal(text))
            if !matches!(&*text.trim().to_ascii_lowercase(), "false" | "none") =>
        {
            (Post::Simplify, None)
        }
        Some(OrRef::Ref(p)) => (Post::None, Some(*p)),
        _ => (Post::None, None),
    };
    // With no `type` written, `newValue` is read as the target's type
    // (ACTIONS-1.3): a text target's as a text, a choice input's the text
    // of the choice it chooses (#3770).
    let text_ref = match attrs.newValue.as_ref().map(|v| &v.value) {
        Some(ChildValue::Reference(p))
            if matches!(
                kind,
                Some(ValueKind::Math | ValueKind::Number | ValueKind::Point)
            ) && ctx.entry_kind(&ListEntry::Ref(*p)) == Some(ValueKind::Text) =>
        {
            Some(*p)
        }
        _ => None,
    };
    if let Some(p) = level {
        crate::components::values::math::told_word(ctx, "simplify", p, SIMPLIFY);
    }
    let new_value = new_value(
        ctx,
        attrs.newValue.filter(|_| list_text.is_none()),
        attrs
            .r#type
            .as_deref()
            .filter(|_| !overridden)
            .or((kind == Some(ValueKind::Text)).then_some("text")),
        // A target of another kind takes a number, simplified or not.
        target_expr
            .is_some()
            .then_some((post, level.filter(|_| kind == Some(ValueKind::Math)))),
        kind,
        &mut wiring,
    )?;
    // A text a math or a number takes is the math it writes, as its content
    // reads it (REFERENCES-2.2, #4147).
    let new_value = match text_ref {
        Some(p) => {
            let text = wiring.hidden(Source::reference(p));
            Wire::computed(OpSpec::Sym(SymKind::TextAsMath), vec![text])
        }
        None => list_text.or(xs_list).unwrap_or(new_value),
    };
    let mut target_expr = target_expr.unwrap_or_else(Wire::absent);
    // With a newValue in error there is nothing to write, not even the
    // blank a math takes.
    if several_values {
        target = Wire::absent();
        target_expr = Wire::absent();
    }
    wiring.set_planned(Planned {
        target,
        newValue: new_value,
        triggerWhen: when,
        hide: if pressed_otherwise {
            Wire::constant(1.0)
        } else {
            Wire::scalar(attrs.hide, GivenId::Attr(attr::hide, 0))
        },
        targetExpr: target_expr,
    });
    Ok(wiring)
}

/// Whether reference `p` names a list over a value (its own pieces, a list
/// input's), or a choice showing one, set and read as that value, any count
/// (ACTIONS-1.4, CHOICES-1.8).
fn over_value(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> bool {
    ctx.reference_type(p)
        .ok()
        .flatten()
        .is_some_and(crate::components::values::over_value::is_over_value)
        || ctx.one_pick_whole(p).is_some()
}

/// The value whose items reference `p`, in a list's `newValue`, stands for:
/// a list over a value's, a list input's. None for any other reference.
fn items_value(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Option<Source> {
    if !over_value(ctx, p) && !ctx.reads_as_list(p) {
        return None;
    }
    let id = ctx.operand_expr(&Source::reference(p))?;
    Some(Source::Flow(Flow::MathHandle(id, Post::None)))
}

/// How many entries a list target's `newValue` has, where the DoenetML
/// fixes it (ACTIONS-1.4): written ones, and those of lists whose entries
/// come from elsewhere. None where a value decides it, as a list of its own
/// entries or an input does.
fn fixed_count(ctx: &mut PlanCtx<'_, '_>, v: Option<&ValueChildren>) -> Result<Option<usize>> {
    let Some(v) = v else { return Ok(None) };
    let of = |ctx: &mut PlanCtx<'_, '_>, p: RefId, alone: bool| {
        if over_value(ctx, p) || ctx.names_capped(p).is_some() {
            return None;
        }
        match ctx.reference_entries(p) {
            // Entries from elsewhere, one from each piece: a list of its own
            // entries has as many as were last written to it.
            Some(entries) => ctx.ref_written_pieces(p).filter(|&n| n == entries.len()),
            // One value, but a math alone may hold a list.
            None => (!alone
                && ctx.reference_type(p).ok().flatten().is_some()
                && ctx.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Number))
            .then_some(1),
        }
    };
    Ok(match &v.value {
        ChildValue::Reference(p) => of(ctx, *p, true),
        ChildValue::Text { text, .. } => {
            Some(crate::components::values::list::split_entries(text).len())
        }
        ChildValue::Blank => None,
        ChildValue::Math => {
            let mut n = 0;
            for piece in ctx.list_pieces(&v.nodes)? {
                n += match piece {
                    ListPiece::Reference(p) => match of(ctx, p, false) {
                        Some(k) => k,
                        None => return Ok(None),
                    },
                    ListPiece::Text(_) | ListPiece::Math(_) => 1,
                    _ => return Ok(None),
                };
            }
            Some(n)
        }
    })
}

/// The first entry written in `v`, a list's new value, that is a blank or
/// has no numerical value: its place, where the DoenetML fixes it, and its
/// text.
fn entry_no_number(v: &ValueChildren) -> Option<(usize, String)> {
    let ChildValue::Text { text, .. } = &v.value else {
        return None;
    };
    crate::components::values::list::split_entries(text)
        .into_iter()
        .enumerate()
        .find(|(_, t)| crate::compile::constant_math(t).is_none_or(f64::is_nan))
        .map(|(k, t)| (k + 1, t))
}

/// Whether the list reference `p` names takes numbers alone.
fn holds_numbers(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> bool {
    matches!(
        ctx.reference_type(p).ok().flatten(),
        Some(ComponentType::OverValueNumberList | ComponentType::NumberList)
    )
}

/// The first input a list target's `newValue` names as an entry, which a
/// reader may enter what is no number in.
fn entered_entry(ctx: &mut PlanCtx<'_, '_>, v: &ValueChildren) -> Result<Option<RefId>> {
    let entries = match &v.value {
        ChildValue::Reference(p) => vec![*p],
        ChildValue::Math => (ctx.list_pieces(&v.nodes)?.into_iter())
            .filter_map(|piece| match piece {
                ListPiece::Reference(p) => Some(p),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    Ok(entries.into_iter().find(|&p| {
        ctx.ref_prop_is_none(p)
            && !ctx.reads_as_list(p)
            && matches!(
                ctx.reference_type(p).ok().flatten(),
                Some(ComponentType::MathInput | ComponentType::TextInput)
            )
    }))
}

/// Whether a value that can change decides how many entries `newValue`
/// has: it reads a list that an action resizes (#5179).
fn count_may_change(ctx: &mut PlanCtx<'_, '_>, v: &ValueChildren) -> Result<bool> {
    Ok(match &v.value {
        ChildValue::Reference(p) => ctx.ref_count_may_change(*p),
        ChildValue::Math => ctx
            .list_pieces(&v.nodes)?
            .into_iter()
            .any(|piece| matches!(piece, ListPiece::Reference(p) if ctx.ref_count_may_change(p))),
        _ => false,
    })
}

/// The count of coordinates of each entry of a list target's `newValue`,
/// as far as the DoenetML writes it (`(1,2,3) (5,6,7)`, `$Q $Q3`): None
/// for an entry a value gives, and None for all when its count isn't
/// written either (#4120).
fn entry_dims(
    ctx: &mut PlanCtx<'_, '_>,
    v: Option<&ValueChildren>,
) -> Result<Option<Vec<Option<usize>>>> {
    let Some(v) = v else { return Ok(None) };
    let of_ref = |ctx: &mut PlanCtx<'_, '_>, p: RefId| -> Option<Vec<Option<usize>>> {
        if over_value(ctx, p) || ctx.names_capped(p).is_some() {
            return None;
        }
        match ctx.reference_entries(p) {
            Some(entries) => {
                ctx.ref_written_pieces(p).filter(|&n| n == entries.len())?;
                Some(
                    entries
                        .iter()
                        .map(|e| match e {
                            ListEntry::Ref(q) => ctx.ref_decided_dims(*q),
                            ListEntry::Text(_, t) => crate::compile::tuple_dims(t),
                            ListEntry::Math(_) => None,
                        })
                        .collect(),
                )
            }
            None => (ctx.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Point))
                .then(|| vec![ctx.ref_decided_dims(p)]),
        }
    };
    Ok(match &v.value {
        ChildValue::Reference(p) => of_ref(ctx, *p),
        ChildValue::Text { text, .. } => Some(
            crate::components::values::list::split_entries(text)
                .iter()
                .map(|t| crate::compile::tuple_dims(t))
                .collect(),
        ),
        ChildValue::Blank => None,
        ChildValue::Math => {
            let mut out = Vec::new();
            for piece in ctx.list_pieces(&v.nodes)? {
                match piece {
                    ListPiece::Reference(p) => match of_ref(ctx, p) {
                        Some(dims) => out.extend(dims),
                        None => return Ok(None),
                    },
                    ListPiece::Text(t) => out.push(crate::compile::tuple_dims(&t)),
                    ListPiece::Math(_) => out.push(None),
                    _ => return Ok(None),
                }
            }
            Some(out)
        }
    })
}

/// A list target's `newValue`, read as a list (ACTIONS-1.4): another
/// list's entries, or its text split as a list's is (`1 3`, `x + 1, y`),
/// as one tuple.
fn list_new_value(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    v: Option<ValueChildren>,
    list: bool,
) -> Result<Wire> {
    let Some(v) = v else {
        return Ok(Wire::absent());
    };
    let entries: Vec<ListEntry> = match &v.value {
        // A list over a value (its own, a list input's) is that value, with
        // the items it has when the value is set.
        ChildValue::Reference(p) if let Some(value) = items_value(ctx, *p) => {
            return crate::components::values::list::joined_op(
                ctx,
                wiring,
                vec![Joined::Value(value)],
                false,
            );
        }
        ChildValue::Reference(p) => match ctx.reference_entries(*p) {
            Some(entries) => entries,
            None => vec![ListEntry::Ref(*p)],
        },
        ChildValue::Text { text, .. } => crate::components::values::list::split_entries(text)
            .into_iter()
            .enumerate()
            .map(|(k, piece)| ListEntry::Text(k as u32, piece))
            .collect(),
        ChildValue::Blank => return Ok(Wire::absent()),
        // Text and references, read as a list's children are: `$l 4` is
        // `$l`'s entries and then 4. Set as a whole, a list among them is
        // its items as they are when the value is set, any count.
        ChildValue::Math => {
            let pieces = ctx.list_pieces(&v.nodes)?;
            let joins = pieces.iter().any(
                |piece| matches!(piece, ListPiece::Reference(p) if items_value(ctx, *p).is_some()),
            );
            if !list && !joins {
                let entries = ctx.list_entries(pieces, f64::INFINITY)?;
                return crate::components::values::list::entries_op(ctx, wiring, &entries, list);
            }
            let mut parts = Vec::new();
            for piece in pieces {
                match piece {
                    // A list over a value (its own, a list input's) is that
                    // value, whose items join.
                    ListPiece::Reference(p) if let Some(value) = items_value(ctx, p) => {
                        parts.push(Joined::Value(value));
                    }
                    other => parts.extend(
                        ctx.list_entries(vec![other], f64::INFINITY)?
                            .into_iter()
                            .map(Joined::Entry),
                    ),
                }
            }
            return crate::components::values::list::joined_op(ctx, wiring, parts, false);
        }
    };
    crate::components::values::list::entries_op(ctx, wiring, &entries, list)
}

/// Whether reference `p` names a `<number>`, an `<integer>` or an entry of a
/// list of numbers, which holds a number and no blank (INTERACTION-1.1).
fn holds_number_alone(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Result<bool> {
    if ctx.is_number_entry(p) {
        return Ok(true);
    }
    let ty = match ctx.ref_prop_of(p) {
        Some((ty, name)) if name == "value" => Some(ty),
        None if ctx.ref_prop_is_none(p) => ctx.reference_type(p)?,
        _ => None,
    };
    Ok(matches!(
        ty,
        Some(ComponentType::Number | ComponentType::Integer)
    ))
}

/// Whether `text` is `()` alone, a blank as a list's content reads it
/// (there is no empty tuple, #3988).
fn is_blank_tuple(text: &str) -> bool {
    text.chars().filter(|c| !c.is_whitespace()).eq("()".chars())
}

/// Math `id` with `post` done to it, or simplified as the reference its
/// `simplify` is written as says when it is read (#5710).
fn simplified(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    id: ExprId,
    (post, level): (Post, Option<RefId>),
) -> Result<Wire> {
    let expr = Source::Flow(Flow::MathHandle(id, post)).into();
    match level {
        Some(p) => {
            crate::components::values::math::simplified_by(ctx, wiring, expr, p, false, None)
        }
        None => Ok(expr),
    }
}

/// Its `newValue`: a literal (`true` and `false` are 1 and 0), one
/// reference, a condition as a `<boolean>`'s content is (`not $b`), or
/// else math text: with `post` (`simplify`), for a target that may hold
/// an expression, the expression where the text reads as one (ADR 0043),
/// `post` applied; otherwise its number. For a point (`to`), points
/// computed with are the point they make. With `type="boolean"` it is
/// read as a `<boolean>`'s content; with `type="text"` it is text: one
/// reference, or its text and references joined (ADR 0053); with
/// `type="number"`, a number. Absent when not given.
fn new_value(
    ctx: &mut PlanCtx<'_, '_>,
    v: Option<ValueChildren>,
    ty: Option<&str>,
    mut post: Option<(Post, Option<RefId>)>,
    to: Option<ValueKind>,
    wiring: &mut ElemWiring,
) -> Result<Wire> {
    let to_point = to == Some(ValueKind::Point);
    let math = to == Some(ValueKind::Math);
    let Some(v) = v else {
        return Ok(Wire::absent());
    };
    match ty.map(|t| t.trim().to_ascii_lowercase()).as_deref() {
        None | Some("math") => {}
        Some("number") => post = None,
        Some("boolean") => return super::trigger_when(ctx, Some(v), wiring),
        Some("text") => {
            return match v.value {
                // As text shows it, a math its text (ACTIONS-1.3, #3592).
                ChildValue::Reference(p) => {
                    Ok(crate::components::values::text::text_of(ctx, wiring, p).into())
                }
                ChildValue::Text { id: Some(id), .. } => {
                    Ok(Wire::given_text(GivenId::Attr(attr::newValue, 0), id))
                }
                _ => match ctx.content_joined(
                    &v,
                    wiring,
                    crate::components::values::text::text_of,
                )? {
                    Some(joined) => Ok(joined.into()),
                    None => Err(crate::error::Error::Unsupported(
                        "<updateValue type=\"text\"> with an element in its new value".into(),
                    )),
                },
            };
        }
        // Another word is reported and left out before.
        Some(_) => {}
    }
    let given = |x: f64| Wire::given(GivenId::Attr(attr::newValue, 0), x);
    Ok(match &v.value {
        ChildValue::Blank => Wire::absent(),
        // A math's expression where it is one, else its number (#4147).
        ChildValue::Reference(p)
            if post.is_some() && ctx.entry_kind(&ListEntry::Ref(*p)) == Some(ValueKind::Math) =>
        {
            let value = Source::reference(*p);
            match ctx.operand_expr(&value) {
                Some(id) => {
                    let expr = simplified(ctx, wiring, id, post.unwrap_or((Post::None, None)))?;
                    let by = wiring.hidden(Source::Flow(Flow::MathHandle(id, Post::None)));
                    let (expr, number) = (wiring.hidden_wire(expr), wiring.hidden(value));
                    Source::held_by(by, expr, number).into()
                }
                None => value.into(),
            }
        }
        // A point, two cells: the tuple of them, for a point.
        ChildValue::Reference(p)
            if to_point && ctx.entry_kind(&ListEntry::Ref(*p)) == Some(ValueKind::Point) =>
        {
            let value = Source::reference(*p);
            match ctx.operand_expr(&value) {
                Some(id) => Source::Flow(Flow::MathHandle(id, Post::None)).into(),
                None => value.into(),
            }
        }
        ChildValue::Reference(p) => Source::reference(*p).into(),
        // `()` is a blank, as in a list's content (#3988).
        ChildValue::Text { text, .. } if is_blank_tuple(text) => Wire::absent(),
        ChildValue::Text { text, .. } if text.trim().eq_ignore_ascii_case("true") => given(1.0),
        ChildValue::Text { text, .. } if text.trim().eq_ignore_ascii_case("false") => given(0.0),
        // A condition (`not $b`, `$n > 2`) where it reads as one, else
        // math; a math takes it as written (`y = 2x`, ACTIONS-1.3).
        _ if !math && reads_as_condition(ctx, &v.nodes) => {
            Wire::own(ctx.condition(&v.nodes, wiring)?)
        }
        _ => match ctx.value_of(&v)? {
            // One that reads a point or a vector (`$v.tail + (1, 1)`) has
            // no number: the expression alone (#4098).
            Source::Flow(Flow::Math(id)) if reads_coordinates(ctx, &v.nodes)? => {
                // For coordinates, evaluated as them (updateValue.coordinates).
                let post = match to_point {
                    true => (Post::Simplify, None),
                    false => post.unwrap_or((Post::None, None)),
                };
                simplified(ctx, wiring, id, post)?
            }
            // A math takes what is computed as it is written, of numbers too
            // (`$k/2` is `1/2`, `$k+1` is `1 + 1`; updateValue.simplify).
            Source::Flow(Flow::Math(id)) if math && matches!(post, Some((Post::None, None))) => {
                Source::sym_expr(id, Post::None).into()
            }
            // Math text: the expression when the type pass reads it as one
            // (ADR 0043), `post` applied, else its number.
            Source::Flow(Flow::Math(id)) if let Some(post) = post => {
                // Held as the type pass types what is written, simplified
                // or not.
                let by = wiring.hidden(Source::Flow(Flow::MathHandle(id, Post::None)));
                let expr = simplified(ctx, wiring, id, post)?;
                let expr = wiring.hidden_wire(expr);
                let number = wiring.hidden(Source::math(id));
                Source::held_by(by, expr, number).into()
            }
            source => Wire::scalar(source, GivenId::Attr(attr::newValue, 0)),
        },
    })
}

/// Whether math text reads a point, a vector or a prop of one that is
/// coordinates (`$P`, `$v.tail`).
fn reads_coordinates(ctx: &mut PlanCtx<'_, '_>, nodes: &[crate::dast::NodeId]) -> Result<bool> {
    let (toks, _) = ctx.math_tokens(nodes)?;
    Ok(toks.iter().any(|tok| {
        matches!(tok, Token::Cell(p)
            if ctx.entry_kind(&ListEntry::Ref(*p)) == Some(ValueKind::Point))
    }))
}

/// How many coordinates each term of math text written as a sum has, as far
/// as it is written: a tuple its entries, a point its own, a number alone
/// one. None where a term is anything else but a multiple of those.
fn sum_dims(ctx: &mut PlanCtx<'_, '_>, nodes: &[crate::dast::NodeId]) -> Option<Vec<usize>> {
    let (toks, _) = ctx.math_tokens(nodes).ok()?;
    if let [Token::Num(_)] | [Token::Op('-'), Token::Num(_)] = &toks[..] {
        return Some(vec![1]);
    }
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut term: Vec<Token> = Vec::new();
    let mut dims_of = |term: &[Token]| {
        // A number before it, `2$P` or `2(1, 2)`, multiplies it.
        let rest = match term {
            [Token::Num(_), Token::Op('*'), rest @ ..] | [Token::Num(_), rest @ ..] => rest,
            all => all,
        };
        match rest {
            [Token::Cell(p)] => ctx.ref_written_dims(*p),
            rest => crate::compile::api::tuple_entries(rest).map(|e| e.len()),
        }
    };
    for tok in toks {
        if depth == 0 && matches!(tok, Token::Op('+' | '-')) {
            if !term.is_empty() {
                out.push(dims_of(&term)?);
                term.clear();
            }
            continue;
        }
        if tok.opens() {
            depth += 1;
        } else if tok.closes() {
            depth -= 1;
        }
        term.push(tok);
    }
    out.push(dims_of(&term)?);
    Some(out)
}

/// Whether text reads as a condition: a comparison, a connective or a
/// truth value among its tokens, or text math cannot read.
fn reads_as_condition(ctx: &mut PlanCtx<'_, '_>, nodes: &[crate::dast::NodeId]) -> bool {
    // Its tokens only: planning its references here would read them as
    // math, where a boolean is a type mix.
    match ctx.math_text(nodes) {
        Ok(mt) => mt.tokens().iter().any(|t| match t {
            Token::Ident(w) => matches!(w.as_str(), "not" | "and" | "or" | "true" | "false"),
            Token::Op(c) => "<>!≠≤≥".contains(*c),
            Token::Eq => true,
            _ => false,
        }),
        Err(_) => true,
    }
}

/// The real number math `e` is, if it is one.
fn real_number(e: &math_expressions::Expr) -> Option<f64> {
    let v = crate::sym::engine::evaluate_to_constant(e)?;
    (v.im == 0.0 && !v.re.is_nan()).then_some(v.re)
}

/// `trigger` (and the current core's `updateValue`): requests
/// `newValue`'s current value on its target: an expression, or a number
/// for a target that holds one, on the target's expression, anything
/// else on its value. An expression for a
/// target that holds none (a numeric `<math>`) is no value it can take.
/// A choice input's sequence of its choices' texts, in the order shown.
const CHOICE_TEXTS: usize = 3;

fn update(view: &ActionView<'_>, _args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    // An input's `immediateValue`: what is typed in it, not yet entered
    // (#3592), as the reader's typing sets it.
    let typed = [
        (
            ComponentType::TextInput,
            super::text_input::Props::AT.immediateValue,
        ),
        (
            ComponentType::MathInput,
            super::math_input::Props::AT.immediateValue,
        ),
        (
            ComponentType::CodeEditor,
            super::code_editor::Props::AT.immediateValue,
        ),
    ];
    if let Some(input) = typed
        .into_iter()
        .find_map(|(ty, of)| view.owner_of(at.target, ty, of))
    {
        let new = view.value(at.newValue);
        let mut requests = view.act_with(input, "updateImmediateValue", &[new]);
        // A math input's edit is an expression: a number, as math.
        if view.type_of(input) == ComponentType::MathInput
            && !view.holds_math(at.newValue)
            && new.is_finite()
        {
            let edit = super::math_input::Props::AT.immediateEdit;
            view.instead_as_math(input, edit, crate::sym::engine::number(new), &mut requests);
        }
        return requests;
    }
    let prop = match (view.holds_math(at.newValue), view.holds_math(at.targetExpr)) {
        // A list of points written whole: each entry's arithmetic on
        // tuples as the tuple it gives (INTERACTION-1.6, #4857).
        (true, true)
            if let (Some(new), Some(like)) = (view.math(at.newValue), view.math(at.targetExpr))
                && let Some(e) = crate::sym::engine::list_tuple_arithmetic(new, like) =>
        {
            view.request_math(at.targetExpr, e);
            return Vec::new();
        }
        (true, true) => at.targetExpr,
        // A point of one coordinate (`$Q.xs`, #2989) holds a number, no
        // math: a number given is that coordinate.
        (true, false) => {
            // Any other target that holds a number: the number the math is,
            // `2/4` 0.5; a math that is none is refused (ACTIONS-1.3).
            let number = view.math(at.newValue).and_then(real_number);
            return vec![match number {
                Some(x) => view.request(at.target, x),
                None => view.refused(),
            }];
        }
        // A number for a target that holds an expression (a math list's
        // entry, `$l[2]`, whose value is its expression): that number as
        // the expression (#3163).
        // The missing value, a blank (`()`, #3988).
        (false, true) => {
            let new = view.value(at.newValue);
            let e = match new.is_nan() {
                true => crate::sym::engine::blank_expr(),
                false => crate::sym::engine::number(new),
            };
            view.request_math(at.targetExpr, e);
            return Vec::new();
        }
        // No number (a blank, a math of a symbol) is refused.
        (false, false) if view.value(at.newValue).is_nan() => return vec![view.refused()],
        (false, false) => at.target,
    };
    // A choice input's value: the choice shown whose text is the new one,
    // letter case and the spaces around ignored as its bind's are
    // (#3695), chosen as a reader chooses it (#3770). One naming no choice
    // is the write its value can't take, which changes nothing and says so
    // (ACTIONS-1.4).
    let choice_input = super::choice_input::Props::AT;
    if prop == at.target
        && let Some(ci) = view.owner_of(
            at.target,
            ComponentType::ChoiceInput,
            choice_input.selectedValue,
        )
    {
        let new = view.text_of_value(view.value(at.newValue));
        let place = view.sequence_of(ci, CHOICE_TEXTS).iter().position(|&t| {
            view.text_of_value(t)
                .trim()
                .eq_ignore_ascii_case(new.trim())
        });
        return match place {
            Some(i) => view.act_with(ci, "updateSelectedIndices", &[(i + 1) as f64]),
            None => vec![view.refused()],
        };
    }
    vec![view.request(prop, view.value(at.newValue))]
}

#[cfg(all(test, feature = "testing"))]
#[path = "update_value.spec.rs"]
mod spec;
