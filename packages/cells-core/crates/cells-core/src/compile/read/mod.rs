//! Reading the source, which several stages run (ADR 0031, "Code more than
//! one stage runs"): the methods of [`Reader`], the source and what
//! outlining settled, read-only, writing only the [`Arenas`] they are
//! handed. In reading order:
//!
//! - [`reader`]: [`Reader`] and [`Arenas`] themselves;
//! - [`source`]: an element's literal attributes and its children;
//! - [`holds`]: what a wrapper or a branch holds, and whether that is one;
//! - [`values`]: a value planned from its source text;
//! - [`maths`]: math text, tokenized, its `$ref`s planned, parsed;
//! - [`points`]: a point-list attribute's points;
//! - [`refs`]: reference plans, a name looked up through the template
//!   scopes and a `$a.b[k].c` path;
//! - [`entries`]: what a reference with a written index names nothing of;
//! - [`flat_path`]: a path as the language server writes it, followed
//!   through the name table for an analysis (ADR 0120, Decision 7);
//! - [`rebase`]: a record read from another template, through a path;
//! - [`answer`]: what outlining and planning read of an `<answer>`;
//! - [`types`]: every element's and reference's author type (ADR 0076);
//! - [`value_elems`]: an element written where a value is read (ADR 0113).
//! - [`written`]: well-formedness on written entries (ADR 0105 §3).
//!
//! An element's record, which parsing reads with them, is
//! [`record`](super::ir::record), beside the type it makes.

mod answer;
// markup-text group
mod doenetml;
pub(crate) use doenetml::written_doenetml;
mod entries;
mod flag_param;
mod flat_path;
mod holds;
mod maths;
// structure-pages group
mod module_attrs;
mod points;
pub(crate) use points::repeat_beside_points;
pub(in crate::compile) use points::{
    CollectPoints, PointDims, collect_as_points, goes_by_index, live_points, not_coordinates_error,
    points_in_a_math,
};
mod reader;
mod rebase;
mod refs;
pub(in crate::compile) use answer::IterationRecord;
pub(crate) use refs::names_responses;
pub(in crate::compile) use refs::{
    ItemMade, Written, is_names_nothing, part_of_a_choice, response_names, same_index,
};
pub(in crate::compile) mod same_as;
mod source;
pub(in crate::compile) use source::{
    PanelsIn, is_drawn_with_a_tail, read_as_entries, written_number,
};
mod types;
mod value_elems;
pub(in crate::compile) mod values;
mod vector_math;
mod written;

pub(in crate::compile) use super::ir::expr::spelled;
pub(in crate::compile) use answer::{AnswerType, AwardForm, TEXT_READS, ValueKey};
pub(in crate::compile) use flag_param::FlagParam;
pub(in crate::compile) use flat_path::Place;
pub(crate) use maths::Numbers;
pub(in crate::compile) use maths::{
    boolean_as_number, list_as_one_value, list_in_math, not_a_boolean, note_brackets,
};
pub(in crate::compile) use maths::{infinite_end_written, no_value_in_math};
pub(in crate::compile) use reader::{Arenas, Reader, SourceReader, StyleFallback, WrittenAt};
pub(in crate::compile) use rebase::{Rewriter, enters_template, respelled};
pub(in crate::compile) use refs::{
    GridLines, is_index_expr, named_entry, names_an_entry, names_grid_cells, names_grid_place,
    record_read,
};
pub(in crate::compile) use source::{Description, description_name};
pub(in crate::compile) use types::Typed;
pub(in crate::compile) use value_elems::shows_notation;
pub(crate) use values::ValueKind;
pub(in crate::compile) use values::{joined_kind, literals_kind};
pub(in crate::compile) use values::{literal_value, scientific_literal};
