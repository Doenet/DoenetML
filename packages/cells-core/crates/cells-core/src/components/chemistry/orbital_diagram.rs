//! `<orbitalDiagram>`: rows of boxes of electrons, as the current core's
//! `OrbitalDiagram.js`.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::sym::chemistry::{diagram_of_sugar, empty_diagram};

component! {
    /// `<orbitalDiagram labels="1s 2s">(u,d) (u)</orbitalDiagram>`: its
    /// `value` is the diagram as the current core holds it, the JSON of
    /// its rows (`[{"orbitalText":"1s","boxes":["U","D"]}, ...]`), held as
    /// one text, so two diagrams are equal when their texts are. Each
    /// piece of its text is a row, a tuple of boxes or one box, each `u`,
    /// `d`, `e` (empty) or a product of them; `labels` names the rows. A
    /// reference to another diagram, or to an orbital diagram input, is
    /// that diagram; so is an atom's `orbitalDiagram`
    /// (`<orbitalDiagram extend="$atom.orbitalDiagram"/>`). With nothing
    /// written it is one empty row.
    tags: ["orbitalDiagram"],
    flags: [copyable],
    text: Text(value),
    extend_value: Scalar(value),
    default_prop: value,
    props {
        value: by_planner { text, rendered },
    }
    attributes {
        labels: Text,
    }
    children: List,
    planner: Plan(plan),
}

/// Its value: a reference's diagram, or the constant its text and labels
/// make.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ComponentType::OrbitalDiagram);
    let value = match &attrs.children[..] {
        [ListPiece::Reference(p) | ListPiece::Element(p)] => match ctx.reference_type(*p)? {
            Some(ComponentType::OrbitalDiagram | ComponentType::OrbitalDiagramInput) => {
                Source::Flow(Flow::Alias(ctx.reference_prop(*p, "value")?)).into()
            }
            _ => return Err(unsupported()),
        },
        pieces => {
            let rows = pieces
                .iter()
                .map(|piece| match piece {
                    ListPiece::Text(text) => Ok(text.clone()),
                    _ => Err(unsupported()),
                })
                .collect::<Result<Vec<String>>>()?;
            let labels: Vec<String> = attrs
                .labels
                .as_deref()
                .unwrap_or("")
                .split_whitespace()
                .map(str::to_string)
                .collect();
            let diagram = if rows.is_empty() {
                empty_diagram()
            } else {
                diagram_of_sugar(&rows, &labels)
            };
            Wire::given_text(GivenId::Children(0), ctx.intern(&diagram))
        }
    };
    wiring.set_planned(Planned { value });
    Ok(wiring)
}

fn unsupported() -> Error {
    Error::Unsupported(
        "<orbitalDiagram> with content other than rows of boxes or one diagram".into(),
    )
}

#[cfg(all(test, feature = "testing"))]
#[path = "orbital_diagram.spec.rs"]
mod spec;
