//! What a drag of a shape may move (ADR 0070): its `draggable`, and the
//! flag of its parts (`verticesDraggable`, `endpointsDraggable`), each a
//! 0/1 cell the renderer reads and the core API checks before it takes a
//! request on the shape (`Built::drag_flag`, ADR 0120). No cell is held
//! by them: an input bound to a shape still writes it, as in the current
//! core, where only the move actions read them.

use crate::compile::api::*;

/// The two flags' wires: `draggable` as given, true by default; the
/// parts' flag as given, else an alias of `draggable_port`, so the parts
/// follow the shape, as the current core defaults them.
/// One a conditional gives is read as not written while that shows nothing
/// (#5716).
pub(super) fn flags(
    ctx: &mut PlanCtx<'_, '_>,
    draggable: Source,
    draggable_attr: Attr,
    parts: Option<Source>,
    parts_attr: Attr,
    draggable_port: Port,
) -> [Wire; 2] {
    let parts = ctx.or_default(parts, Arg::Own(draggable_port));
    [
        Wire::scalar(draggable, GivenId::Attr(draggable_attr, 0)),
        Wire::attr(parts_attr, parts).unwrap_or_else(|| Wire::own(draggable_port)),
    ]
}
