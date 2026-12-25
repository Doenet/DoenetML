//! A list of texts or of booleans written as a whole (#4107, ACTIONS-1.4):
//! a `<textList>` or `<booleanList>` of its own literal pieces that an
//! `<updateValue>` targets whole, settled by outlining as the lists over
//! a math value are (`settle_written_lists`). It holds what is written,
//! one essential text a write replaces, and its count, `numComponents`,
//! is how many items that text holds ([`SplitBy::ListEntry`]: at its
//! commas where one is written, else at its white space), a structural
//! cell; each entry one item per iteration, the `k`-th piece.

use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;
use crate::program::SymKind;
use crate::program::text_ops::SplitBy;

/// How the written text breaks into items.
const BY: SplitBy = SplitBy::ListEntry;

/// Its text: its own pieces joined with commas, so each stays one item; a
/// given text a write replaces. One that extends another such list, or is
/// that list again (`<list>$l</list>`), holds its text, written through it.
/// `extend` is what its attribute names.
fn written(ctx: &mut PlanCtx<'_, '_>, extend: Option<RefId>) -> Result<Wire> {
    let pieces = match ctx.copied_list_pieces() {
        Some(pieces) => pieces?,
        None => match (extend, ctx.record().list_pieces()) {
            (Some(p), _) | (None, &[ListPiece::Reference(p) | ListPiece::Element(p)]) => {
                // Over a list of maths written whole: its text, each entry
                // as it is written (REFERENCES-2.2).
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
                    return Ok(Source::op(OpSpec::Sym(kind), args).into());
                }
                return Ok(Source::reference(ctx.with_prop(p, "written")?).into());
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
        let text = written(ctx, extend)?;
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
        let text = written(ctx, extend)?;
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
                    exact: false,
                }),
                vec![piece, word],
            ),
        }
    }
}

#[cfg(test)]
#[path = "over_text.spec.rs"]
mod spec;
