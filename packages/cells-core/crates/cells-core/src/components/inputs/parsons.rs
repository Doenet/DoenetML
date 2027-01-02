//! `<parsons>`, `<block>` and `<anyOrder>`: a Parsons problem, whose
//! blocks a student drags from a shuffled column into a solution column in
//! order, and indents.
//!
//! The arrangement is the blocks' own state, as a `<choice>`'s
//! `selectedRank` is its own (ADR 0077, amended): each `<block>` holds the
//! row of the solution column it sits in (`solutionRow`, 0 for none) and
//! its indent there (`solutionIndent`), essential cells the problem's
//! `updateArrangement` writes. A row no block sits in is a row the student
//! left empty, as the current core's `allSolutionOrder` keeps a 0. The
//! problem reads the column off its blocks' rows, sorted
//! (`solutionOrder`, `solutionIndents`), and grades it with
//! [`Reduction::ParsonsCredit`] over the segment of each block placed: an
//! `<anyOrder>`'s blocks one segment, every other block one of its own,
//! numbered in the order the author wrote them, a distractor 0. That is
//! structure, settled when compiled.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::document::{ActionView, CompIdx};
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::{Reduction, VecOp};
use crate::tick::Request;

/// The most blocks of a `<parsons>`: its credit reads two cells a block
/// (where each place's block sorts, and its score), and a vector
/// operator reads at most [`crate::limits::MAX_VEC_IN`]; a problem of
/// more is refused (#4926). Each block takes about two dozen ports, well
/// within [`crate::limits::MAX_PORTS`].
pub(crate) const MAX_BLOCKS: usize = crate::limits::MAX_VEC_IN / 2;

/// A solution column holds at most this many rows (blocks and the rows a
/// student left empty) per block, as in the current core, so a stray
/// action cannot store an unbounded arrangement.
const MAX_ROWS_PER_BLOCK: usize = 3;

/// The layouts of a `<parsons>`, the first its default.
const LAYOUTS: &[&str] = &["vertical", "horizontal"];

component! {
    /// `<parsons>`: blocks a student arranges into a solution column
    /// (see the module). `initialOrder` is the order the blocks start in,
    /// drawn at load from the seed unless `shuffle="false"`;
    /// `solutionOrder` and `solutionIndents` are the blocks in the
    /// solution column, top to bottom (1-based, as authored), and their
    /// indents, each a capped list of `numBlocks` entries, the missing
    /// value past `numBlocksInSolution`, which is the length a reference
    /// reads (#4927). `correct` says whether the column
    /// holds exactly the blocks of a solution in an order and indent it
    /// accepts, and `partialCredit` (1 exactly when correct) how close it
    /// is. `$p` is the problem itself, read through its props (D46).
    tags: ["parsons"],
    flags: [container, worked],
    // A problem with no label and no short description is reported
    // (DIAGNOSTICS-1.3, #5244).
    needs: Label,
    sequence: [initialOrder, solutionOrder, solutionIndents]
        live [initialOrder: numBlocks, solutionOrder: numBlocksInSolution, solutionIndents: numBlocksInSolution],
    props {
        numBlocks: by_planner,
        numBlocksNeeded: by_planner,
        numBlocksInSolution: by_planner { rendered },
        shuffle: by_planner { boolean },
        layout: by_planner { text, rendered },
        horizontalAlign: choice(&["left", "center", "right"]) { rendered },
        indentationGraded: by_planner { boolean, rendered },
        maxIndent: by_planner { rendered, read_by_action },
        solutionTooShort: by_planner { boolean },
        solutionTooLong: by_planner { boolean },
        correct: by_planner { boolean },
        partialCredit: by_planner,
        // Whether a student changed it: the bridge writes 1 with a
        // student's write (ADR 0094), and so does `updateArrangement`.
        valueChanged: by_planner { interactive, boolean },
        // Attributes read back as the current core shows them (ADR 0124).
        labelPosition: echo_choice(&["start", "end"]),
        // Its label as text (INHERITANCE-1.9; `plan_label`).
        label: display { text },
        labelIsName: echo("false"),
        // Whether the reader's focus is in it: written by its
        // `focusChanged`, never saved (`Document::save_state`).
        focused: by_planner { written_by_action, boolean },
    }
    alternate_names {
        immediateValueChanged: valueChanged,
        // What the current core records when its answer is submitted.
        valueToRecordOnSubmit: solutionOrder,
    }
    attributes {
        shuffle: Flag(true),
        layout: Choice(LAYOUTS),
        maxIndent: Value,
    }
    actions { updateArrangement: arrange, focusChanged: crate::components::inputs::focus_changed [Edit] }
    params { VALUE_CHANGED, FOCUSED }
    planner: Plan(plan),
}

/// `<block>`: its definition and its planner.
pub(crate) mod block {
    use crate::compile::api::*;
    use crate::components::ComponentType;
    use crate::components::define::*;
    use crate::error::Result;

    component! {
        /// `<block>`: one draggable block of a `<parsons>`, a container of
        /// what it shows. `indent` is its indent in a solution (0 by
        /// default), `distractor` whether it belongs in none, and `text` its
        /// content as text. `solutionRow` and `solutionIndent` are where a
        /// student put it: the row of the solution column, from 1, 0 for not
        /// in it, and its indent there, essential state its problem's
        /// `updateArrangement` writes.
        tags: ["block"],
        flags: [container],
        props {
            indent: by_planner,
            distractor: by_planner { boolean },
            text: by_planner { text },
            solutionRow: by_planner { written_by_action, rendered },
            solutionIndent: by_planner { written_by_action, rendered },
        }
        attributes {
            indent: Value,
            distractor: Bool(false),
        }
        params { SOLUTION_ROW, SOLUTION_INDENT }
        planner: Plan(plan),
    }

    /// Its indent (rounded, 0 when not given), whether it is a distractor, its
    /// text, and where a student put it: essential, 0 at first. A block
    /// outside a `<parsons>` is reported, and an empty one.
    pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let attrs = Attrs::of(ctx.record());
        if ctx.enclosing_type() != Some(ComponentType::Parsons) {
            ctx.warn(
                "doenet-w0259",
                "A `<block>` must be a child of `<parsons>`, or of an `<anyOrder>` inside one.",
            );
        }
        let mut wiring = ElemWiring::of(ComponentType::Block);
        let text = match ctx.children_joined(&mut wiring)? {
            Some(source) => Wire::from(source),
            None => Wire::absent(),
        };
        if !ctx.has_content() {
            ctx.warn(
                "doenet-w0264",
                "A `<block>` has no content, so a student sees an empty block.",
            );
        }
        // An indent its problem's `maxIndent` doesn't allow, which a
        // student could never give it: an error at it, read as not written
        // (DIAGNOSTICS-2.8, #5234).
        let literal = |text: Option<Option<String>>| {
            text.flatten()
                .and_then(|t| t.trim().parse::<f64>().ok())
                .map(f64::round)
        };
        let parsons = |ty| ty == ComponentType::Parsons;
        let max = literal(ctx.enclosing_attr(parsons, "maxIndent")).filter(|m| *m >= 0.0);
        let horizontal = ctx
            .enclosing_attr(parsons, "layout")
            .flatten()
            .is_some_and(|l| l.trim().eq_ignore_ascii_case("horizontal"));
        let given = attrs
            .indent
            .as_ref()
            .and_then(|s| ctx.source_text(s))
            .and_then(|t| t.trim().parse::<f64>().ok())
            .map(f64::round);
        let refused = !attrs.distractor
            && !horizontal
            && given.is_some_and(|i| i < 0.0 || max.is_some_and(|m| i > m));
        if refused && let Some(i) = given {
            let max = max.map_or_else(|| "?".to_string(), |m| m.to_string());
            ctx.error_at_attribute(
                "indent",
                "doenet-w0257",
                &format!("A `<block>` has indent {i}, but a student can only indent from 0 to {max}, so this problem cannot be solved. Change the block's `indent` or the `maxIndent` of the `<parsons>`."),
                &[("indent", i.to_string()), ("maxIndent", max)],
            );
        }
        let indent = match attrs.indent {
            Some(source) if !refused => {
                let given = wiring.hidden(source);
                Wire::computed(OpSpec::Round, vec![given])
            }
            _ => Wire::constant(0.0),
        };
        wiring.set_planned(Planned {
            indent,
            distractor: Wire::constant(if attrs.distractor { 1.0 } else { 0.0 }),
            text,
            solutionRow: Wire::param(param::SOLUTION_ROW, 0.0),
            solutionIndent: Wire::param(param::SOLUTION_INDENT, 0.0),
        });
        Ok(wiring)
    }
}

/// `<anyOrder>`: inside a `<parsons>`, blocks that must sit together in a
/// solution, in any order among themselves. A container looked through,
/// as a `<group>` is; its problem reads which blocks are in it.
pub(crate) mod any_order {
    use crate::components::define::*;

    component! {
        /// A rendered container with no props of its own, looked through.
        tags: ["anyOrder"],
        flags: [container],
        structure: Transparent,
        planner: Props,
    }
}

/// The position of a block's `solutionRow`.
const SOLUTION_ROW: usize = BlockProps::AT.solutionRow;
/// The position of a block's `solutionIndent`.
const SOLUTION_INDENT: usize = BlockProps::AT.solutionIndent;

use block::{Attrs as BlockAttrs, Props as BlockProps};

/// What one `<block>` is to its problem, as compiled.
struct BlockInfo {
    /// Its ports.
    inner: Inner,
    /// Whether it is a distractor.
    distractor: bool,
    /// Whether it writes `indent`, and the literal it writes.
    indent: Option<Option<f64>>,
    /// The `<anyOrder>` it sits in, by place.
    group: Option<usize>,
    /// Its content, when that is text alone, white space collapsed.
    text: Option<String>,
}

/// The blocks among the problem's children and its `<anyOrder>`s', each
/// block's segment, and the shuffled start, the column read off the
/// blocks' rows and its grade (see the module).
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let reached = ctx.children_through(|ty| ty == ComponentType::AnyOrder);
    super::matching::refuse_made_items(&reached, "block")?;
    // Each warning about one block or one `<anyOrder>` is at it
    // (parsons.diagnostics, #5243).
    for r in reached
        .iter()
        .filter(|r| r.ty == ComponentType::AnyOrder && r.depth > 0)
    {
        ctx.warn_at_child(
            &r.inner,
            "doenet-w0258",
            |_| "An `<anyOrder>` cannot be nested inside another `<anyOrder>`.".into(),
            &[],
        );
    }
    // The `<anyOrder>`s by place, as a block's `group` counts them.
    let groups: Vec<Inner> = (reached.iter())
        .filter(|r| r.ty == ComponentType::AnyOrder)
        .map(|r| r.inner)
        .collect();
    // A child it doesn't take does nothing, a warning at it, as the
    // current core gives (DIAGNOSTICS-2.1, #4928).
    for r in reached.iter().filter(|r| r.depth == 0) {
        let tag = r.ty.tag();
        // What a group or a repeat puts there is its own (#4925).
        let taken = matches!(r.ty, ComponentType::Block | ComponentType::AnyOrder)
            || matches!(tag, "label" | "description" | "shortDescription" | "setup")
            || r.ty.structure_kind().is_some();
        if !taken {
            // At it, one each (parsons.diagnostics, #5243).
            let children = format!("`<{tag}>`");
            ctx.warn_at_child(
                &r.inner,
                "doenet-w0107",
                |_| format!("Invalid children for `<parsons>`: Found invalid children: {children}"),
                &[
                    ("componentType", "parsons".into()),
                    ("children", children.clone()),
                    ("rowOfTabular", "false".into()),
                ],
            );
        }
    }
    let blocks: Vec<BlockInfo> = reached
        .iter()
        .filter(|r| r.ty == ComponentType::Block)
        .map(|r| {
            let (distractor, indent) = match &r.record {
                Some(record) => {
                    let a = BlockAttrs::of(record);
                    let literal = a.indent.as_ref().map(|s| {
                        ctx.source_text(s)
                            .and_then(|t| t.trim().parse::<f64>().ok())
                            .map(f64::round)
                    });
                    (a.distractor, literal)
                }
                None => (false, None),
            };
            BlockInfo {
                inner: r.inner,
                distractor,
                indent,
                group: r.within,
                text: ctx.child_literal_text(r.inner.elem()),
            }
        })
        .collect();
    let n = blocks.len();
    if n > MAX_BLOCKS {
        return Err(Error::Unsupported(format!(
            "<parsons> of more than {MAX_BLOCKS} blocks"
        )));
    }
    let horizontal = attrs.layout == Some("horizontal");
    let indent_given = blocks.iter().any(|b| b.indent.is_some());
    let graded = indent_given && !horizontal;
    diagnose(ctx, &blocks, &groups, horizontal, indent_given);

    // Each block's segment: an `<anyOrder>`'s solution blocks one, each
    // other solution block one of its own, a distractor 0.
    let mut segments = Vec::with_capacity(n);
    let mut segment = 0usize;
    let mut last_group: Option<usize> = None;
    for b in &blocks {
        if b.distractor {
            segments.push(0.0);
            continue;
        }
        if b.group.is_none() || b.group != last_group {
            segment += 1;
        }
        last_group = b.group;
        segments.push(segment as f64);
    }
    let needed = blocks.iter().filter(|b| !b.distractor).count();

    let mut wiring = ElemWiring::with_list(ComponentType::Parsons, n);
    let port = |wiring: &mut ElemWiring, b: &BlockInfo, p: Port| wiring.hidden(b.inner.port(p));
    let rows: Vec<Port> = blocks
        .iter()
        .map(|b| port(&mut wiring, b, BlockProps::PORTS.solutionRow))
        .collect();
    let placed_indents: Vec<Port> = blocks
        .iter()
        .map(|b| port(&mut wiring, b, BlockProps::PORTS.solutionIndent))
        .collect();
    let indents: Vec<Port> = blocks
        .iter()
        .map(|b| port(&mut wiring, b, BlockProps::PORTS.indent))
        .collect();

    // The order the blocks start in.
    let shuffle = match attrs.shuffle {
        Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) => v != 0.0,
        _ => {
            return Err(Error::Unsupported(
                "<parsons shuffle> must be a literal: it decides the order drawn at load".into(),
            ));
        }
    };
    let mut initial: Vec<Wire> = Vec::with_capacity(n);
    if shuffle && n > 1 {
        let draw = wiring.draw(DrawOn {
            attrs: &[attr::shuffle],
            children: true,
            resample: None,
        });
        let mut args = vec![draw];
        args.extend((1..=n).map(|k| wiring.hidden(Source::constant(k as f64))));
        let ports = wiring.hidden_vector(VecOp::Shuffle { n: byte(n) }, args);
        initial.extend(ports.into_iter().map(Wire::own));
    } else {
        initial.extend((1..=n).map(|k| Wire::constant(k as f64)));
    }

    // The column: each block placed as its row then its place in one
    // number (`row * base + i`), one not placed past every one
    // (`key / 0`), sorted; the block at each row is the key mod `base`.
    let base = (n + 1) as f64;
    let mut placed = Vec::with_capacity(n);
    let mut keys = Vec::with_capacity(n);
    for (i, &row) in rows.iter().enumerate() {
        let is_placed = wiring.hidden(Source::op(OpSpec::Lt, vec![Arg::Const(0.0), Arg::Own(row)]));
        let scaled = wiring.hidden(Source::computed_k(OpSpec::Mul, row, base));
        let key = wiring.hidden(Source::computed_k(OpSpec::Add, scaled, (i + 1) as f64));
        keys.push(wiring.hidden(Source::computed(OpSpec::Div, vec![key, is_placed])));
        placed.push(is_placed);
    }
    let order: Vec<Port> = if n == 0 {
        Vec::new()
    } else {
        wiring
            .hidden_vector(
                VecOp::Sort {
                    n: byte(n),
                    decreasing: false,
                },
                keys,
            )
            .into_iter()
            .map(|key| {
                let block = wiring.hidden(Source::computed_k(OpSpec::Mod, key, base));
                wiring.hidden(Source::computed_k(OpSpec::ChoiceIndex, block, n as f64))
            })
            .collect()
    };
    let count: Wire = if n == 0 {
        Wire::constant(0.0)
    } else {
        Source::vector(
            VecOp::Reduce {
                op: Reduction::Sum,
                n: byte(n),
            },
            placed,
        )
        .into()
    };
    // What each place of the column holds, of the block there.
    let at_place = |wiring: &mut ElemWiring, place: Port, of: &[Port]| -> Port {
        let mut args = vec![place];
        args.extend(of.iter().copied());
        wiring.hidden(Source::computed(
            OpSpec::Vec(VecOp::Choose { n: byte(n) }),
            args,
        ))
    };
    let placed_indent: Vec<Port> = order
        .iter()
        .map(|&k| at_place(&mut wiring, k, &placed_indents))
        .collect();
    let segment_consts: Vec<Port> = segments
        .iter()
        .map(|&s| wiring.hidden(Source::constant(s)))
        .collect();
    let mut credit_args: Vec<Port> = order
        .iter()
        .map(|&k| at_place(&mut wiring, k, &segment_consts))
        .collect();
    for (k, &place) in order.iter().enumerate() {
        let score = if graded {
            let expected = at_place(&mut wiring, place, &indents);
            let ok = wiring.hidden(Source::computed(
                OpSpec::Eq,
                vec![placed_indent[k], expected],
            ));
            let half = wiring.hidden(Source::computed_k(OpSpec::Mul, ok, 0.5));
            wiring.hidden(Source::computed_k(OpSpec::Add, half, 0.5))
        } else {
            wiring.hidden(Source::constant(1.0))
        };
        credit_args.push(score);
    }
    let credit = if n == 0 {
        wiring.hidden(Source::constant(0.0))
    } else {
        wiring.hidden(Source::vector(
            VecOp::Reduce {
                op: Reduction::ParsonsCredit {
                    needed: byte(needed),
                },
                n: byte(2 * n),
            },
            credit_args,
        ))
    };

    // Its largest indent: `maxIndent` rounded, 0 for none (#5244), else
    // one more than the largest a block is given. A negative one is an
    // error at it, read as not written (DIAGNOSTICS-2.8, #5234); one a
    // value gives, read so while it is.
    let written = match attrs.maxIndent {
        Some(source) if source.literal().is_some_and(|v| v.round() < 0.0) => {
            let text = ctx.written_attr_text("maxIndent").unwrap_or_default();
            ctx.error_not_boxing(&Error::BadParameter {
                attr: "maxIndent".into(),
                text: text.trim().into(),
                wanted: crate::error::Wanted::NotNegative,
            });
            None
        }
        written => written,
    };
    let default = {
        {
            let largest = if n == 0 {
                wiring.hidden(Source::constant(0.0))
            } else {
                let most = wiring.hidden(Source::vector(
                    VecOp::Reduce {
                        op: Reduction::Max,
                        n: byte(n),
                    },
                    indents.clone(),
                ));
                wiring.hidden(Source::computed_k(OpSpec::Max, most, 0.0))
            };
            wiring.hidden(Source::computed_k(OpSpec::Add, largest, 1.0))
        }
    };
    let max_indent = match written {
        Some(source) => {
            let given = wiring.hidden(source);
            let rounded = wiring.hidden(Source::computed(OpSpec::Round, vec![given]));
            let valid = wiring.hidden(Source::op(
                OpSpec::Le,
                vec![Arg::Const(0.0), Arg::Own(rounded)],
            ));
            let which = wiring.hidden(Source::computed_k(OpSpec::Add, valid, 1.0));
            Source::computed(
                OpSpec::Vec(VecOp::Choose { n: 2 }),
                vec![which, default, rounded],
            )
        }
        None => Source::Flow(Flow::Alias(Arg::Own(default))),
    };

    let layout = ctx.intern(if horizontal { "horizontal" } else { "vertical" });
    let at = Props::PORTS;
    wiring.set_sequence("initialOrder", initial);
    wiring.set_sequence(
        "solutionOrder",
        order.iter().copied().map(Wire::own).collect(),
    );
    wiring.set_sequence(
        "solutionIndents",
        placed_indent.iter().copied().map(Wire::own).collect(),
    );
    wiring.set_planned(Planned {
        numBlocks: Wire::constant(n as f64),
        numBlocksNeeded: Wire::constant(needed as f64),
        numBlocksInSolution: count,
        shuffle: Wire::constant(if shuffle { 1.0 } else { 0.0 }),
        layout: Source::Leaf(Leaf::GivenText(Some(layout))).into(),
        indentationGraded: Wire::constant(if graded { 1.0 } else { 0.0 }),
        maxIndent: max_indent.into(),
        solutionTooShort: Source::computed_k(OpSpec::Lt, at.numBlocksInSolution, needed as f64)
            .into(),
        solutionTooLong: Source::op(
            OpSpec::Lt,
            vec![Arg::Const(needed as f64), Arg::Own(at.numBlocksInSolution)],
        )
        .into(),
        correct: Source::computed_k(OpSpec::Eq, credit, 1.0).into(),
        partialCredit: Wire::own(credit),
        valueChanged: Wire::param(param::VALUE_CHANGED, 0.0),
        focused: Wire::param(param::FOCUSED, 0.0),
    });
    Ok(wiring)
}

/// The authoring warnings that the structure settles, as the current
/// core's.
fn diagnose(
    ctx: &mut PlanCtx<'_, '_>,
    blocks: &[BlockInfo],
    any_orders: &[Inner],
    horizontal: bool,
    indent_given: bool,
) {
    let needed = blocks.iter().filter(|b| !b.distractor).count();
    if needed == 0 {
        ctx.warn(
            "doenet-w0255",
            "This `<parsons>` has no `<block>` that belongs in the solution, so it can never be marked correct. Add at least one `<block>` that is not a distractor.",
        );
    }
    // At the block, or the `<anyOrder>`, each is about (#5243).
    for b in blocks.iter().filter(|b| b.distractor && b.group.is_some()) {
        ctx.warn_at_child(
            &b.inner,
            "doenet-w0256",
            |_| "A distractor `<block>` inside `<anyOrder>` is treated as an ordinary distractor; `<anyOrder>` only groups blocks that belong in the solution.".into(),
            &[],
        );
    }
    if needed == 1 {
        ctx.warn(
            "doenet-w0263",
            "This `<parsons>` has only one `<block>` that belongs in the solution, so there is nothing for a student to put in order.",
        );
    }
    // An `<anyOrder>` holding a distractor is already reported.
    let mut groups: Vec<(usize, Option<usize>)> = Vec::new();
    for b in blocks {
        let Some(g) = b.group else { continue };
        let entry = match groups.iter_mut().find(|(id, _)| *id == g) {
            Some(e) => e,
            None => {
                groups.push((g, Some(0)));
                groups.last_mut().expect("pushed")
            }
        };
        entry.1 = if b.distractor {
            None
        } else {
            entry.1.map(|k| k + 1)
        };
    }
    for &(g, size) in &groups {
        let Some(at) = any_orders
            .get(g.wrapping_sub(1))
            .filter(|_| size.is_some_and(|k| k < 2))
        else {
            continue;
        };
        ctx.warn_at_child(
            at,
            "doenet-w0262",
            |_| "An `<anyOrder>` needs at least two blocks that belong in the solution; with fewer it has no effect.".into(),
            &[],
        );
    }
    // A block too long to arrange in a row, and two a student can't tell
    // apart unless together in one `<anyOrder>`: at the block, the later
    // of two, once a text (parsons.diagnostics, #4928).
    const MAX_HORIZONTAL_BLOCK_LENGTH: usize = 40;
    let mut reported: Vec<&str> = Vec::new();
    for (i, b) in blocks.iter().enumerate() {
        let Some(text) = b.text.as_deref().filter(|t| !t.is_empty()) else {
            continue;
        };
        let length = text.chars().count();
        if horizontal && length > MAX_HORIZONTAL_BLOCK_LENGTH {
            ctx.warn_at_child(
                &b.inner,
                "doenet-w0261",
                |_| format!("A `<block>` has {length} characters. Blocks longer than {MAX_HORIZONTAL_BLOCK_LENGTH} characters are hard to arrange when `layout` is `horizontal`; shorten it or use the vertical layout."),
                &[
                    ("length", length.to_string()),
                    ("max", MAX_HORIZONTAL_BLOCK_LENGTH.to_string()),
                ],
            );
        }
        let duplicate = blocks[..i].iter().any(|o| {
            o.text.as_deref() == Some(text)
                && (o.group.is_none() || o.group != b.group || o.distractor || b.distractor)
        });
        if duplicate && !reported.contains(&text) {
            reported.push(text);
            ctx.warn_at_child(
                &b.inner,
                "doenet-w0265",
                |_| format!("Two blocks have the same content ({text}), so a student cannot tell them apart and an answer that looks correct may be marked incorrect. Make them different, or put them next to each other inside an `<anyOrder>`."),
                &[("text", text.to_string())],
            );
        }
    }
    if horizontal && indent_given {
        ctx.warn(
            "doenet-w0260",
            "Indentation is not used when `layout` is `horizontal`, so the `indent` of the blocks was ignored.",
        );
    }
}

/// `updateArrangement`: a student's arrangement of the solution column,
/// `args` its rows top to bottom (each a block's place, from 1, or 0 for a
/// row left empty) and then as many indents, which marks the problem
/// changed (ADR 0094). As the current core, an arrangement that is not
/// one (rows and indents of different lengths, a block twice or none
/// such, an indent not finite, more than three rows a block) is ignored,
/// and so is any of a disabled problem; the empty rows after the last
/// block are dropped and each indent rounded and held from 0 to
/// `maxIndent`. Each block is requested its row and indent there, 0 and 0
/// for one not placed.
fn arrange(view: &ActionView<'_>, args: &[f64]) -> Vec<Request> {
    let at = Props::AT;
    if view.disabled() || !args.len().is_multiple_of(2) {
        return Vec::new();
    }
    let blocks = blocks_of(view);
    let n = blocks.len();
    let (order, indents) = args.split_at(args.len() / 2);
    let mut seen = vec![false; n + 1];
    let valid = order.len() <= MAX_ROWS_PER_BLOCK * n
        && indents.iter().all(|x| x.is_finite())
        && order.iter().all(|&i| {
            let ok = i.fract() == 0.0 && i >= 0.0 && i <= n as f64;
            ok && (i == 0.0 || !std::mem::replace(&mut seen[i as usize], true))
        });
    if !valid {
        return Vec::new();
    }
    let max_indent = view.value(at.maxIndent);
    let mut row = vec![0.0; n];
    let mut indent = vec![0.0; n];
    for (r, (&i, &x)) in order.iter().zip(indents).enumerate() {
        if i == 0.0 {
            continue;
        }
        let k = i as usize - 1;
        row[k] = (r + 1) as f64;
        indent[k] = x.round().max(0.0).min(max_indent);
    }
    let mut out: Vec<Request> = Vec::with_capacity(2 * n + 1);
    for (k, &b) in blocks.iter().enumerate() {
        out.push(view.request_of(b, SOLUTION_ROW, row[k]));
        out.push(view.request_of(b, SOLUTION_INDENT, indent[k]));
    }
    out.push(view.request(at.valueChanged, 1.0));
    out
}

/// The problem's blocks, in the order the author wrote them: its
/// `<block>` children and its `<anyOrder>`s'.
fn blocks_of(view: &ActionView<'_>) -> Vec<CompIdx> {
    let mut out = Vec::new();
    let mut stack: Vec<CompIdx> = view.children().collect();
    stack.reverse();
    while let Some(c) = stack.pop() {
        match view.type_of(c) {
            ComponentType::Block => out.push(c),
            ComponentType::AnyOrder => {
                let at = stack.len();
                stack.extend(view.children_of(c));
                stack[at..].reverse();
            }
            _ => {}
        }
    }
    out
}

#[cfg(all(test, feature = "testing"))]
#[path = "parsons.spec.rs"]
mod spec;
