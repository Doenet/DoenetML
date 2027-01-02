//! Which cells a document computes: the census of live cells over the
//! golden set and `sir.doenet`, the checks the compile's record must pass
//! at every count a student can reach, and that pruning, folding and
//! sharing change no value anything reads.

mod common;

use cells_core::{CellIdx, CompIdx};
use std::path::Path;

use cells_core::components::ComponentType;
use cells_core::testing::test_utils::{dast_json, load, repo_root};
use cells_core::testing::{live_cells_agree, par_map, request_unchecked};
use cells_core::{Document, LoadOptions, Request};

/// (name, source) of the golden set and `sir.doenet`.
fn documents() -> Vec<(String, String)> {
    let root = repo_root();
    let mut paths: Vec<_> = std::fs::read_dir(root.join("crates/cells-bench/golden"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "doenet"))
        .collect();
    paths.sort();
    paths.push(root.join("fixtures/sir.doenet"));
    paths
        .iter()
        .map(|p| {
            let name = Path::new(p).file_stem().unwrap().to_string_lossy();
            (name.into_owned(), std::fs::read_to_string(p).unwrap())
        })
        .collect()
}

const SEEDS: [u64; 4] = [0, 1, 2, 3];

/// `f` of every document at every seed, in parallel: each document's
/// results in seed order, by document.
fn at_every_seed<R: Send>(f: impl Fn(&str, &str, u64) -> R + Sync) -> Vec<(String, Vec<R>)> {
    let docs = documents();
    let jobs: Vec<(&str, &str, u64)> = docs
        .iter()
        .flat_map(|(name, src)| SEEDS.map(|seed| (name.as_str(), src.as_str(), seed)))
        .collect();
    let mut results = par_map(&jobs, |&(name, src, seed)| f(name, src, seed)).into_iter();
    docs.into_iter()
        .map(|(name, _)| (name, results.by_ref().take(SEEDS.len()).collect()))
        .collect()
}

fn load_seeded(src: &str, seed: u64, prune: bool) -> Document {
    let options = LoadOptions {
        seed,
        prune,
        ..Default::default()
    };
    Document::load(dast_json(src).as_bytes(), options)
        .unwrap()
        .0
}

/// What every build must hold, by the record and by its own walk: the
/// walk finds nothing live the record leaves out, and every output and
/// every essential cell is live. Returns how many cells the record keeps
/// that the walk does not.
fn check(doc: &Document, at: &str) -> usize {
    let walked = doc.live_cells_walked();
    let missed: Vec<CellIdx> = walked
        .iter()
        .copied()
        .filter(|&c| !doc.is_live(c))
        .collect();
    assert!(
        missed.is_empty(),
        "{at}: live by the walk, not the record: {missed:?}"
    );
    for c in doc.output_cells() {
        assert!(doc.is_live(c), "{at}: output cell {c} is not live");
    }
    for c in doc.essentials().map(CellIdx::from_index) {
        assert!(doc.is_live(c), "{at}: essential cell {c} is not live");
    }
    // Emit sizes the cells for what it keeps, the dead cell included: an
    // array that grew while numbering holds twice what it needs.
    assert_eq!(
        doc.memory_estimate().cells,
        doc.cells.len() * 8,
        "{at}: the cells outgrew what emit counted"
    );
    doc.live_cells().len() - walked.len()
}

/// Every build holds to what a cell depends on: what is live is closed
/// under what it needs, a cell's hold flags included, and a cell a
/// constant flag holds takes no request. Returns how many requests it
/// tried on such cells.
fn relations_hold(doc: &mut Document, at: &str) -> usize {
    for c in doc.live_cells() {
        for n in doc.program.needs(c).all() {
            assert!(
                doc.is_live(n),
                "{at}: live cell {c} needs {n}, which is dead"
            );
        }
    }
    let held_always: Vec<CellIdx> = doc
        .program
        .holds
        .iter()
        .filter(|(_, flags)| {
            flags
                .iter()
                .any(|&f| doc.is_const(f) && doc.cells[f.index()] != 0.0)
        })
        .map(|(c, _)| c)
        .collect();
    for &cell in &held_always {
        let before = doc.cells.clone();
        let v = doc.cells[cell.index()];
        let value = if v.is_nan() { 1.0 } else { v + 1.0 };
        let tick = request_unchecked(doc, &[Request { cell, value }]);
        assert_eq!(
            tick.dropped.len(),
            1,
            "{at}: held cell {cell} took a request"
        );
        assert!(
            doc.cells
                .iter()
                .zip(&before)
                .all(|(a, b)| a == b || (a.is_nan() && b.is_nan())),
            "{at}: a request on held cell {cell} changed a cell"
        );
    }
    held_always.len()
}

/// The repeats' count cells, one per repeat or function iterate.
fn count_cells(doc: &Document) -> Vec<CellIdx> {
    CompIdx::below(doc.components.len())
        .filter_map(|c| {
            let i = doc.component_type(c).count_prop()?;
            Some(doc.comp_cells(c)[i])
        })
        .collect()
}

/// Per document, at load: instructions and derived cells live by the
/// record, by the build's own walk, and in all; constants dead.
#[test]
fn census() {
    let mut golden = [0usize; 4];
    for (name, src) in documents() {
        // Unpruned, so every instruction is there to count.
        let doc = load_seeded(&src, 0, false);
        check(&doc, &name);
        let walked = doc.live_cells_walked();
        let is_walked = |c: CellIdx| walked.binary_search(&c).is_ok();
        let instrs = &doc.program.instrs;
        let live_instrs = instrs.iter().filter(|i| doc.is_live(i.out)).count();
        let walked_instrs = instrs.iter().filter(|i| is_walked(i.out)).count();
        let derived = doc.n_essential + doc.n_const..doc.cells.len();
        let live_derived = derived
            .clone()
            .filter(|&c| doc.is_live(CellIdx::from_index(c)))
            .count();
        let walked_derived = derived
            .clone()
            .filter(|&c| is_walked(CellIdx::from_index(c)))
            .count();
        let constants = 0..doc.n_const;
        let dead_constants = constants
            .filter(|&c| !doc.is_live(CellIdx::from_index(c)))
            .count();
        eprintln!(
            "{name:>10}: instructions {live_instrs:>5} live ({walked_instrs:>5} by the walk) of {:<5} \
             derived {live_derived:>5} ({walked_derived:>5}) of {:<5} constant {dead_constants:>5} dead of {}",
            instrs.len(),
            derived.len(),
            doc.n_const,
        );
        if name != "sir" {
            golden[0] += live_instrs;
            golden[1] += instrs.len();
            golden[2] += live_derived;
            golden[3] += derived.len();
        }
    }
    eprintln!(
        "golden set: instructions {} live of {}, derived {} of {}",
        golden[0], golden[1], golden[2], golden[3]
    );
    // Context counted 177 of the golden set's 275 instructions live, from
    // the viewer's reads; the marks find the same, plus the three of
    // `symbolic`'s function and derivative since their curves are drawn
    // (ADR 0020), and the two projections of the points `circles.doenet`
    // and `lines.doenet` constrain (written as attributes before the
    // unread-attribute check, which the point ignored), both live. A
    // `fixed` costs no instruction since it holds cells (ADR 0022,
    // amended): `fixed.doenet`'s three holds are gone. Each of the four
    // polygons' centers is a `Centroid` (ADR 0026), live since the
    // renderer's center handle requests it. A collect's count from a
    // repeat is a counted value, a copy (ADR 0028): one in
    // `repeats.doenet`, dead. An instruction whose inputs are all
    // constants is folded into a constant (ADR 0028): 90 of the 279. Two
    // instructions that apply one operator to the same cells are one
    // (ADR 0033): `choices.doenet`'s, `circles.doenet`'s and
    // `fixed.doenet`'s copies share 11 of the 189. A lowered math that is
    // drawn has one more, its expression while its value is missing (ADR
    // 0046): one in the golden set. A derivative of a function takes the
    // function's domain (ADR 0049), which its planner cannot see is the
    // whole line, so it samples over the graph's range cut to the domain:
    // `symbolic.doenet`'s one more, live. A value's anchor, where a graph
    // draws it, is an input wherever it is: the choices' interface number
    // and text (`$cc.x`, `$ct.t`) choose their anchors among the cases', 4
    // instructions of no state (ADR 0047). A math's and a math input's
    // `numDimensions` counts the entries of their value (ADR 0041, inside
    // the handle): 13 more, all dead. A number's display settings are its
    // props (ADR 0058), which the choices' interface number chooses among
    // the cases' too: 6 more, dead. A function's and a derivative's
    // extrema (ADR 0061) are two searches, six entries, a merge and three
    // counts: `symbolic.doenet`'s 24 more, all dead. A value's `hide` is
    // a presentation setting planned as a display setting is (ADR 0071),
    // which the choices' interface values choose among the cases' too: 2
    // more, dead.
    // A segment's midpoint, slope and length are props a request may set
    // (`SegmentMeasures`): `lines.doenet`'s one segment has two more, dead.
    // An `<evaluate>` is symbolic or numeric as the function it evaluates
    // is (ADR 0081), as an operator over math is (ADR 0043): its input is
    // a math cell, read as a number through an `Evaluate`, and an
    // evaluate whose kind the type pass decides plans both ways, its
    // `value` an `Evaluate` of its `expr` when symbolic:
    // `symbolic.doenet`'s two evaluates, both symbolic, 6 more, 3 of them
    // live (the substitution and the `Evaluate` the point's `y` reads).
    // A graph's `xScale` and `yScale` are a `Span` each over its ranges
    // (ADR 0084): the golden set's 14 graphs have 28 more, all dead. A
    // section is open while it is not collapsible, else by its own state
    // (ADR 0084): 7 more, all dead. Every type has the flags that hold it
    // (ADR 0087), which a choice's interface stand-in chooses among the
    // cases' as it does every port: `choices.doenet`'s three have 6 more,
    // all dead. An answer's `justSubmitted` (ADR 0097) is an essential cell
    // its submit sets and a tick clears, no instruction; whether it was
    // ever submitted is one more per answer, dead unless a cascade or a
    // reader reads it. An
    // answer's `responded` (ADR 0098), whether what it last submitted is
    // not blank, which a cascade reads only of a hand-graded answer: 12
    // more, all dead. A line's equation (REFERENCES-2.2), which it stands in as for a
    // math: `lines.doenet`'s two lines have 2 more, live. An answer's
    // credit is held at 0 while nothing is entered (ANSWERS-1.9), its
    // credit times whether it was: 6 more, live. Logic is two-valued (VALUES-1.3): each operand of an `and` or an `or` holds or not, a blank
    // not: 11 more. A section that does not aggregate tracks its progress
    // (ANSWERS-1.5, amended): 2 more. A polygon's and a triangle's perimeter and
    // area are one `PolygonMeasures` each (ADR 0107): `polygons.doenet`'s
    // two and `sticky.doenet`'s two have 4 more, the sticky group's live
    // since it reads its members whole. `disabled` (ADR 0122), which a
    // choice's interface stand-in of a type that has it chooses among the
    // cases' as it does `fixed`: `choices.doenet`'s one has 1 more, dead.
    // A value list's `maxNumber` and a repeat's `numItems` are props
    // (#2866): 1 more, dead.
    // An input's `hide`, a display setting (ADR 0071), which a choice's
    // interface stand-in chooses among the cases' too: 1 more, dead. A
    // text input and a math input keep the edit being typed apart from
    // their value (#3277): the edit, the value it was typed over, whether
    // they typed, and `immediateValue` with its two operators, 27 more in
    // all, a text input's live since its renderer draws it. A math input's
    // `immediateValue` is computed too in a document that renders, so a
    // typed edit through the core API is accepted there (ADR 0120): its
    // operators and the cells they read, 26 more live, a raise of the cap
    // from 200 the user approved. An answer's `numSubmittedResponses`,
    // its count of responses once it was submitted: 6 more, dead. An
    // answer's credit is 0 until it is submitted (ANSWERS-1.9, #3009):
    // its credit times whether it was, 6 more, live, with the cells they
    // read. `disabled` is a hold prop the renderer draws (#3305): 1 more
    // live, and 1 more cell. A raise of the live cap to 239.
    // A math input's entries `x`, `y` and `z`, and `numItems`, its
    // list's count, none when blank (#2996): seven a math input,
    // `scoring.doenet`'s nine have 63 more, all dead. A text's counts of
    // characters, words and list items, its math and its number (#2988):
    // 12 more, all dead.
    // A section that does not aggregate holds its items' credit all the
    // same (ANSWERS-1.5, #3656): 1 more live; #3653's props, 1 more live
    // and 1 more instruction. The
    // live cap to 241. A math's `text` and `latex` (#2987) are derived
    // props, planned only where the document reads them (ADR 0127): none.
    // A conditional content's `hidden`, whether its case is not the chosen
    // one or its `hide` is true (#2982), with the cells it reads through:
    // 10 more, dead. An attribute echoed as a prop (ADR 0124) that a
    // choice's interface stand-in chooses among its cases' (#3500): 3
    // more, dead. A point's and a number's echoes are read where a
    // reference names them, no ports (ADR 0127): 2 fewer. A math lowered
    // to numbers shows its text as written (`written`, #3471): 1 more
    // instruction, live, and the live cap to 242. A two-point line's
    // intercepts are shown with no inverse (CORE-REQUESTS row 35): 2 more
    // instructions a line, `lines.doenet`'s two, all dead. A circle's
    // radius is the reader's to write (the graph controls' radius field,
    // CORE-REQUESTS row 30), so a written radius is state, not a constant
    // folded away: `circles.doenet`'s radii and what they compute, 36
    // more, 8 of them live, and the live cap to 250. The style number
    // every type has (ADR 0126), where a reference gives it: 3 more, dead.
    // A collect's `values`, the list of its items' values a bare reference
    // reads (CORE-REQUESTS 126): 1 more, dead; a repeat's, the list of its
    // iterations' values (#3822): 4 more, dead. A graph bound read from an
    // input keeps its default while the input isn't a number (#3072):
    // `sir.doenet`'s four bounds, 5 more, dead, which the changes merged
    // with it the same day took off again elsewhere: 524 together. A
    // repeat's `disabled`, which what it makes reads as a container's
    // (INHERITANCE-1.4): `sir.doenet`'s four repeats, 4 more, dead. A
    // circle given more through points than it can use is made from those
    // it can (#4167): `circles.doenet`'s `over`, a center, a radius and a
    // point, is that circle, not a blank one: 5 more, dead. A
    // repeatForSequence's `lengthLess1`, which gives its step from `to` and
    // `length` when no step is written (#3793, d47c1ff15): 1 more, dead
    // where a step is.
    // A coordinate that names a math in an attribute (`x="$m"`) is the math
    // where it gives no number, as in the content (#4070): 1 more
    // instruction, live, and the live cap to 251 (parity first, #4057).
    // An `<evaluate>` as a function's formula reads it (`applied`), which no
    // formula in them does: 2 more, dead.
    // A repeatForSequence whose length is no number counts 0, as the
    // current core's and a `<sequence>`'s, not NaN: 1 more instruction,
    // live, and the live cap to 252 (parity first, #4057).
    // A repeatForSequence is a structural sequence (#3793), which counts in
    // one operator what took it nine props: 3 fewer in all, and the live cap
    // to 250.
    // A function's curve is sampled past each side of its graph by a tenth
    // of its width, as the current core's curve (CORE-REQUESTS row 29): a
    // graph's six props of that range, 84 more, 4 of them live where a
    // function reads them, and the live cap to 254 (parity first, #4057).
    // A function's global extrema's locations and values, each a number
    // (function.global-extrema, #5269): 4 instructions each of the 8, 32
    // more, dead where none is read.
    // The area of a circle of two points and a radius is blank while no
    // circle is made (#4168): 2 more instructions, for the one there is.
    // The outputs of a function whose formula holds a reference are counted
    // as it changes (function.outputs, #5422): 1 more, dead where no one
    // reads the count.
    // A circle's radius that names a math is the math where it gives no
    // number, as a coordinate is (PROPERTIES-1.3): 1 more instruction,
    // live, and the live cap to 255 (parity first, #4057).
    // A condition's `and` and `or` read whether each side holds themselves,
    // with no instruction a side for it (#3208): 11 fewer, all live, and the
    // live cap to 244.
    assert!(golden[0] <= 244 && golden[1] == 643, "{golden:?}");
}

/// At four seeds, and with every repeat at 0 to 4 iterations, the record
/// holds everything each build's own walk finds live, and the relations a
/// cell's dependencies are defined by hold; what the record keeps beyond
/// the walk is printed.
#[test]
fn the_record_holds_every_build() {
    let mut held = 0;
    let per_seed = at_every_seed(|name, src, seed| {
        let (mut extra, mut held) = (0, 0);
        let mut doc = load_seeded(src, seed, true);
        extra += check(&doc, &format!("{name}, seed {seed}"));
        held += relations_hold(&mut doc, &format!("{name}, seed {seed}"));
        for k in 0..=4 {
            let requests: Vec<Request> = count_cells(&doc)
                .into_iter()
                .map(|cell| Request {
                    cell,
                    value: k as f64,
                })
                .collect();
            if requests.is_empty() {
                break;
            }
            request_unchecked(&mut doc, &requests);
            let at = format!("{name}, seed {seed}, count {k}");
            extra += check(&doc, &at);
            held += relations_hold(&mut doc, &at);
        }
        (extra, held)
    });
    for (name, seeds) in per_seed {
        let extra: usize = seeds.iter().map(|&(extra, _)| extra).sum();
        held += seeds.iter().map(|&(_, held)| held).sum::<usize>();
        eprintln!("{name:>10}: the record keeps {extra} cells the builds' walks do not");
    }
    // `fixed.doenet` holds cells by a literal `fixed`, so the second half
    // is not vacuous.
    assert!(held > 0, "no build held a cell by a constant flag");
}

fn cells(doc: &Document, name: &str, prop: &str) -> Vec<CellIdx> {
    let c = doc
        .resolve_path(name)
        .unwrap_or_else(|| panic!("no {name}"));
    doc.prop_cells(c, prop)
        .unwrap_or_else(|| panic!("no {name}.{prop}"))
}

/// What the walk keeps and what it leaves, on small documents: a value
/// in `<setup>` that a rendered number reads is live, one nothing reads is
/// not; a circle's area is not. A line outside a graph is not drawn, but
/// its points are inputs, which are live wherever they are: only what
/// nothing but its drawing reads, its slope, is dead.
#[test]
fn what_is_live() {
    let doc = load(
        r#"
<setup>
  <number name="used">$n + 1</number>
  <number name="unused">$n + 2</number>
</setup>
<numberInput name="n"/>
<number name="shown">$used * 2</number>
<graph><circle name="c" center="($n, 0)" radius="2"/></graph>
<line name="outside" through="(2 $n, 0) (1,1)"/>
<answer name="a"><award><when>$unused > 3</when></award></answer>
"#,
    )
    .unwrap();
    for (name, prop, live) in [
        ("used", "value", true),
        ("shown", "value", true),
        ("c", "cx", true),
        ("c", "area", false),
        ("outside", "x1", true),
        ("outside", "slope", false),
        // The answer's credit is a score, so the award's condition is live.
        ("unused", "value", true),
    ] {
        for cell in cells(&doc, name, prop) {
            assert_eq!(doc.is_live(cell), live, "{name}.{prop} (cell {cell})");
        }
    }
    let doc = load(r#"<setup><number name="alone">2 + $n</number></setup><numberInput name="n"/>"#)
        .unwrap();
    for cell in cells(&doc, "alone", "value") {
        assert!(!doc.is_live(cell), "alone.value");
    }
}

/// One request on each interactive prop, one prop at a time, then a submit
/// of every answer and a press of every trigger, each on `full` and on
/// `pruned` alike, which must then agree on every live cell. A number is
/// requested one more than it is, a math `x + 1`, a text "pruned".
fn act_on_both(full: &mut Document, pruned: &mut Document, at: &str) {
    use cells_core::program::ValueType;
    let agree = |full: &Document, pruned: &Document, what: &str| {
        if let Err(e) = live_cells_agree(full, pruned) {
            panic!("{at}, {what}: {e}");
        }
    };
    let n = pruned.n_components();
    for c in CompIdx::below(n) {
        for pi in 0..pruned.comp_cells(c).len() {
            let (f, p) = (full.comp_cells(c)[pi], pruned.comp_cells(c)[pi]);
            if !pruned.is_interactive(p) {
                continue;
            }
            let value = |doc: &mut Document, cell: CellIdx| match doc.value_types[cell.index()] {
                ValueType::Number => {
                    let v = doc.cells[cell.index()];
                    if v.is_nan() { 1.0 } else { v + 1.0 }
                }
                ValueType::Math => doc.parse_math("x + 1").unwrap(),
                ValueType::Text => doc.intern("pruned"),
            };
            let (vf, vp) = (value(full, f), value(pruned, p));
            full.request(&[Request { cell: f, value: vf }]);
            pruned.request(&[Request { cell: p, value: vp }]);
            if pruned.n_components() != n {
                // A request moved a count: the tables are new.
                agree(full, pruned, &format!("requesting cell {p}"));
                return;
            }
            agree(full, pruned, &format!("requesting cell {p}"));
        }
    }
    for c in CompIdx::below(n) {
        match pruned.component_type(c) {
            ComponentType::Answer => {
                full.submit(c);
                pruned.submit(c);
            }
            ComponentType::TriggerSet => {
                full.trigger(c);
                pruned.trigger(c);
            }
            _ => continue,
        }
        agree(full, pruned, &format!("acting on component {c}"));
        if pruned.n_components() != n {
            return;
        }
    }
}

/// Two loads of every document at every seed, `a` and `b`, given the same
/// requests and actions with every repeat at 0 to 4 iterations, hold the
/// same value in every live cell. Returns the instructions each load
/// started with, per document and seed.
fn loads_agree(
    a: impl Fn(u64) -> LoadOptions + Sync,
    b: impl Fn(u64) -> LoadOptions + Sync,
) -> Vec<(usize, usize)> {
    let load = |src: &str, options: LoadOptions| {
        Document::load(dast_json(src).as_bytes(), options)
            .unwrap()
            .0
    };
    let per_seed = at_every_seed(|name, src, seed| {
        let mut x = load(src, a(seed));
        let mut y = load(src, b(seed));
        let instrs = (x.program.instrs.len(), y.program.instrs.len());
        if let Err(e) = live_cells_agree(&x, &y) {
            panic!("{name}, seed {seed}, after the load: {e}");
        }
        act_on_both(&mut x, &mut y, &format!("{name}, seed {seed}"));
        for k in 0..=4 {
            let requests = |doc: &Document| -> Vec<Request> {
                count_cells(doc)
                    .into_iter()
                    .map(|cell| Request {
                        cell,
                        value: k as f64,
                    })
                    .collect()
            };
            let (rx, ry) = (requests(&x), requests(&y));
            if ry.is_empty() {
                break;
            }
            request_unchecked(&mut x, &rx);
            request_unchecked(&mut y, &ry);
            let at = format!("{name}, seed {seed}, count {k}");
            if let Err(e) = live_cells_agree(&x, &y) {
                panic!("{at}: {e}");
            }
            act_on_both(&mut x, &mut y, &at);
        }
        instrs
    });
    per_seed.into_iter().flat_map(|(_, seeds)| seeds).collect()
}

/// Pruning changes no value anything reads: at four seeds and every
/// repeat at 0 to 4 iterations, a pruned load and an unpruned one, given
/// the same requests and actions, hold the same value in every live cell.
#[test]
fn pruning_keeps_every_live_value() {
    let prune = |prune| {
        move |seed| LoadOptions {
            seed,
            prune,
            ..Default::default()
        }
    };
    loads_agree(prune(false), prune(true));
}

/// A prop a build never reads and whose plan is a value of its own
/// takes no slot (ADR 0123): a pruned build of a hundred paragraphs makes
/// at least one slot fewer per paragraph than an unpruned one, and an
/// elided prop reads the dead cell, as a pruned prop did.
#[test]
fn an_unread_constant_prop_takes_no_slot() {
    let src = "<p name=\"p0\">a</p>".to_string()
        + &(1..100).map(|k| format!("<p>{k}</p>")).collect::<String>();
    let load = |prune| {
        Document::load(
            dast_json(&src).as_bytes(),
            LoadOptions {
                prune,
                ..Default::default()
            },
        )
        .unwrap()
        .0
    };
    let (full, pruned) = (load(false), load(true));
    let (f, p) = (full.session.slots_built(), pruned.session.slots_built());
    assert!(
        p + 100 <= f,
        "a pruned build made {p} slots, an unpruned one {f}"
    );
    let c = pruned.resolve_path("p0").unwrap();
    let dead = (0..pruned.comp_cells(c).len())
        .filter(|&pi| !pruned.is_live(pruned.comp_cells(c)[pi]))
        .count();
    assert!(dead > 0, "p0 has no prop left unread");
}

/// Eliding changes no saved state (ADR 0123): at four seeds, a pruned load
/// and an unpruned one, given the same requests and actions, save the
/// same state, and a pruned load restored from it holds the same value in
/// every live cell.
#[test]
fn pruning_saves_the_same_state() {
    at_every_seed(|name, src, seed| {
        let load = |prune| {
            Document::load(
                dast_json(src).as_bytes(),
                LoadOptions {
                    seed,
                    prune,
                    ..Default::default()
                },
            )
            .unwrap()
            .0
        };
        let (mut full, mut pruned) = (load(false), load(true));
        act_on_both(&mut full, &mut pruned, &format!("{name}, seed {seed}"));
        let saved = pruned.save_state();
        assert_eq!(full.save_state(), saved, "{name}, seed {seed}");
        let mut restored = load(true);
        restored.restore_state(&saved).unwrap();
        if let Err(e) = live_cells_agree(&pruned, &restored) {
            panic!("{name}, seed {seed}, restored: {e}");
        }
    });
}

/// Folding changes no value either: a load that folds every
/// instruction over constants and one that folds none, both pruned, given
/// the same requests and actions at four seeds and every repeat at 0 to 4
/// iterations, hold the same value in every live cell.
#[test]
fn folding_keeps_every_live_value() {
    let fold = |fold| {
        move |seed| LoadOptions {
            seed,
            fold,
            ..Default::default()
        }
    };
    loads_agree(fold(false), fold(true));
}

/// Sharing changes no value either: a load that merges equal
/// computations and one that keeps every instruction, both pruned, given
/// the same requests and actions at four seeds and every repeat at 0 to 4
/// iterations, hold the same value in every live cell.
#[test]
fn sharing_keeps_every_live_value() {
    let share = |share| {
        move |seed| LoadOptions {
            seed,
            share,
            ..Default::default()
        }
    };
    let merged: usize = loads_agree(share(false), share(true))
        .into_iter()
        .map(|(unshared, shared)| unshared - shared)
        .sum();
    // Not vacuous: the golden set's copies share instructions.
    assert!(merged > 0, "no load merged an instruction");
}

/// A reactive choice's interface component is synthesized, so the record
/// cannot name its slots: they are live by what reads them, as in the
/// abstract build's walk. Its `throughX3` is read, so the branches' are
/// live; its diameter is not, so the branches' stay dead, and a pruned load
/// must not compute the interface's diameter from them.
#[test]
fn an_interface_is_live_by_what_reads_it() {
    let src = r#"<booleanInput name="b"/>
<graph>
  <conditionalContent name="cc">
    <case condition="$b"><circle name="c" through="(0,0) (2,0)"/></case>
    <else><circle name="c" through="(0,0) (0,2) (2,0)"/></else>
  </conditionalContent>
</graph>
<number name="x3">$cc.c.throughX3</number>"#;
    let mut pruned = load_seeded(src, 0, true);
    let mut full = load_seeded(src, 0, false);
    check(&pruned, "interface");
    assert!(pruned.cells.len() < full.cells.len());
    live_cells_agree(&full, &pruned).unwrap();
    for doc in [&mut full, &mut pruned] {
        let b = doc.cell("b", "value").unwrap();
        doc.request(&[Request {
            cell: b,
            value: 1.0,
        }]);
    }
    live_cells_agree(&full, &pruned).unwrap();
}
