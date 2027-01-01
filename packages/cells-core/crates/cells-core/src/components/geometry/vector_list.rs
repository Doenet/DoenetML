//! `<list type="vector">`: a static sequence of vectors (CORE-REQUESTS row
//! 70, #3445), as the current core's `vectorList`. Its entries are as a
//! point list's: one per piece of its text (`(1,2)`), per reference among
//! its children and per element child, in order; each entry is a
//! vector's displacement. An entry from text or a reference is drawn as a
//! vector from the origin; an authored `<vector>` is its own entry, with
//! its tail and head.
//!
//! An entry made from text is drawn from a tail of its own, the origin
//! until a drag moves it, which the list keeps (`rowTails`, saved): a
//! drag of its head writes the entry, one of its tail moves the tail
//! alone, and one of the whole moves the tail (#4856).

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;

component! {
    /// `<list type="vector">(1,2) <vector .../></list>`: one vector per
    /// piece of its text, per reference among its children and per
    /// element child, in order; its vectors are its list, `vectors`
    /// (`x1`, `y1`, ... their displacements), and `numVectors` how many
    /// there are, at most `maxNumber`.
    tags: ["vectorList"],
    flags: [copyable, located, internal],
    // Over a value of its own where an entry is of other than two
    // coordinates (#2989, ADR 0137 amended).
    over_value: OverValueVectorList,
    default_prop: vectors,
    props {
        numVectors: list_len { rendered },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // How its entries are shown (ADR 0071); no reference names
        // one of them.
        displayDigits: display { unnamed },
        displayDecimals: display { unnamed },
        displaySmallAsZero: display { unnamed },
        padZeros: display { unnamed },
        avoidScientificNotation: display { unnamed },
        displayBlanks: display { unnamed },
        // Where the tail of each entry made from text was dragged to
        // (#4856): a list of `(x, y)`, entry `k`'s its `k`-th, saved, so a
        // reload keeps it; no prop an author names.
        rowTails: by_planner { private, written_by_action, expr_of: rowTails },
    }
    list {
        names: [vectors],
        item: vector,
        entry_coords: [x, y], max_by: maxNumber, entries: children,
        rendered: true,
    }
    alternate_names {
        numComponents: numVectors,
        numValues: numVectors,
        numItems: numVectors,
    }
    // Whether a renderer shows the entries separated by commas.
    presentation { asList }
    attributes {
        maxNumber: Literal(f64::INFINITY),
    }
    params { ROW_TAILS }
    children: List,
    planner: Plan(plan),
}

/// Plans the list from its children, as a point list's (each piece of
/// text a displacement given by the list, each reference or element
/// child the displacement it names), at most `maxNumber`. A piece in
/// angle brackets (`⟨1,2⟩`) is a tuple, as in parentheses; one that is an
/// array or a set (`[5,6]`) is no coordinates: a blank vector, with
/// `doenet-i0053` at the list, as the current core.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let pieces = attrs.children;
    let max = attrs.maxNumber?;
    let mut entries: Vec<Option<GivenPoint>> = Vec::new();
    for piece in &pieces {
        // One a conditional shows at times is no item while it doesn't
        // (CHOICES-1.8), and a list of vectors has no live length: refused,
        // not shown always.
        if ctx.shown_at_times(std::slice::from_ref(piece)).is_some() {
            return Err(crate::error::Error::Unsupported(
                "a vector that a <conditionalContent> shows at times, in a list of vectors: give the <conditionalContent> an <else>"
                    .into(),
            ));
        }
        let piece = match piece {
            ListPiece::Text(text) => {
                let trimmed = text.trim();
                let inner = |open: char, close: char| {
                    trimmed
                        .strip_prefix(open)
                        .and_then(|t| t.strip_suffix(close))
                };
                if let Some(inner) = inner('⟨', '⟩') {
                    ListPiece::Text(format!("({inner})"))
                } else {
                    piece.clone()
                }
            }
            other => other.clone(),
        };
        entries.extend(
            super::list_points(ctx, vec![piece], f64::INFINITY)?
                .into_iter()
                .map(Some),
        );
    }
    // At most `maxNumber` (none past a NaN).
    if max < entries.len() as f64 {
        entries.truncate(if max < 1.0 { 0 } else { max.floor() as usize });
    }
    let n = entries.len();
    super::warn_of_dropped_entries(ctx, &pieces);
    ctx.element_rows(&pieces, n, true, &[]);
    let mut wiring = ElemWiring::with_list(ComponentType::VectorList, n);
    let list = entries
        .iter()
        .enumerate()
        .map(|(k, p)| match p {
            Some(p) => Wire::point_given(p, |j| GivenId::Children((2 * k + j) as u32)),
            None => [Wire::missing(), Wire::missing()],
        })
        .collect();
    wiring.set_list(list);
    // Saved state, drawn or not: a change to an entry's tail or head
    // through a reference moves it as a drag does (#5313).
    wiring.set_planned(Planned {
        rowTails: Wire::given_math(GivenId::Param(param::ROW_TAILS), None),
    });
    Ok(wiring)
}

impl ComponentType {
    /// The type of the row a list of points of this type holds for an
    /// entry (ADR 0041, decision 4), where it is no point: a list of
    /// vectors holds vectors.
    pub(crate) fn points_row_type(self) -> Option<ComponentType> {
        (self == ComponentType::VectorList).then_some(ComponentType::Vector)
    }

    /// The name after an entry of this type of list that is the entry
    /// itself, read and written as it: a vector list's entry is its
    /// `displacement` (#4378), whether the list holds its own pairs or is
    /// over a value (#2989).
    pub(crate) fn entry_itself(self) -> Option<&'static str> {
        matches!(
            self,
            ComponentType::VectorList | ComponentType::OverValueVectorList
        )
        .then_some("displacement")
    }
}

#[cfg(test)]
#[path = "vector_list.spec.rs"]
mod spec;
