//! A list of texts or of booleans written as a whole (#4107, ACTIONS-1.4):
//! a `<textList>` or `<booleanList>` of its own literal pieces that an
//! `<updateValue>` targets whole, settled by outlining as the lists over
//! a math value are (`settle_written_lists`). It holds what is written,
//! one essential text a write replaces, and its count, `numComponents`,
//! is how many items that text holds ([`SplitBy::ListEntry`]: at its
//! commas where one is written, else at its white space), a structural
//! cell; each entry one item per iteration, the `k`-th piece.

use crate::compile::api::*;
use crate::components::Role;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::program::text_ops::SplitBy;
use crate::program::{Post, SymKind, VecOp};

/// The text of a list whose items are among them a list written whole (`$l
/// d`): the list they join to, that list its items (LISTS-2.4), a write of
/// as many as it holds written to each (ACTIONS-1.4).
/// `read`, where it is a new value, only read: any list among them is its
/// text.
fn joined(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    pieces: &[ListPiece],
    read: bool,
) -> Result<Wire> {
    let (mut inputs, mut lists) = (Vec::with_capacity(pieces.len()), 0u64);
    for (k, piece) in pieces.iter().enumerate() {
        let wire = match piece {
            ListPiece::Text(text) => {
                Wire::given_text(GivenId::Children(k as u32), ctx.intern(text))
            }
            ListPiece::Reference(p) | ListPiece::Element(p) => {
                // A select of one is the list it picks (CHOICES-1.8).
                let picked = ctx.one_pick_whole(*p);
                let p = &picked.unwrap_or(*p);
                let ty = ctx.ref_elem_type(*p);
                let whole = ty.is_some_and(|ty| {
                    ty.plays(Role::WrittenTexts) || ty.plays(Role::WrittenBooleans)
                });
                // One of maths, its items as they show.
                let maths = picked.is_some() || ty.is_some_and(super::over_value::is_over_value);
                if maths && k < 64 {
                    lists |= 1 << k;
                }
                let kind = ctx.entry_kind(&ListEntry::Ref(*p));
                if whole && k < 64 {
                    lists |= 1 << k;
                    Source::reference(ctx.with_prop(*p, "written")?).into()
                } else if let Some(text) = kind
                    .filter(|_| !whole && !ctx.reads_as_list(*p))
                    .and_then(|kind| match kind {
                        ValueKind::Text => Some(Source::reference(*p)),
                        kind => super::text::shown(ctx, wiring, *p, kind),
                    })
                {
                    text.into()
                } else if read && k < 64 {
                    lists |= 1 << k;
                    super::text::text_of(ctx, wiring, *p).into()
                } else {
                    return Err(Error::Unsupported(
                        "a list of texts or booleans joining a list an input writes and what is no one text".into(),
                    ));
                }
            }
            ListPiece::Math(_) => {
                return Err(Error::Unsupported(
                    "a list of texts joining a list an input writes and brackets around a reference"
                        .into(),
                ));
            }
        };
        inputs.push(wiring.hidden_wire(wire));
    }
    if !read {
        ctx.piece_rows(pieces);
    }
    let n = u8::try_from(inputs.len())
        .map_err(|_| Error::Unsupported("a list of more than 255 entries set as a whole".into()))?;
    Ok(Wire::computed(
        OpSpec::Sym(SymKind::TextListJoin { n, lists }),
        inputs,
    ))
}

/// What a write gives a list written whole: `v`, read as the list's own
/// content is (ACTIONS-1.4), the text of its items.
pub(crate) fn new_text(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    v: &ValueChildren,
    given: GivenId,
) -> Result<Wire> {
    match &v.value {
        ChildValue::Blank => Ok(Wire::given_text(given, ctx.intern(""))),
        ChildValue::Text { text, .. } => {
            let text = super::list::split_entries(text).join(", ");
            Ok(Wire::given_text(given, ctx.intern(&text)))
        }
        _ => {
            let pieces = ctx.list_pieces(&v.nodes)?;
            joined(ctx, wiring, &pieces, true)
        }
    }
}

/// How the written text breaks into items.
const BY: SplitBy = SplitBy::ListEntry;

/// The text of the list written whole that `p` names.
fn whole(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, p: RefId) -> Result<Source> {
    // Over a list of maths: its text, each entry as it is written
    // (REFERENCES-2.2).
    if let Ok(Some(ty)) = ctx.reference_type(p)
        && super::over_value::is_over_value(ty)
    {
        let mut args = vec![
            ctx.reference_prop(p, "expr")?,
            ctx.reference_prop(p, "value")?,
        ];
        // No display setting: the text of what it holds.
        args.resize(7, Arg::Const(NO_VALUE));
        let kind = SymKind::MathText {
            latex: false,
            number: false,
            rounded: false,
            plain: false,
        };
        return Ok(Source::op(OpSpec::Sym(kind), args));
    }
    // So over one a case shows or a select picks (CHOICES-1.8, #4273).
    if let Some(p) = ctx.one_pick_whole(p)
        && let Some(kind) = ctx.entry_kind(&ListEntry::Ref(p))
        && let Some(text) = super::text::shown(ctx, wiring, p, kind)
    {
        // Nothing while no case is shown, a blank by a name in the cases.
        if ctx.case_list_is_nothing(p) != Some(true) {
            return Ok(text);
        }
        let expr = ctx.entry_math(&ListEntry::Ref(p)).expect("a list is math");
        let list = wiring.hidden(Source::sym_expr(expr, Post::None));
        let any = wiring.hidden(Source::computed(OpSpec::IsFinite, vec![list]));
        let (text, none) = (wiring.hidden(text), ctx.intern("").to_value());
        let pick = wiring.hidden(Source::computed_k(OpSpec::Add, any, 1.0));
        let none = wiring.hidden(Source::constant(none));
        return Ok(Source::vector(
            VecOp::Choose { n: 2 },
            vec![pick, none, text],
        ));
    }
    Ok(Source::reference(ctx.with_prop(p, "written")?))
}

/// Its text: its own pieces joined with commas, so each stays one item; a
/// given text a write replaces. One that extends another such list, or is
/// that list again (`<list>$l</list>`), holds its text, written through it.
/// `extend` is what its attribute names.
fn written(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    extend: Option<RefId>,
) -> Result<Wire> {
    let extend = ctx.linked_list().or(extend);
    if let Some(p) = ctx.held_copy() {
        let list = whole(ctx, wiring, p)?;
        return Ok(super::over_value::held(wiring, list));
    }
    let pieces = match ctx.copied_list_pieces() {
        Some(pieces) => pieces?,
        None => match (extend, ctx.record().list_pieces()) {
            (Some(p), _) | (None, &[ListPiece::Reference(p) | ListPiece::Element(p)]) => {
                if extend.is_none() {
                    ctx.piece_rows(&[ListPiece::Reference(p)]);
                }
                return Ok(whole(ctx, wiring, p)?.into());
            }
            (None, pieces) if !pieces.iter().all(|p| matches!(p, ListPiece::Text(_))) => {
                let pieces = pieces.to_vec();
                return joined(ctx, wiring, &pieces, false);
            }
            (None, pieces) => pieces.to_vec(),
        },
    };
    let texts: Vec<&str> = pieces
        .iter()
        .filter_map(|p| match p {
            ListPiece::Text(t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    let id = ctx.intern(&texts.join(", "));
    Ok(Wire::given_text(GivenId::Children(0), id))
}

pub(crate) mod text_list {
    use super::*;

    component! {
        /// `<textList>` written as a whole: one text per item of what it
        /// holds.
        tags: ["textList"],
        flags: [internal, copyable],
        // A bare reference reads what it holds, a text.
        reads_as: Text,
        roles: [WrittenTexts],
        structure: Repeat { count: numComponents },
        item: Text(item),
        extend_value: Children,
        default_prop: written,
        props {
            // What it holds, as written or as a write set it.
            written: by_planner { text },
            // How many items that text holds.
            numComponents: computed(OpSpec::Sym(SymKind::SplitCount { by: BY }), [written]) { rendered },
        }
        alternate_names {
            numItems: numComponents,
        }
        presentation { asList }
        attributes {
            extend: Ref,
            maxNumber: Literal(f64::INFINITY),
        }
        children: List,
        planner: Plan(plan),
    }

    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        let extend = Attrs::of(ctx.record()).extend;
        let text = written(ctx, &mut wiring, extend)?;
        wiring.set_planned(Planned { written: text });
        Ok(wiring)
    }

    /// Entry `k`: the `k`-th item of its text.
    fn item(ctx: &mut ItemCtx<'_>) -> crate::components::values::text::Planned {
        let text = ctx.owner(Props::PORTS.written);
        let k = ctx.index();
        let how = ctx.constant(BY.code());
        let piece = ctx.computed(OpSpec::Sym(SymKind::SplitPiece), vec![text, k, how]);
        crate::components::values::text::planned(Wire::own(piece), false)
    }
}

pub(crate) mod boolean_list {
    use super::*;

    component! {
        /// `<booleanList>` written as a whole: one boolean per item of
        /// what it holds, true where the item is `true` in any case.
        tags: ["booleanList"],
        flags: [internal, copyable],
        reads_as: Text,
        roles: [WrittenBooleans],
        structure: Repeat { count: numComponents },
        item: Boolean(item),
        extend_value: Children,
        default_prop: written,
        props {
            // What it holds, as written or as a write set it.
            written: by_planner { text },
            // How many items that text holds.
            numComponents: computed(OpSpec::Sym(SymKind::SplitCount { by: BY }), [written]) { rendered },
            // The word an item that is true is.
            trueWord: by_planner { text },
        }
        alternate_names {
            numItems: numComponents,
        }
        presentation { asList }
        attributes {
            extend: Ref,
            maxNumber: Literal(f64::INFINITY),
        }
        children: List,
        planner: Plan(plan),
    }

    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let mut wiring = ElemWiring::of(ctx.component_type());
        let extend = Attrs::of(ctx.record()).extend;
        let text = written(ctx, &mut wiring, extend)?;
        let word = ctx.intern("true");
        wiring.set_planned(Planned {
            written: text,
            trueWord: Source::constant(word.to_value()).into(),
        });
        Ok(wiring)
    }

    /// Entry `k`: whether the `k`-th item of its text is `true`.
    fn item(ctx: &mut ItemCtx<'_>) -> crate::components::prop::boolean::Planned {
        let text = ctx.owner(Props::PORTS.written);
        let word = ctx.owner(Props::PORTS.trueWord);
        let k = ctx.index();
        let how = ctx.constant(BY.code());
        let piece = ctx.computed(OpSpec::Sym(SymKind::SplitPiece), vec![text, k, how]);
        crate::components::prop::boolean::Planned {
            value: Wire::computed(
                OpSpec::Sym(SymKind::TextEquals {
                    case_insensitive: true,
                    matching: crate::program::TextMatch::Answer,
                    blanks: true,
                }),
                vec![piece, word],
            ),
        }
    }
}

#[cfg(test)]
#[path = "over_text.spec.rs"]
mod spec;
