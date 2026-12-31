//! Support for tests and benches: an independent oracle for the scheduled
//! program, helpers that turn DoenetML source into a document, DASTs built
//! in Rust, component specs (`spec!`), and the round trip of every
//! interactive cell.

pub mod dast;
#[cfg(feature = "testing")]
pub mod fuzz;
/// Changes to a document as a tree, for the fuzz targets.
pub mod mutate;
#[cfg(feature = "testing")]
pub mod reference;
#[cfg(feature = "testing")]
pub mod round_trip;
#[cfg(feature = "testing")]
pub mod spec;
#[cfg(feature = "testing")]
pub mod test_utils;

#[cfg(feature = "testing")]
pub use crate::build::coverage::{GraphEdges, graph_edges, uncovered};

#[cfg(feature = "testing")]
/// `f` of every item, computed on as many threads as the machine has
/// cores, returned in the items' order. A panic stops every thread taking
/// new items and is raised again here, the first by item order.
pub fn par_map<'a, T: Sync, R: Send>(items: &'a [T], f: impl Fn(&'a T) -> R + Sync) -> Vec<R> {
    use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    let threads = std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .min(items.len());
    let next = AtomicUsize::new(0);
    let failed = AtomicBool::new(false);
    let mut done: Vec<(usize, std::thread::Result<R>)> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut out = Vec::new();
                    while !failed.load(Ordering::Relaxed) {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(item) = items.get(i) else { break };
                        let r = catch_unwind(AssertUnwindSafe(|| f(item)));
                        failed.fetch_or(r.is_err(), Ordering::Relaxed);
                        out.push((i, r));
                    }
                    out
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().expect("a worker catches its panics"))
            .collect()
    });
    done.sort_by_key(|&(i, _)| i);
    done.into_iter()
        .map(|(_, r)| r.unwrap_or_else(|panic| resume_unwind(panic)))
        .collect()
}

#[cfg(feature = "testing")]
/// The compile of `dast`, checked as a load checks it.
pub fn compile(
    dast: &crate::dast::Dast,
) -> crate::Result<std::sync::Arc<crate::compile::Compiled>> {
    Ok(crate::compile::compile(
        dast.clone(),
        true,
        true,
        true,
        true,
        true,
        Default::default(),
    )?
    .compiled)
}

#[cfg(feature = "testing")]
/// Each constant port's range as the check's evaluator finds it (ADR
/// 0037), by (template, template slot): exact for a document constant.
pub fn constant_ranges(
    compiled: &crate::compile::Compiled,
) -> std::collections::HashMap<(u32, crate::build::TemplateSlot), crate::program::Range> {
    crate::compile::constant_ranges(compiled.view())
        .into_iter()
        .map(|(t, slot, r)| ((t.get(), slot), r))
        .collect()
}

#[cfg(feature = "testing")]
/// `compile`, with every value slot essential ([`LoadOptions::classify`](crate::LoadOptions::classify)
/// off).
pub fn compile_unclassified(
    dast: &crate::dast::Dast,
) -> crate::Result<std::sync::Arc<crate::compile::Compiled>> {
    Ok(crate::compile::compile(
        dast.clone(),
        true,
        false,
        true,
        true,
        true,
        Default::default(),
    )?
    .compiled)
}

#[cfg(feature = "testing")]
/// The value of the one-cell prop at `path` (`"c.radius"`), for a unit
/// test; panics when there is no such prop or it has several cells.
pub fn prop_value(doc: &crate::Document, path: &str) -> f64 {
    match spec::cells(doc, path)
        .unwrap_or_else(|e| panic!("{e}"))
        .as_slice()
    {
        [c] => doc.cells[c.index()],
        cs => panic!("{path}: {} cells, not one", cs.len()),
    }
}

#[cfg(feature = "testing")]
/// One unchecked tick requesting `value` for the one-cell prop at `path`.
/// Panics as `prop_value` does.
pub fn request_prop(doc: &mut crate::Document, path: &str, value: f64) -> crate::TickOutcome {
    let cell = match spec::cells(doc, path)
        .unwrap_or_else(|e| panic!("{e}"))
        .as_slice()
    {
        [c] => *c,
        cs => panic!("{path}: {} cells, not one", cs.len()),
    };
    doc.tick_unchecked(&[crate::Request { cell, value }])
}

#[cfg(feature = "testing")]
/// Requests on any cells, inverted as [`Document::request`](crate::document::Document::request) inverts them,
/// without the check that each is an input's. It still writes only
/// essential cells.
pub fn request_unchecked(
    doc: &mut crate::Document,
    requests: &[crate::Request],
) -> crate::TickOutcome {
    doc.tick_unchecked(requests)
}

#[cfg(feature = "testing")]
/// The essential cells saved state cannot name: hidden ports holding no
/// shared state, as `key (hidden slot k)`.
pub fn unsaved_essentials(doc: &crate::Document) -> Vec<String> {
    let mut out: Vec<String> = doc
        .structure
        .essential_keys
        .iter()
        .filter(|&&(key, prop)| doc.loaded.keys.prop_key(key, prop).is_none())
        .map(|&(key, prop)| {
            format!(
                "{} {} (hidden slot {})",
                doc.loaded.keys.key_type(key).tag(),
                doc.loaded.keys.key_text(key),
                prop
            )
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

#[cfg(feature = "testing")]
/// What a student sees of one input: its interactive props' values as text, the
/// points among them, and the bounds of the graph it is in, as the author set
/// them.
#[derive(Debug, Clone, PartialEq)]
pub struct InputState {
    /// Each interactive prop's name and value as text, in prop order.
    pub values: Vec<(String, String)>,
    /// Each x/y pair among its props (`x` and `y`, `cx` and `cy`, ...), as a point.
    pub points: Vec<(f64, f64)>,
    /// The authored `[xmin, xmax, ymin, ymax]` of the graph it is in; None
    /// outside a graph, or for a graph itself.
    pub bounds: Option<[f64; 4]>,
}

#[cfg(feature = "testing")]
/// Every input of `doc` by its scope path and stable key, as `compiled`
/// (the document's compile) keys its elements.
pub fn inputs(
    doc: &crate::Document,
    compiled: &crate::Compiled,
) -> std::collections::BTreeMap<String, InputState> {
    use crate::ValueType;

    let t = &doc.components;
    let mut out = std::collections::BTreeMap::new();
    for (full_key, c, names) in keyed_inputs(doc, compiled) {
        let ty = doc.component_type(c);
        let text = |cell: crate::CellIdx| match doc.value_types[cell.index()] {
            ValueType::Number => format!("{:?}", doc.cells[cell.index()]),
            ValueType::Text => doc.text_value(cell),
            ValueType::Math => doc.math_text(cell),
        };
        let values = names.iter().map(|(n, c)| (n.clone(), text(*c))).collect();
        let value = |name: &str| {
            names
                .iter()
                .find(|(n, _)| n == name)
                .map(|&(_, c)| doc.cells[c.index()])
        };
        let mut points = Vec::new();
        for (n, _) in &names {
            let partner = match n.as_str() {
                "cx" => Some("cy".to_string()),
                n => n.strip_prefix('x').map(|rest| format!("y{rest}")),
            };
            if let Some(p) = partner
                && let (Some(x), Some(y)) = (value(n), value(&p))
            {
                points.push((x, y));
            }
        }
        let mut a = t.parent[c.index()];
        while a != crate::CompIdx::NONE && doc.component_type(a).graph_bounds().is_none() {
            a = t.parent[a.index()];
        }
        let bounds = (a != crate::CompIdx::NONE && ty.graph_bounds().is_none()).then(|| {
            let g = doc.comp_cells(a);
            // Each bound as the author set it.
            let author = |pi: usize| {
                let cell = g[pi].index();
                if doc.essentials().contains(&cell) {
                    doc.structure.essential_defaults[cell - doc.n_const]
                } else {
                    doc.cells[cell]
                }
            };
            doc.component_type(a)
                .graph_bounds()
                .expect("a graph")
                .map(author)
        });
        out.insert(
            full_key,
            InputState {
                values,
                points,
                bounds,
            },
        );
    }
    out
}

#[cfg(feature = "testing")]
/// The cell of every interactive prop of every input of `doc`, by the
/// input's key as [`inputs`] gives it and the prop's name: what a request
/// on that input writes (ADR 0148's session check).
pub fn input_cells(
    doc: &crate::Document,
    compiled: &crate::Compiled,
) -> std::collections::BTreeMap<(String, String), crate::CellIdx> {
    keyed_inputs(doc, compiled)
        .into_iter()
        .flat_map(|(key, _, names)| {
            names
                .into_iter()
                .map(move |(prop, cell)| ((key.clone(), prop), cell))
        })
        .collect()
}

#[cfg(feature = "testing")]
/// Every input of `doc` with its key (scope path and stable key), its
/// component, and its interactive props' names and cells.
#[allow(clippy::type_complexity)]
fn keyed_inputs(
    doc: &crate::Document,
    compiled: &crate::Compiled,
) -> Vec<(String, crate::CompIdx, Vec<(String, crate::CellIdx)>)> {
    let mut key_of = std::collections::HashMap::new();
    for t in &compiled.plans.templates {
        for (el, sealed) in t.elems.iter().zip(&t.sealed.elems) {
            if el.node != crate::dast::NodeId::NONE {
                key_of.insert(
                    el.node,
                    compiled.plans.keys.key_text(sealed.key).to_string(),
                );
            }
        }
    }
    let t = &doc.components;
    let mut out = Vec::new();
    for c in crate::CompIdx::below(doc.n_components()) {
        let ty = doc.component_type(c);
        let cells = doc.comp_cells(c);
        let node = t.dast_node[c.index()];
        let Some(key) = key_of.get(&node) else {
            continue;
        };
        // An anchor with no graph above it is a constant, no state (ADR 0047).
        let anchors = ty.anchor_props().unwrap_or_default();
        let names: Vec<(String, crate::CellIdx)> = (0..cells.len())
            .filter(|&pi| ty.is_input_prop(cells.len(), pi))
            .filter(|&pi| !anchors.contains(&pi) || doc.is_essential(cells[pi]))
            .filter_map(|pi| {
                Some((
                    doc.components
                        .shape(c)
                        .prop_name(cells.len(), pi)?
                        .into_owned(),
                    cells[pi],
                ))
            })
            .collect();
        if names.is_empty() {
            continue;
        }
        let scope = doc.scope_path_text(t.scope[c.index()]);
        out.push((format!("{scope}{key}"), c, names));
    }
    out
}

#[cfg(feature = "testing")]
/// Whether `cell` is written by a [`SymKind::InstantiateBlank`]: a lowered
/// math's expression, a number that holds a display handle while the value
/// is missing (ADR 0046).
///
/// [`SymKind::InstantiateBlank`]: crate::program::SymKind::InstantiateBlank
fn shows_blank(doc: &crate::Document, cell: crate::CellIdx) -> bool {
    doc.program
        .producer_of(cell)
        .and_then(|i| doc.program.sym_kind(&doc.program.instrs[i.index()].op))
        .is_some_and(|k| matches!(k, crate::program::SymKind::InstantiateBlank { .. }))
}

#[cfg(feature = "testing")]
/// Whether `pruned` ([`LoadOptions::prune`](crate::LoadOptions::prune) on) and `full` (off), the same
/// document after the same ticks, agree on every prop whose cell is live in
/// `pruned`. Returns the first disagreement, as `type.prop of component`.
pub fn live_cells_agree(full: &crate::Document, pruned: &crate::Document) -> Result<(), String> {
    use crate::program::ValueType;
    if full.n_components() != pruned.n_components() {
        return Err(format!(
            "{} components unpruned, {} pruned",
            full.n_components(),
            pruned.n_components()
        ));
    }
    for c in crate::CompIdx::below(pruned.n_components()) {
        let (fc, pc) = (full.comp_cells(c), pruned.comp_cells(c));
        for (pi, (&f, &p)) in fc.iter().zip(pc).enumerate() {
            if !pruned.is_live(p) {
                continue;
            }
            let same = match pruned.value_types[p.index()] {
                ValueType::Math => full.math_text(f) == pruned.math_text(p),
                ValueType::Text => full.text_value(f) == pruned.text_value(p),
                ValueType::Number => {
                    let (a, b) = (full.cells[f.index()], pruned.cells[p.index()]);
                    a == b
                        || (a.is_nan() && b.is_nan())
                        // A lowered math's expression (ADR 0046) is a
                        // number cell that holds, while the value is
                        // missing, a handle for its display alone: the two
                        // loads number their handles apart, so what agrees
                        // is the math they show.
                        || (shows_blank(full, f)
                            && shows_blank(pruned, p)
                            && full.math_text(f) == pruned.math_text(p))
                }
            };
            if !same {
                let ty = pruned.component_type(c);
                return Err(format!(
                    "{}.{} of component {c}: {} unpruned, {} pruned",
                    ty.tag(),
                    pruned
                        .components
                        .shape(c)
                        .prop_name(pc.len(), pi)
                        .unwrap_or_default(),
                    full.cells[f.index()],
                    pruned.cells[p.index()]
                ));
            }
        }
    }
    Ok(())
}

/// Whether a reader sees the same document whether or not the load left out
/// what nothing reads ([`LoadOptions::prune`](crate::LoadOptions::prune)):
/// the viewer's load does, and most tests' doesn't. The two views agree on
/// every element, and the pruned one's reads no value its load didn't keep:
/// the view reads one that may not be kept by `Reader::kept`, and says what
/// stands for it. What the view sends of a drawn component is `rendered` in
/// the component's table, or given ([`SentIfGiven`](crate::components::SentIfGiven)).
#[cfg(feature = "testing")]
pub fn views_agree(full: &crate::Document, pruned: &crate::Document) -> Result<(), String> {
    use crate::view::{DisplayFlags, View, unkept};
    let view = |doc: &crate::Document| {
        let root = View::new(
            doc,
            DisplayFlags::default(),
            std::collections::HashMap::new(),
        )
        .tree(doc);
        serde_json::to_value(root).expect("a view is JSON")
    };
    let shown = view(full);
    unkept::take();
    let shown_pruned = view(pruned);
    if let Some(at) = unkept::take().first() {
        return Err(format!(
            "the view reads, at {at}, a value the pruned load doesn't keep"
        ));
    }
    first_difference(&shown, &shown_pruned, "")
        .map_or(Ok(()), |d| Err(format!("pruning changed the view: {d}")))
}

/// Where two JSON values first differ, and what each has there.
#[cfg(feature = "testing")]
fn first_difference(a: &serde_json::Value, b: &serde_json::Value, at: &str) -> Option<String> {
    use serde_json::Value;
    let null = Value::Null;
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => x
            .keys()
            .chain(y.keys().filter(|k| !x.contains_key(*k)))
            .find_map(|k| {
                let (p, q) = (x.get(k).unwrap_or(&null), y.get(k).unwrap_or(&null));
                first_difference(p, q, &format!("{at}.{k}"))
            }),
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => (x.iter().zip(y).enumerate())
            .find_map(|(i, (p, q))| first_difference(p, q, &format!("{at}.{i}"))),
        _ if a == b => None,
        _ => Some(format!("{at} is {a} unpruned, {b} pruned")),
    }
}

#[cfg(feature = "testing")]
#[cfg(test)]
mod tests {
    use super::par_map;

    /// A math boxed by a reference path too deep shows the blank through
    /// a display handle each load numbers its own way: the loads agree.
    #[test]
    fn a_lowered_math_showing_the_blank_agrees_pruned_and_not() {
        use crate::testing::test_utils::{load, load_unpruned};
        for src in [
            r#"<solveEquations name="s">x^2=1</solveEquations><math>$s.solutions[1].x</math>"#,
            r#"<point name="a"/><math>$a.x.y</math>"#,
        ] {
            let (full, pruned) = (load_unpruned(src).unwrap(), load(src).unwrap());
            assert_eq!(super::live_cells_agree(&full, &pruned), Ok(()), "{src}");
        }
    }

    #[test]
    fn par_map_keeps_the_items_order() {
        let items: Vec<u64> = (0..200).collect();
        // Uneven work, so the threads finish out of order.
        let out = par_map(&items, |&i| {
            std::thread::sleep(std::time::Duration::from_micros((200 - i) * 20));
            i * i
        });
        assert_eq!(out, items.iter().map(|i| i * i).collect::<Vec<_>>());
        assert!(par_map(&[] as &[u64], |&i| i).is_empty());
    }

    #[test]
    fn par_map_raises_the_first_panic_by_item_order() {
        let items: Vec<u32> = (0..64).collect();
        let panic = std::panic::catch_unwind(|| {
            par_map(&items, |&i| {
                if i == 10 || i == 40 {
                    panic!("item {i}");
                }
            })
        })
        .unwrap_err();
        assert_eq!(panic.downcast_ref::<String>().unwrap(), "item 10");
    }
}
