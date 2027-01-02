//! Saved state: what a session changed comes back after a reload,
//! including text, expressions and iterations that exist only because a
//! count changed.

mod common;

use cells_core::testing::test_utils::{load, load_with_seed, repo_root};
use cells_core::testing::unsaved_essentials;
use cells_core::{Document, Error, RELEASE, Request};
use common::{set, type_into, v};

fn type_text(doc: &mut Document, name: &str, s: &str) {
    let id = doc.typed_text(s);
    let cell = doc.cell(name, "value").unwrap();
    doc.request(&[Request { cell, value: id }]);
}

const DOC: &str = r#"<mathInput name="mi" prefill="x"/><textInput name="ti" prefill="hi"/>
<mathInput name="k" prefill="2"/><number name="twice">2 $k</number>
<graph><point name="p" x="1" y="2"/></graph>"#;

#[test]
fn an_untouched_document_saves_nothing() {
    let doc = load(DOC).unwrap();
    let saved: serde_json::Value = serde_json::from_str(&doc.save_state()).unwrap();
    let version = saved["doc"].as_str().unwrap().to_string();
    assert_eq!(
        saved,
        serde_json::json!({ "v": 3, "core": RELEASE, "doc": version, "state": [] })
    );
}

// A save names the version it was made in: the same for the same source,
// another for an edit.
#[test]
fn a_save_names_the_version_it_was_made_in() {
    let version = |src: &str| {
        let saved: serde_json::Value =
            serde_json::from_str(&load(src).unwrap().save_state()).unwrap();
        saved["doc"].as_str().unwrap().to_string()
    };
    assert_eq!(version(DOC), version(DOC));
    assert_ne!(version(DOC), version(&format!("<p>Intro</p>{DOC}")));
}

// State stays with the minor release that made it (ADR 0148, step 4):
// another minor release's is refused before any entry is read, as is
// another format's and a later patch's (no rollback), and an earlier
// patch's, or another build's, restores.
#[test]
fn state_from_another_minor_release_or_format_is_refused() {
    let mut doc = load(DOC).unwrap();
    set(&mut doc, "p", "x", 3.5);
    let saved = doc.save_state();
    let (major, minor) = cells_core::release_minor(RELEASE).unwrap();
    // This core's own patch, another build of it, or an earlier prerelease.
    let own = RELEASE.split('+').next().unwrap();
    for patch in [
        own.to_string(),
        format!("{own}+elsewhere"),
        format!("{major}.{minor}.0-0+elsewhere"),
    ] {
        let mut fresh = load(DOC).unwrap();
        fresh
            .restore_state(&saved.replace(RELEASE, &patch))
            .unwrap();
        assert_eq!(v(&fresh, "p", "x"), 3.5, "{patch}");
    }
    // A later patch is refused: rollback isn't supported (ADR 0148).
    let mut fresh = load(DOC).unwrap();
    let later = saved.replace(RELEASE, &format!("{major}.{minor}.9999+elsewhere"));
    assert!(matches!(
        fresh.restore_state(&later),
        Err(Error::OtherRelease { .. })
    ));
    assert_eq!(v(&fresh, "p", "x"), 1.0);
    let other = saved.replace(RELEASE, &format!("{major}.{}.0+elsewhere", minor + 1));
    let mut fresh = load(DOC).unwrap();
    assert!(matches!(
        fresh.restore_state(&other),
        Err(Error::OtherRelease { .. })
    ));
    assert_eq!(v(&fresh, "p", "x"), 1.0);
    let other = saved.replace(RELEASE, &format!("{}.{minor}.0+elsewhere", major + 1));
    assert!(matches!(
        fresh.restore_state(&other),
        Err(Error::OtherRelease { .. })
    ));
    assert_eq!(v(&fresh, "p", "x"), 1.0);
    let v2 = r#"{"v":2,"state":[[[],[9,0],0,"n",3.5]]}"#;
    assert!(fresh.restore_state(v2).is_err());
    assert_eq!(v(&fresh, "p", "x"), 1.0);
}

#[test]
fn a_release_id_reads_its_major_and_minor() {
    use cells_core::{release_minor, restores_release};
    assert_eq!(release_minor("0.1.0+abc"), Some((0, 1)));
    assert_eq!(release_minor("1.12.3-alpha.1+abc.dirty"), Some((1, 12)));
    assert_eq!(release_minor("custom"), None);
    assert!(restores_release("0.1.0+a", "0.1.7+b"));
    assert!(restores_release("0.1.7+a", "0.1.7+b"));
    // No rollback: a later patch, or a later prerelease of one, is refused.
    assert!(!restores_release("0.1.7+b", "0.1.0+a"));
    assert!(!restores_release("0.8.0+a", "0.8.0-alpha.2+a"));
    assert!(!restores_release("0.8.0-alpha.10", "0.8.0-alpha.2"));
    assert!(restores_release("0.8.0-alpha.2", "0.8.0-alpha.10"));
    assert!(restores_release("0.8.0-alpha.2", "0.8.0"));
    assert!(restores_release("0.8.0-alpha", "0.8.0-alpha.1"));
    assert!(!restores_release("0.1.0+a", "0.2.0+a"));
    assert!(!restores_release("0.1.0+a", "1.1.0+a"));
    assert!(restores_release("custom", "custom"));
    assert!(!restores_release("custom", "0.1.0+a"));
}

#[test]
fn changed_values_come_back_after_a_reload() {
    let mut doc = load(DOC).unwrap();
    type_into(&mut doc, "mi", "x^2+1");
    type_text(&mut doc, "ti", "hello there");
    set(&mut doc, "k", "value", 5.0);
    set(&mut doc, "p", "x", 3.5);
    let saved = doc.save_state();
    assert!(
        saved.contains(r#""m","#) && saved.contains("hello there"),
        "{saved}"
    );

    let mut fresh = load(DOC).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(
        fresh.math_text(fresh.cell("mi", "expr").unwrap()),
        doc.math_text(doc.cell("mi", "expr").unwrap())
    );
    assert_eq!(
        fresh.text_value(fresh.cell("ti", "value").unwrap()),
        "hello there"
    );
    assert_eq!(v(&fresh, "twice", "value"), 10.0);
    assert_eq!(v(&fresh, "p", "x"), 3.5);
    // A value put back to its default stays in the saved state: the
    // student put it there (ADR 0017, step 2).
    set(&mut fresh, "p", "x", 1.0);
    assert!(fresh.save_state().contains(r#""p","x","n",1.0"#));
}

#[test]
fn an_emptied_input_saves_as_null() {
    let mut doc = load(DOC).unwrap();
    set(&mut doc, "k", "value", f64::NAN);
    let saved = doc.save_state();
    assert!(saved.contains("null"), "{saved}");
    let mut fresh = load(DOC).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert!(v(&fresh, "k", "value").is_nan());
}

const REPEAT: &str = r#"<mathInput name="n" prefill="2"/>
<graph><repeatForSequence name="r" from="1" length="$n"><point name="q" x="0" y="0"/></repeatForSequence></graph>"#;

#[test]
fn iterations_that_exist_only_after_a_count_change_come_back() {
    let mut doc = load(REPEAT).unwrap();
    set(&mut doc, "n", "value", 4.0);
    set(&mut doc, "r[4].q", "x", 5.0);
    let saved = doc.save_state();

    let mut fresh = load(REPEAT).unwrap();
    assert!(fresh.cell("r[4].q", "x").is_none());
    fresh.restore_state(&saved).unwrap();
    assert_eq!(v(&fresh, "n", "value"), 4.0);
    assert_eq!(v(&fresh, "r[4].q", "x"), 5.0);
    assert_eq!(v(&fresh, "r[1].q", "x"), 0.0);
}

// A cell's type is its definer's: text a `<text>` defines and a
// `<textInput>` binds to is saved as text, not as its string id.
#[test]
fn text_bound_to_a_text_input_is_saved_as_text() {
    let src = r#"<text name="t1">hello</text><textInput name="ti" bindValueTo="$t1"/>"#;
    let mut doc = load(src).unwrap();
    type_text(&mut doc, "ti", "bye there");
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(
        fresh.text_value(fresh.cell("ti", "value").unwrap()),
        "bye there"
    );
}

// A text answer's submitted response is text too, so it restores whatever
// order strings were interned in.
#[test]
fn a_submitted_text_response_is_saved_as_text() {
    let src = r#"<answer name="a" type="text"><textInput name="ti"/><award>yes</award></answer>"#;
    let mut doc = load(src).unwrap();
    type_text(&mut doc, "ti", "first");
    type_text(&mut doc, "ti", "nope");
    doc.submit(doc.resolve_path("a").unwrap());
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(
        fresh.text_value(fresh.cell("a", "submitted").unwrap()),
        "nope"
    );
}

// A list response (ADR 0077, amended) is saved entry by entry, each by
// its sequence's name and place (`submittedIndices2`), and comes back as
// the list, its order kept.
#[test]
fn a_submitted_list_response_is_saved_entry_by_entry() {
    let src = r#"<answer name="a"><choiceInput name="ci" selectMultiple>
        <choice credit="1">cat</choice><choice>dog</choice><choice credit="1">monkey</choice>
        </choiceInput></answer>"#;
    let mut doc = load(src).unwrap();
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[3.0, 1.0]);
    doc.submit(doc.resolve_path("a").unwrap());
    let saved = doc.save_state();
    let state: serde_json::Value = serde_json::from_str(&saved).unwrap();
    let props: Vec<&str> = state["state"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e[2].as_str())
        .collect();
    assert!(
        props.contains(&"submittedIndices1") && props.contains(&"submittedIndices2"),
        "{props:?}"
    );
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    let a = fresh.resolve_path("a").unwrap();
    let list: Vec<f64> = fresh
        .prop_cells(a, "submittedIndices")
        .unwrap()
        .iter()
        .map(|c| fresh.cells[c.index()])
        .collect();
    assert_eq!(&list[..2], &[3.0, 1.0]);
    assert!(list[2].is_nan());
    assert_eq!(v(&fresh, "a", "credit"), 1.0);
}

// Saved state names an iteration by its path, not by the id a session gave
// its scope, so repeats grown in another order restore to their own
// iterations.
#[test]
fn saved_iterations_restore_whatever_order_they_grew_in() {
    let src = r#"<numberInput name="na" value="1"/><numberInput name="nb" value="1"/>
<repeatForSequence name="ra" length="$na"><numberInput name="xa" value="0"/></repeatForSequence>
<repeatForSequence name="rb" length="$nb"><numberInput name="xb" value="0"/></repeatForSequence>
<number name="a2">$ra[2].xa</number><number name="b2">$rb[2].xb</number>"#;
    let mut doc = load(src).unwrap();
    set(&mut doc, "nb", "value", 2.0);
    set(&mut doc, "b2", "value", 22.0);
    set(&mut doc, "na", "value", 2.0);
    set(&mut doc, "a2", "value", 11.0);
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(v(&fresh, "a2", "value"), 11.0);
    assert_eq!(v(&fresh, "b2", "value"), 22.0);
}

// The same for nested repeats, whose inner iterations are made in the
// order the session grew them.
#[test]
fn nested_iterations_restore_by_path() {
    let src = r#"<numberInput name="na" value="1"/>
<repeatForSequence name="ra" length="$na">
  <numberInput name="nb" value="1"/>
  <repeatForSequence name="rb" length="$nb"><numberInput name="x" value="0"/></repeatForSequence>
</repeatForSequence>
<number name="x12">$ra[1].rb[2].x</number><number name="x22">$ra[2].rb[2].x</number>"#;
    let mut doc = load(src).unwrap();
    set(&mut doc, "na", "value", 2.0);
    let nb2 = doc.cell("ra[2].nb", "value").unwrap();
    doc.request(&[Request {
        cell: nb2,
        value: 2.0,
    }]);
    set(&mut doc, "x22", "value", 22.0);
    let nb1 = doc.cell("ra[1].nb", "value").unwrap();
    doc.request(&[Request {
        cell: nb1,
        value: 2.0,
    }]);
    set(&mut doc, "x12", "value", 12.0);
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(v(&fresh, "x12", "value"), 12.0);
    assert_eq!(v(&fresh, "x22", "value"), 22.0);
}

// ADR 0017, step 1: an entry names its cell by keys an ordinary edit does
// not move. The rows of the ADR's Context table, against
// `<numberInput name="a"/><numberInput name="b"/>` with `b` set to 7.

const AB: &str = r#"<numberInput name="a"/><numberInput name="b"/>"#;

/// `before`'s state after `act`, restored into `after`.
fn carried(before: &str, act: impl Fn(&mut Document), after: &str) -> Document {
    let mut doc = load(before).unwrap();
    act(&mut doc);
    let saved = doc.save_state();
    let mut edited = load(after).unwrap();
    edited.restore_state(&saved).unwrap();
    edited
}

fn b_is_7(doc: &mut Document) {
    set(doc, "b", "value", 7.0);
}

#[test]
fn an_entry_names_its_element_and_prop_by_name() {
    let mut doc = load(AB).unwrap();
    b_is_7(&mut doc);
    let saved: serde_json::Value = serde_json::from_str(&doc.save_state()).unwrap();
    assert_eq!(
        saved["state"],
        serde_json::json!([[[], "b", "value", "n", 7.0]])
    );
}

#[test]
fn a_paragraph_inserted_first_moves_nothing() {
    let doc = carried(AB, b_is_7, &format!("<p>Intro</p>{AB}"));
    assert!(v(&doc, "a", "value").is_nan());
    assert_eq!(v(&doc, "b", "value"), 7.0);
}

#[test]
fn deleting_an_input_and_adding_another_moves_nothing() {
    let after = r#"<numberInput name="b"/><numberInput name="c"/>"#;
    let doc = carried(AB, b_is_7, after);
    assert_eq!(v(&doc, "b", "value"), 7.0);
    assert!(v(&doc, "c", "value").is_nan());
}

#[test]
fn a_value_is_never_restored_into_a_cell_of_another_type() {
    let after = r#"<numberInput name="a"/><textInput name="b"/>"#;
    let doc = carried(AB, b_is_7, after);
    assert_eq!(doc.text_value(doc.cell("b", "value").unwrap()), "");
}

// The same for a value parked for an iteration that is not built yet: the
// build that stamps it checks its type.
#[test]
fn a_parked_value_is_never_restored_into_a_cell_of_another_type() {
    let before = r#"<numberInput name="n" value="1"/>
<repeatForSequence name="r" length="$n"><numberInput name="q"/></repeatForSequence>"#;
    let after = before.replace(r#"<numberInput name="q"/>"#, r#"<textInput name="q"/>"#);
    let doc = carried(
        before,
        |doc| {
            set(doc, "n", "value", 2.0);
            set(doc, "r[2].q", "value", 5.0);
        },
        &after,
    );
    assert_eq!(v(&doc, "n", "value"), 2.0);
    assert_eq!(doc.text_value(doc.cell("r[2].q", "value").unwrap()), "");
}

// A select's draw depends on its key, not its position in the tree, so a
// paragraph above it leaves every seed's draw, and the state in it, as it
// was.
#[test]
fn a_paragraph_above_a_select_keeps_its_draw() {
    let src = r#"<select name="s"><option><numberInput name="w" value="1"/></option><option><numberInput name="w" value="2"/></option><option><numberInput name="w" value="3"/></option></select>
<number name="sw">$s.w</number>"#;
    let edited = format!("<p>Intro</p>{src}");
    let mut draws = std::collections::HashSet::new();
    for seed in 0..20 {
        let mut doc = load_with_seed(src, seed).unwrap();
        let drawn = v(&doc, "sw", "value");
        draws.insert(drawn as i64);
        set(&mut doc, "sw", "value", 10.0 * drawn);
        let saved = doc.save_state();
        let mut after = load_with_seed(&edited, seed).unwrap();
        assert_eq!(v(&after, "sw", "value"), drawn, "seed {seed}");
        after.restore_state(&saved).unwrap();
        assert_eq!(v(&after, "sw", "value"), 10.0 * drawn, "seed {seed}");
    }
    assert!(draws.len() > 1, "every seed drew {draws:?}");
}

// A branch is named by its case's name, so a case added before it does not
// move the state in it.
#[test]
fn a_case_added_before_a_named_case_moves_nothing() {
    let before = r#"<numberInput name="n" value="5"/>
<conditionalContent name="cc">
  <case name="positive" condition="$n > 0"><numberInput name="w" value="1"/></case>
  <else><numberInput name="w" value="2"/></else>
</conditionalContent>
<number name="sw">$cc.w</number>"#;
    let after = before.replace(
        "<case name=\"positive\"",
        "<case condition=\"$n > 100\"><numberInput name=\"w\" value=\"0\"/></case>\n  <case name=\"positive\"",
    );
    let doc = carried(before, |doc| drop(set(doc, "sw", "value", 4.0)), &after);
    assert_eq!(v(&doc, "cc", "choice"), 2.0);
    assert_eq!(v(&doc, "sw", "value"), 4.0);
}

// Every essential cell of the golden set has a name to be saved by: a
// hidden slot without one would lose what a student did there.
#[test]
fn every_essential_cell_of_the_golden_set_is_saved_by_name() {
    let golden = repo_root().join("crates/cells-bench/golden");
    let mut checked = 0;
    for entry in std::fs::read_dir(golden).unwrap().flatten() {
        let src = std::fs::read_to_string(entry.path()).unwrap();
        let doc = load(&src).unwrap();
        assert_eq!(
            unsaved_essentials(&doc),
            Vec::<String>::new(),
            "{}",
            entry.path().display()
        );
        checked += 1;
    }
    assert!(checked >= 10, "the golden set is missing");
}

// ADR 0017, step 2: saved state holds every value a student touched,
// whether or not it equals the default, and nothing else.

const POINT: &str = r#"<graph><point name="p" x="1" y="2"/><point name="q" x="1" y="2"/></graph>"#;

#[test]
fn a_point_put_back_at_its_start_stays_there_when_the_author_moves_the_start() {
    let after = POINT.replace(r#"x="1""#, r#"x="3""#);
    let doc = carried(
        POINT,
        |doc| {
            set(doc, "p", "x", 5.0);
            set(doc, "p", "x", 1.0);
        },
        &after,
    );
    // The student put `p` at 1; nobody touched `q`, which moves.
    assert_eq!(v(&doc, "p", "x"), 1.0);
    assert_eq!(v(&doc, "q", "x"), 3.0);
}

#[test]
fn a_restored_value_stays_touched_through_the_next_save() {
    let mut doc = load(POINT).unwrap();
    set(&mut doc, "p", "x", 1.0);
    let saved = doc.save_state();
    let mut again = load(POINT).unwrap();
    again.restore_state(&saved).unwrap();
    assert_eq!(again.save_state(), saved);
}

#[test]
fn only_what_a_request_writes_is_touched() {
    // A request a fixed point drops writes nothing.
    let src = r#"<graph><point name="p" x="1" y="2" fixed/></graph>"#;
    let mut fixed = load(src).unwrap();
    set(&mut fixed, "p", "x", 4.0);
    assert!(
        !fixed.save_state().contains(r#""p""#),
        "{}",
        fixed.save_state()
    );
    // A request on `p` touches `p.y`, not `p.x` or `q`.
    let mut doc = load(POINT).unwrap();
    set(&mut doc, "p", "y", 2.0);
    let saved = doc.save_state();
    assert!(saved.contains(r#""p","y""#), "{saved}");
    assert!(
        !saved.contains(r#""p","x""#) && !saved.contains(r#""q""#),
        "{saved}"
    );
}

// A graph's own bounds are view state: restored while the author keeps
// their default, dropped when the author changes it.
#[test]
fn a_pan_is_kept_until_the_author_changes_the_bounds() {
    let before = r#"<graph name="g" xMin="-10"><point name="p" x="1" y="2"/></graph>"#;
    let pan = |doc: &mut Document| {
        set(doc, "g", "xmin", -4.0);
        set(doc, "p", "x", 5.0);
    };
    let same = carried(
        before,
        pan,
        &before.replace("<point", "<point name=\"r\"/><point"),
    );
    assert_eq!(v(&same, "g", "xmin"), -4.0);
    let changed = carried(
        before,
        pan,
        &before.replace(r#"xMin="-10""#, r#"xMin="-20""#),
    );
    assert_eq!(v(&changed, "g", "xmin"), -20.0);
    // The student's work is kept either way.
    assert_eq!(v(&changed, "p", "x"), 5.0);
}

// A range that follows from the others (`identicalAxisScales`, ADR 0084)
// holds a pan in a value of its own, which a reload brings back.
#[test]
fn a_pan_of_a_range_that_follows_from_the_others_comes_back() {
    let src = r#"<graph name="g" identicalAxisScales aspectRatio="2" yMin="-20" yMax="40"/>"#;
    let doc = carried(
        src,
        |doc| {
            set(doc, "g", "xmin", -40.0);
            set(doc, "g", "xmax", 20.0);
        },
        src,
    );
    assert_eq!([v(&doc, "g", "xmin"), v(&doc, "g", "xmax")], [-40.0, 20.0]);
}

// With `xMin="$n"` a pan inverts onto `n`, an input: the student's work,
// never dropped as view state.
#[test]
fn bounds_given_by_an_input_are_the_students_work() {
    let before = r#"<numberInput name="n" value="-10"/><graph name="g" xMin="$n"/>"#;
    let after = r#"<numberInput name="n" value="-20"/><graph name="g" xMin="$n"/>"#;
    let doc = carried(before, |doc| drop(set(doc, "g", "xmin", -4.0)), after);
    assert_eq!(v(&doc, "n", "value"), -4.0);
    assert_eq!(v(&doc, "g", "xmin"), -4.0);
}

/// A math cell takes only a handle of a value. A handle is an index into
/// the engine's store, which also holds templates whose leaves name cells
/// (`$k + 1` is `cellN<i> + 1`); asked of an input, such a handle was kept,
/// saved as the text `cellN<i>`, and refused on restore (a fuzz crash,
/// #3281). Every handle the store holds is asked; what is kept saves and
/// restores.
#[test]
fn a_math_cell_refuses_a_handle_of_a_template() {
    const SRC: &str = r#"<mathInput name="mi" prefill="x"/><math name="m">$mi + 1</math>
<mathInput name="k">$m</mathInput>"#;
    let doc = load(SRC).unwrap();
    let cell = doc.cell("mi", "expr").unwrap();
    // More handles than the store holds: those past it are refused too.
    for h in 0..200 {
        let mut doc = load(SRC).unwrap();
        doc.request(&[Request {
            cell,
            value: h as f64,
        }]);
        let state = doc.save_state();
        let mut fresh = load(SRC).unwrap();
        fresh
            .restore_state(&state)
            .unwrap_or_else(|e| panic!("handle {h}: the state doesn't restore: {e}"));
    }
}

/// A math that text can't tell apart from another (a matrix from a list
/// of lists) is saved as its tree, so a reload gives it back, and a
/// response that holds it keeps its credit (CORE-REQUESTS row 1).
#[test]
fn a_matrix_comes_back_a_matrix() {
    let src = r#"<matrixInput name="m" numRows="1" numColumns="2"/>
        <answer name="a"><mathInput name="mi"/><award><when>$mi = <matrix><row><cell>1</cell><cell>2</cell></row></matrix></when></award></answer>"#;
    let mut doc = load(src).unwrap();
    type_into(&mut doc, "m[1][1][1]", "1");
    type_into(&mut doc, "m[1][1][2]", "2");
    let matrix = doc.cells[doc.cell("m", "expr").unwrap().index()];
    let mi = doc.cell("mi", "expr").unwrap();
    doc.request(&[Request {
        cell: mi,
        value: matrix,
    }]);
    let a = doc.resolve_path("a").unwrap();
    doc.submit(a);
    assert_eq!(v(&doc, "a", "creditAchieved"), 1.0);
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(
        fresh.math_text(fresh.cell("mi", "expr").unwrap()),
        "[[1, 2]]"
    );
    let a = fresh.resolve_path("a").unwrap();
    fresh.submit(a);
    assert_eq!(v(&fresh, "a", "creditAchieved"), 1.0);
    // Text that reads back as itself is kept as text.
    assert!(saved.contains(r#""m","1""#), "{saved}");
}

/// An entry of a number list written by a drag is saved as its item
/// (`number1`) and comes back after a reload (CORE-REQUESTS row 111).
#[test]
fn a_list_entry_comes_back() {
    let src = r#"<setup><list name="ns" type="number">1 2 3</list></setup><graph><repeatForSequence from="1" to="3" indexName="i" name="Qs"><point name="Q">($i, $ns[$i])</point></repeatForSequence></graph><p name="out">$ns</p>"#;
    let mut doc = load(src).unwrap();
    let cell = doc.cell("Qs[1].Q", "y").unwrap();
    doc.request(&[cells_core::Request { cell, value: 1.75 }]);
    let shown = |d: &Document| d.rendered_text(d.resolve_path("out").unwrap());
    assert_eq!(shown(&doc), "1.75, 2, 3");
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(shown(&fresh), "1.75, 2, 3");
}

/// An orbital diagram input's row label, a string id in its grid, is
/// saved as its text and comes back after a reload (CORE-REQUESTS row 62).
#[test]
fn an_orbital_diagram_row_label_comes_back() {
    let src = r#"<orbitalDiagramInput name="od"/><p name="p">$od</p>"#;
    let mut doc = load(src).unwrap();
    let c = doc.resolve_path("od").unwrap();
    doc.act(c, "addRow", &[]);
    let id = doc.typed_text("1s");
    doc.act(c, "updateRowText", &[id]);
    let shown = |d: &Document| d.rendered_text(d.resolve_path("p").unwrap());
    let before = shown(&doc);
    assert!(before.contains(r#""orbitalText":"1s""#), "{before}");
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(shown(&fresh), before);
}

/// So is one over a label its `prefill` gives, whether the diagram is known
/// at compile or followed, and with it all that was changed of a diagram
/// followed.
#[test]
fn an_orbital_diagram_row_label_over_its_prefill_comes_back() {
    for prefill in [
        r#"prefill="(ud)" prefillLabel="1s""#,
        r#"prefill="$c.orbitalDiagram""#,
        r#"prefill="$d.orbitalDiagram""#,
    ] {
        let src = format!(
            r#"<atom name="c" atomicNumber="6"/><mathInput name="n" prefill="6"/><atom name="d" atomicNumber="$n"/><orbitalDiagramInput name="od" {prefill}/><p name="p">$od</p>"#
        );
        let mut doc = load(&src).unwrap();
        let c = doc.resolve_path("od").unwrap();
        doc.act(c, "selectRow", &[1.0]);
        let id = doc.typed_text("mine");
        doc.act(c, "updateRowText", &[id]);
        doc.act(c, "addBox", &[]);
        let shown = |d: &Document| d.rendered_text(d.resolve_path("p").unwrap());
        let before = shown(&doc);
        assert!(before.contains(r#""orbitalText":"mine""#), "{before}");
        let mut fresh = load(&src).unwrap();
        fresh.restore_state(&doc.save_state()).unwrap();
        assert_eq!(shown(&fresh), before, "{prefill}");
    }
}

/// A list of its own entries with a `maxNumber` keeps a write through a
/// reload: its given list, in a hidden port, is saved by its given id
/// (#4112).
#[test]
fn a_capped_list_write_comes_back() {
    let src = r#"<list name="m" type="number" maxNumber="2">5 6</list><updateValue name="one" target="$m" newValue="7"/>"#;
    let mut doc = load(src).unwrap();
    let c = doc.resolve_path("one").unwrap();
    doc.act(c, "updateValue", &[]);
    let shown = |d: &Document| d.rendered_text(d.resolve_path("m").unwrap());
    assert_eq!(shown(&doc), "7");
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(shown(&fresh), "7");
}

// A coordinate that is no number is saved as the math it stands for, and
// comes back a symbolic number (ADR 0139), not the plain NaN.
#[test]
fn a_coordinate_that_is_no_number_comes_back_as_its_math() {
    let src = r#"<graph><point name="p">(1,2)</point></graph><p name="t">$p $p.x</p>"#;
    let mut doc = load(src).unwrap();
    let p = doc.resolve_path("p").unwrap();
    let h = doc.parse_math_for(p, "b+1").unwrap();
    let cell = doc.cell("p", "x").unwrap();
    doc.request(&[Request {
        cell,
        value: cells_core::program::symbolic(h as u32),
    }]);
    let saved = doc.save_state();
    let state: serde_json::Value = serde_json::from_str(&saved).unwrap();
    assert_eq!(
        state["state"],
        serde_json::json!([[[], "p", "x", "s", "b + 1"]])
    );
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    let text = |d: &Document| d.rendered_text(d.resolve_path("t").unwrap());
    assert_eq!(text(&fresh), "(b + 1, 2) b + 1");
    assert_eq!(text(&fresh), text(&doc));
}

// A value written to a simplified math of text alone is its state (#4325),
// saved and restored: after a reload it shows what was written, simplified,
// and not its text (#4042 7998769036); a tuple's entries too.
#[test]
fn a_value_written_to_a_simplified_math_comes_back() {
    let src = r#"<mathInput name="mi"/><p name="p"><math simplify name="x">x</math> <math name="c" extend="$x"/> <math name="t" simplify>(x, y)</math></p>
<updateValue triggerWith="$mi" target="$x" newValue="$x+$mi"/>
<updateValue triggerWith="$mi" target="$t" newValue="(x+x, $mi)"/>"#;
    let mut doc = load(src).unwrap();
    type_into(&mut doc, "mi", "2x");
    type_into(&mut doc, "mi", "y");
    let shown = |doc: &Document| ["x", "c", "t"].map(|n| common::text(doc, n));
    assert_eq!(shown(&doc), ["3 x + y", "3 x + y", "(2 x, y)"]);
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&doc.save_state()).unwrap();
    assert_eq!(shown(&fresh), shown(&doc));
}

// An extend that writes settings of its own shares its source's edit as it
// shares the edit's base (CORE-REQUESTS row 112): typed into last and not
// entered, the edit is entered at the reload, and none typed in another
// input before it comes back in its place.
#[test]
fn an_edit_typed_into_an_extend_with_its_own_settings_comes_back() {
    let src = r#"<textInput name="a" expanded/><textInput name="x" extend="$a"/>
<textInput name="z" extend="$a" width="60%"/><p name="p">$a</p>"#;
    let edit = |doc: &mut Document, name: &str, s: &str| {
        let c = doc.resolve_path(name).unwrap();
        let id = doc.typed_text(s);
        doc.act(c, "updateImmediateValue", &[id]);
    };
    let enter = |doc: &mut Document, name: &str| {
        let c = doc.resolve_path(name).unwrap();
        doc.act(c, "updateValue", &[]);
    };
    let mut doc = load(src).unwrap();
    edit(&mut doc, "x", "x+1\n");
    enter(&mut doc, "x");
    edit(&mut doc, "x", "x+1\nx+1");
    edit(&mut doc, "z", "x+1\nx+1\nx+1\n");
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&doc.save_state()).unwrap();
    assert_eq!(common::text(&fresh, "p"), "x+1\nx+1\nx+1\n");
}

/// A number with `valueOnNaN` holds a value of its own under it, which
/// an input bound to it writes (as the bridge does, a request on the
/// input's value): saved and back after a reload, not the fallback again
/// (docs/tags/number.md, #2987, #3821).
#[test]
fn an_entry_written_to_a_number_with_a_value_on_nan_comes_back() {
    let enter = |doc: &mut Document, input: &str, value: f64| {
        let cell = doc.cell(input, "value").unwrap();
        let changed = doc.cell(input, "valueChanged").unwrap();
        doc.request(&[
            Request { cell, value },
            Request {
                cell: changed,
                value: 1.0,
            },
        ]);
    };
    let src =
        r#"<p name="p"><number name="n" valueOnNaN="5"/></p><mathInput name="mi">$n</mathInput>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(common::text(&doc, "p"), "5");
    enter(&mut doc, "mi", 0.75);
    assert_eq!(common::text(&doc, "p"), "0.75");
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&doc.save_state()).unwrap();
    assert_eq!(common::text(&fresh, "p"), "0.75");

    let src = r#"<p name="p"><number name="n"><number/></number>|<number name="o" valueOnNaN="5"><number/></number>|<number name="i"><number valueOnNaN="5"/></number></p><mathInput name="mn">$n</mathInput><mathInput name="mo">$o</mathInput><mathInput name="mi">$i</mathInput>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(common::text(&doc, "p"), "NaN|5|5");
    for input in ["mn", "mo", "mi"] {
        enter(&mut doc, input, 0.75);
    }
    assert_eq!(common::text(&doc, "p"), "0.75|0.75|0.75");
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&doc.save_state()).unwrap();
    assert_eq!(common::text(&fresh, "p"), "0.75|0.75|0.75");
}

/// An infinite number, such as a vertical segment's slope, comes back as
/// itself: JSON has none, and `null` is NaN (#4125).
#[test]
fn an_infinite_number_comes_back() {
    let src = r#"<number name="m">1</number><number name="k">1</number>
<numberInput name="w" value="3"/><numberInput name="q" value="3"/>
<graph><lineSegment name="s" endpoints="(0,0)" slope="$m"/>
<lineSegment name="t" endpoints="(1,1)" slope="-$k"/></graph>"#;
    let mut doc = load(src).unwrap();
    for (name, x, y) in [("s", 0.0, -3.0), ("t", 1.0, -2.0)] {
        let requests = [("x2", x), ("y2", y)].map(|(prop, value)| Request {
            cell: doc.cell(name, prop).unwrap(),
            value,
        });
        doc.request(&requests);
    }
    set(&mut doc, "w", "value", 4.5);
    set(&mut doc, "q", "value", f64::NAN);
    let ends = |doc: &Document, name| ["x1", "y1", "x2", "y2"].map(|p| v(doc, name, p));
    let was = [[0.0, 0.0, 0.0, -3.0], [1.0, 1.0, 1.0, -2.0]];
    assert_eq!([ends(&doc, "s"), ends(&doc, "t")], was);

    let state = doc.save_state();
    let saved: serde_json::Value = serde_json::from_str(&state).unwrap();
    let kept = |name: &str| {
        let entries = saved["state"].as_array().unwrap();
        let mut of = entries.iter().filter(|e| e[1] == name && e[2] == "value");
        of.next().unwrap_or_else(|| panic!("{name} in {state}"))[4].clone()
    };
    assert_eq!(kept("m"), "Infinity");
    assert_eq!(kept("k"), "-Infinity");
    assert_eq!(kept("w"), 4.5);
    assert_eq!(kept("q"), serde_json::Value::Null);

    let mut fresh = load(src).unwrap();
    fresh.restore_state(&state).unwrap();
    assert_eq!(v(&fresh, "m", "value"), f64::INFINITY);
    assert_eq!(v(&fresh, "k", "value"), f64::NEG_INFINITY);
    assert!(v(&fresh, "q", "value").is_nan());
    assert_eq!([ends(&fresh, "s"), ends(&fresh, "t")], was);
    assert_eq!(fresh.save_state(), state);
}

/// `src` loaded with `state` restored.
fn reloaded(src: &str, state: &str) -> Document {
    let mut fresh = load(src).unwrap();
    fresh.restore_state(state).unwrap();
    fresh
}

const WITHHELD: &str = r#"<mathInput name="n" prefill="3"/><numberInput name="from" value="1"/>
<repeatForSequence name="r" from="$from" length="$n" valueName="v">
<textInput name="t"/><mathInput name="m"/><answer name="a"><mathInput name="ai"/><award>$v</award></answer>
<graph><point name="q" x="$v" y="0"/><point name="u" x="0" y="0"/></graph></repeatForSequence>"#;

/// What a reader did in iteration 3 of `WITHHELD`.
fn work_in_the_third(doc: &mut Document) {
    type_text(doc, "r[3].t", "mine");
    type_into(doc, "r[3].m", "x+1");
    type_into(doc, "r[3].ai", "3");
    doc.submit(doc.resolve_path("r[3].a").unwrap());
    set(doc, "r[3].u", "x", 5.0);
}

fn third(doc: &Document) -> (String, String, String, f64, f64, f64) {
    (
        doc.text_value(doc.cell("r[3].t", "value").unwrap()),
        doc.math_text(doc.cell("r[3].m", "value").unwrap()),
        doc.math_text(doc.cell("r[3].ai", "value").unwrap()),
        v(doc, "r[3].a", "creditAchieved"),
        v(doc, "r[3].u", "x"),
        v(doc, "r[3].q", "x"),
    )
}

/// An iteration withheld at a save comes back with what the reader did in
/// it, whether the save was made as it was dropped or by a later session
/// that never showed it (#3795).
#[test]
fn an_iteration_withheld_at_a_save_comes_back_as_it_was() {
    let mut doc = load(WITHHELD).unwrap();
    work_in_the_third(&mut doc);
    let was = third(&doc);
    assert_eq!((was.0.as_str(), was.3, was.4), ("mine", 1.0, 5.0));
    let shown = doc.save_state();

    set(&mut doc, "n", "value", 1.0);
    let state = doc.save_state();
    // Saved again while its values wait: the same, once and twice over.
    let mut again = reloaded(WITHHELD, &state);
    assert_eq!(again.save_state(), state);
    let mut twice = reloaded(WITHHELD, &again.save_state());
    assert_eq!(twice.save_state(), state);
    for doc in [&mut doc, &mut again, &mut twice] {
        assert!(doc.cell("r[3].t", "value").is_none());
        set(doc, "n", "value", 3.0);
        assert_eq!(third(doc), was);
        assert_eq!(v(doc, "r[2].u", "x"), 0.0);
        // Nothing is withheld now: each value is saved once, by its cell.
        let entries = |s: &str| {
            let saved: serde_json::Value = serde_json::from_str(s).unwrap();
            let state = saved["state"].as_array().unwrap().iter();
            let mut of: Vec<String> = state.map(|e| e.to_string()).collect();
            of.retain(|e| !e.starts_with(r#"[[],"n","#));
            of.sort();
            of
        };
        assert_eq!(entries(&doc.save_state()), entries(&shown));
    }
}

/// One that never comes back is kept for a later session, and gives its
/// values to no other iteration.
#[test]
fn an_iteration_that_does_not_come_back_gives_its_values_to_no_other() {
    let mut doc = load(WITHHELD).unwrap();
    work_in_the_third(&mut doc);
    set(&mut doc, "n", "value", 1.0);
    let mut fresh = reloaded(WITHHELD, &doc.save_state());
    set(&mut fresh, "n", "value", 2.0);
    for i in [1, 2] {
        assert_eq!(v(&fresh, &format!("r[{i}].u"), "x"), 0.0);
        assert_eq!(v(&fresh, &format!("r[{i}].a"), "creditAchieved"), 0.0);
        let t = fresh.cell(&format!("r[{i}].t"), "value").unwrap();
        assert_eq!(fresh.text_value(t), "");
    }
    let mut later = reloaded(WITHHELD, &fresh.save_state());
    set(&mut later, "n", "value", 3.0);
    assert_eq!(v(&later, "r[3].u", "x"), 5.0);
}

/// With the repeat's source changed while the iteration is withheld, before
/// the save or after it, the iteration is what it is without a reload.
#[test]
fn a_withheld_iteration_whose_source_changed_comes_back_as_without_a_reload() {
    let run = |reload_before: bool, reload_after: bool| {
        let mut doc = load(WITHHELD).unwrap();
        work_in_the_third(&mut doc);
        set(&mut doc, "n", "value", 1.0);
        if reload_before {
            doc = reloaded(WITHHELD, &doc.save_state());
        }
        set(&mut doc, "from", "value", 10.0);
        if reload_after {
            doc = reloaded(WITHHELD, &doc.save_state());
        }
        set(&mut doc, "n", "value", 4.0);
        assert_eq!(v(&doc, "r[4].u", "x"), 0.0);
        third(&doc)
    };
    let kept = run(false, false);
    assert_eq!(kept.5, 12.0);
    assert_eq!(run(true, false), kept);
    assert_eq!(run(false, true), kept);
    assert_eq!(run(true, true), kept);

    // An edit of the DoenetML that takes the point away leaves nothing of
    // it, and what is still there comes back.
    let mut doc = load(WITHHELD).unwrap();
    work_in_the_third(&mut doc);
    set(&mut doc, "n", "value", 1.0);
    let edited = WITHHELD.replace(r#"<point name="u" x="0" y="0"/>"#, "");
    let mut fresh = reloaded(&edited, &doc.save_state());
    assert!(!fresh.save_state().contains(r#""u""#));
    set(&mut fresh, "n", "value", 3.0);
    let t = fresh.cell("r[3].t", "value").unwrap();
    assert_eq!(fresh.text_value(t), "mine");
}

/// An iteration inside a withheld one, and one withheld twice with a change
/// between, come back as last left.
#[test]
fn nested_and_changed_withheld_iterations_come_back_as_last_left() {
    let src = r#"<mathInput name="n" prefill="2"/><mathInput name="k" prefill="2"/>
<repeatForSequence name="r" length="$n"><repeatForSequence name="s" length="$k"><numberInput name="i" value="0"/></repeatForSequence></repeatForSequence>"#;
    let mut doc = load(src).unwrap();
    set(&mut doc, "r[2].s[2].i", "value", 7.0);
    set(&mut doc, "k", "value", 1.0);
    set(&mut doc, "n", "value", 1.0);
    let mut fresh = reloaded(src, &doc.save_state());
    set(&mut fresh, "n", "value", 2.0);
    set(&mut fresh, "k", "value", 2.0);
    assert_eq!(v(&fresh, "r[2].s[2].i", "value"), 7.0);
    assert_eq!(v(&fresh, "r[1].s[2].i", "value"), 0.0);
    // Changed again, while there and withheld again, by the outer count,
    // the inner one or both: one entry for its path, the last value.
    set(&mut fresh, "r[2].s[2].i", "value", 8.0);
    let entries_of_i = |doc: &Document| {
        let saved: serde_json::Value = serde_json::from_str(&doc.save_state()).unwrap();
        let entries = saved["state"].as_array().unwrap().clone();
        let paths: std::collections::HashSet<String> = entries
            .iter()
            .map(|e| format!("{} {} {}", e[0], e[1], e[2]))
            .collect();
        assert_eq!(paths.len(), entries.len(), "a path saved twice: {saved}");
        let of_i = entries
            .into_iter()
            .filter(|e| e[0] != serde_json::json!([]));
        of_i.map(|e| e[4].clone()).collect::<Vec<_>>()
    };
    assert_eq!(entries_of_i(&fresh), [8.0]);
    let mut value = 8.0;
    for counts in [&["n"][..], &["k"], &["n", "k"], &["k", "n"]] {
        for name in counts {
            set(&mut fresh, name, "value", 1.0);
            assert_eq!(entries_of_i(&fresh), [value]);
        }
        let mut later = reloaded(src, &fresh.save_state());
        for doc in [&mut fresh, &mut later] {
            for name in counts {
                set(doc, name, "value", 2.0);
                assert_eq!(entries_of_i(doc), [value]);
            }
            assert_eq!(v(doc, "r[2].s[2].i", "value"), value);
            set(doc, "r[2].s[2].i", "value", value + 1.0);
            assert_eq!(entries_of_i(doc), [value + 1.0]);
        }
        value += 1.0;
    }
}

/// A text that reads "Infinity" is a text still (#4125).
#[test]
fn a_text_infinity_stays_a_text() {
    let src = r#"<textInput name="t"/><text name="x">$t</text>"#;
    let mut doc = load(src).unwrap();
    type_text(&mut doc, "t", "Infinity");
    let fresh = reloaded(src, &doc.save_state());
    let t = fresh.cell("t", "value").unwrap();
    assert_eq!(fresh.text_value(t), "Infinity");
}

/// A copy with state made in an iteration keeps what it took, though the
/// iteration is withheld at the save and its source changes after.
#[test]
fn a_copy_made_in_a_withheld_iteration_keeps_its_own_state() {
    let src = r#"<mathInput name="n" prefill="2"/><graph><point name="P" x="1" y="2"/></graph>
<graph><repeatForSequence name="r" length="$n"><point name="q" copy="$P"/></repeatForSequence></graph>"#;
    let run = |reload: bool| {
        let mut doc = load(src).unwrap();
        set(&mut doc, "n", "value", 1.0);
        if reload {
            doc = reloaded(src, &doc.save_state());
        }
        set(&mut doc, "P", "x", 9.0);
        set(&mut doc, "n", "value", 2.0);
        [v(&doc, "r[1].q", "x"), v(&doc, "r[2].q", "x")]
    };
    assert_eq!(run(false), [1.0, 1.0]);
    assert_eq!(run(true), [1.0, 1.0]);
}

/// Each input the case runner has no step for, changed as a reader would,
/// saved and reloaded into a fresh document (exit criterion 4): what it
/// shows, the values `props` names (credit among them) and a second save
/// are the same. The case runner's own save-and-reload check covers the
/// inputs its steps act on (`roundTripCoverage.test.ts`).
fn round_trips(src: &str, act: impl Fn(&mut Document), props: &[(&str, &str)]) {
    let mut doc = load(src).unwrap();
    act(&mut doc);
    let saved = doc.save_state();
    let state: serde_json::Value = serde_json::from_str(&saved).unwrap();
    assert!(
        state["state"].as_array().is_some_and(|a| !a.is_empty()),
        "{src} saved nothing"
    );
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    let root = cells_core::CompIdx::new(0);
    assert_eq!(fresh.rendered_text(root), doc.rendered_text(root), "{src}");
    for &(name, prop) in props {
        let (a, b) = (v(&doc, name, prop), v(&fresh, name, prop));
        assert!(
            a == b || (a.is_nan() && b.is_nan()),
            "{name}.{prop}: {a} came back {b}"
        );
    }
    assert_eq!(fresh.save_state(), saved, "a second save of {src}");
}

fn act_on(doc: &mut Document, name: &str, action: &str, args: &[f64]) {
    let c = doc.resolve_path(name).unwrap();
    doc.act(c, action, args);
}

#[test]
fn a_fraction_input_round_trips() {
    round_trips(
        r#"<fractionInput name="fi"/><p name="p">$fi</p>
<answer name="a"><award referencesAreResponses="$fi"><when>$fi = 2/3</when></award></answer>"#,
        |doc| {
            type_into(doc, "fi[1]", "2");
            type_into(doc, "fi[2]", "3");
            let a = doc.resolve_path("a").unwrap();
            doc.submit(a);
        },
        &[("fi", "value"), ("a", "creditAchieved")],
    );
}

/// The math as typed, its number, and what reads the exact number (a sum, a
/// `<number>`), of numbers a float holds and of ones it rounds.
#[test]
fn a_math_typed_in_a_number_round_trips_as_typed() {
    for (typed, shown, number) in [
        ("1+1", "1 + 1", 2.0),
        ("1/3+1/3", "1/3 + 1/3", 2.0 / 3.0),
        ("0.1+0.2", "0.1 + 0.2", 0.1 + 0.2),
        (
            "9007199254740993+0",
            "9007199254740993 + 0",
            9007199254740992.0,
        ),
    ] {
        let enter = |doc: &mut Document| {
            type_into(doc, "i", typed);
            let m = doc.resolve_path("m").unwrap();
            assert_eq!(doc.rendered_text(m), shown);
            let value = v(doc, "m", "value");
            assert!((value - number).abs() <= 1e-15 * number, "{typed}: {value}");
        };
        round_trips(
            r#"<math name="m">3</math><mathInput name="i">$m</mathInput>
<p><math simplify>$m+1</math> <number name="n">$m</number> <number name="k">$m*3</number></p>"#,
            enter,
            &[("m", "value"), ("n", "value"), ("k", "value")],
        );
    }
}

#[test]
fn a_matrix_input_round_trips() {
    round_trips(
        r#"<matrixInput name="m" numRows="2" numColumns="2"/><p name="p">$m</p>"#,
        |doc| {
            type_into(doc, "m[1][1][1]", "1");
            type_into(doc, "m[2][1][2]", "x");
        },
        &[],
    );
}

#[test]
fn a_parsons_round_trips() {
    round_trips(
        r#"<parsons name="sel" shuffle="false">
  <block indent="0">a</block><block indent="1">b</block><block indent="1">c</block>
  <block distractor>d</block>
</parsons>
<answer name="ans"><award><when>$sel.correct</when></award></answer>"#,
        |doc| {
            act_on(
                doc,
                "sel",
                "updateArrangement",
                &[1.0, 2.0, 3.0, 0.0, 1.0, 1.0],
            );
            act_on(doc, "ans", "submitAnswer", &[]);
        },
        &[("sel", "correct"), ("ans", "creditAchieved")],
    );
}

#[test]
fn a_matching_round_trips() {
    round_trips(
        r#"<matching name="m" shuffleOrder="false">
  <match><premise>A</premise><response>1</response></match>
  <match><premise>B</premise><response>2</response></match>
  <response>3</response></matching>"#,
        |doc| {
            act_on(doc, "m", "setMatch", &[1.0, 1.0]);
            act_on(doc, "m", "setMatch", &[2.0, 3.0]);
            act_on(doc, "m", "submitAnswer", &[]);
        },
        &[("m", "creditAchieved")],
    );
}

#[test]
fn a_card_sort_round_trips() {
    round_trips(
        r#"<cardSort name="s" shuffleOrder="false">
  <pile><card>a1</card><card>a2</card></pile>
  <pile><card>b1</card><card>b2</card></pile>
</cardSort>"#,
        |doc| {
            act_on(doc, "s", "setMatchWith", &[1.0, 2.0]);
            act_on(doc, "s", "setMatch", &[3.0, 0.0]);
            act_on(doc, "s", "submitAnswer", &[]);
        },
        &[("s", "creditAchieved")],
    );
}

#[test]
fn a_pretzel_round_trips() {
    round_trips(
        r#"<pretzel name="p">
  <problem name="q1"><statement>What is 1+1?</statement><answer>2</answer></problem>
  <problem name="q2"><statement>What is 1+2?</statement><answer>3</answer></problem>
</pretzel>"#,
        |doc| {
            type_text(doc, "q1[1]", "2");
            type_text(doc, "q2[1]", "1");
            act_on(doc, "p", "submitAnswer", &[]);
        },
        &[("p", "credit"), ("p", "numSubmissions")],
    );
}

#[test]
fn a_subset_of_reals_input_round_trips() {
    round_trips(
        r#"<subsetOfRealsInput name="s"/><p name="p">$s</p>"#,
        |doc| {
            act_on(doc, "s", "addPoint", &[2.2]);
        },
        &[],
    );
}

/// An emptied input leaves the blank in what it is bound to, and a value
/// computed with no result is NaN: each comes back from a reload as it was.
/// An older save wrote both `null`, which is read as the blank.
#[test]
fn a_blank_and_a_nan_come_back_apart() {
    for (made, read) in [
        (
            r#"<graph><circle name="c" radius="3"/></graph>"#,
            "$c.radius",
        ),
        (r#"<graph><point name="c" x="3" y="1"/></graph>"#, "$c.x"),
        (
            r#"<graph><angle name="c" radians="3"/></graph>"#,
            "$c.radians",
        ),
        (r#"<math name="c">3</math>"#, "$c"),
    ] {
        let src =
            format!(r#"{made}<mathInput name="i" bindValueTo="{read}"/><p name="p">{read}</p>"#);
        let mut doc = load(&src).unwrap();
        set(&mut doc, "i", "value", f64::NAN);
        assert_eq!(common::text(&doc, "p"), "＿", "{src}");
        let state = doc.save_state();
        let fresh = reloaded(&src, &state);
        assert_eq!(common::text(&fresh, "p"), "＿", "{src} after a reload");
        assert_eq!(fresh.save_state(), state, "{src}");
    }

    let src = r#"<graph><point name="c" x="3" y="1"/></graph><p name="p">$c.x</p>"#;
    let mut doc = load(src).unwrap();
    common::set_unchecked(&mut doc, "c", "x", f64::NAN);
    assert_eq!(common::text(&doc, "p"), "NaN");
    let state = doc.save_state();
    let fresh = reloaded(src, &state);
    assert_eq!(common::text(&fresh, "p"), "NaN");
    assert_eq!(fresh.save_state(), state);
    let older = state.replace(r#"{"nan":true}"#, "null");
    assert_ne!(older, state);
    assert_eq!(common::text(&reloaded(src, &older), "p"), "＿");
}

/// A copy of a list of points holds points of its own: an entry of it named
/// by an index is the copy's, not its source's (COPIES-1.1, #4438), before
/// and after a reload; an extend stays linked.
#[test]
fn an_entry_of_a_copied_list_of_points_is_the_copys() {
    for how in ["copy", "copyWithState", "extend"] {
        for (list, read) in [
            (format!(r#"<list name="c" {how}="$l"/>"#), "$c[2]"),
            (format!(r#"<p name="b" {how}="$a"/>"#), "$b.l[2]"),
        ] {
            let src = format!(
                r#"<p name="a"><list name="l" type="point">(1,2) (3,4)</list></p>{list}<mathInput name="i" bindValueTo="{read}"/><p name="p">$l[2]|{read}</p>"#
            );
            let mut doc = load(&src).unwrap();
            assert_eq!(common::text(&doc, "p"), "(3, 4)|(3, 4)", "{src}");
            common::type_into(&mut doc, "i", "(7,8)");
            let (source, shown) = match how {
                "extend" => ("(1, 2), (7, 8)", "(7, 8)|(7, 8)"),
                _ => ("(1, 2), (3, 4)", "(3, 4)|(7, 8)"),
            };
            assert_eq!(common::text(&doc, "a"), source, "{src}");
            assert_eq!(common::text(&doc, "p"), shown, "{src}");
            let fresh = reloaded(&src, &doc.save_state());
            assert_eq!(common::text(&fresh, "a"), source, "{src} after a reload");
            assert_eq!(common::text(&fresh, "p"), shown, "{src} after a reload");
        }
    }
}

/// A copy of a list holds components of its own: what is typed into an entry
/// of it, or into a component named in it, leaves its source and the copies
/// of either as they are (COPIES-1.1, #4438), before and after a reload.
#[test]
fn a_component_in_a_copied_list_is_the_copys() {
    let l = r#"<list name="l" type="math">a <math name="h">3</math></list>"#;
    for (copies, read) in [
        (r#"<list name="c" copy="$l"/>"#, "$c[2]"),
        (r#"<list name="c" copy="$l"/>"#, "$c.h"),
        (r#"<list name="c" copyWithState="$l"/>"#, "$c[2]"),
        (r#"<list name="c" copy="$l" displayDigits="4"/>"#, "$c[2]"),
        (
            r#"<list name="b" extend="$l"/><list name="c" copy="$b"/>"#,
            "$c[2]",
        ),
        (
            r#"<list name="b" copy="$l"/><list name="c" copy="$b"/>"#,
            "$c.h",
        ),
        (r#"<p name="q" copy="$a"/>"#, "$q.l[2]"),
        (
            r#"<repeatForSequence name="r" length="2"><list name="c" copy="$l"/></repeatForSequence>"#,
            "$r[2].c.h",
        ),
    ] {
        let src = format!(
            r#"<p name="a">{l}</p>{copies}<mathInput name="i" bindValueTo="{read}"/><p name="p">$l|$l.h|{read}</p>"#
        );
        let mut doc = load(&src).unwrap();
        assert_eq!(common::text(&doc, "p"), "a, 3|3|3", "{src}");
        type_into(&mut doc, "i", "r");
        assert_eq!(common::text(&doc, "p"), "a, 3|3|r", "{src}");
        let fresh = reloaded(&src, &doc.save_state());
        assert_eq!(
            common::text(&fresh, "p"),
            "a, 3|3|r",
            "{src} after a reload"
        );
    }
}

/// So does a copy of a list with a list in it that an input writes whole, any
/// count: the copy's own list is among the copy's items.
#[test]
fn a_list_in_a_copied_list_written_whole_is_the_copys() {
    let w = r#"<list name="w" type="math">3 <list name="ml" type="math">1 2</list></list>"#;
    let iw = r#"<mathInput list name="iw">$ml</mathInput>"#;
    for (copies, of) in [
        (r#"<list name="c" copy="$w"/>"#, "$c"),
        (r#"<list name="c" copy="$w" displayDigits="3"/>"#, "$c"),
        (
            r#"<list name="b" copy="$w"/><list name="c" copy="$b"/>"#,
            "$c",
        ),
        (r#"<p name="q" copy="$a"/>"#, "$q.w"),
    ] {
        let src = format!(
            r#"<p name="a">{w}</p>{iw}{copies}<mathInput list name="k">{of}.ml</mathInput><p name="p">$w|{of}|{of}.ml</p>"#
        );
        let mut doc = load(&src).unwrap();
        assert_eq!(common::text(&doc, "p"), "3, 1, 2|3, 1, 2|1, 2", "{src}");
        type_into(&mut doc, "k", "8");
        assert_eq!(common::text(&doc, "p"), "3, 1, 2|3, 8|8", "{src}");
        type_into(&mut doc, "iw", "5, 6, 7");
        assert_eq!(common::text(&doc, "p"), "3, 5, 6, 7|3, 8|8", "{src}");
        let fresh = reloaded(&src, &doc.save_state());
        assert_eq!(common::text(&fresh, "p"), "3, 5, 6, 7|3, 8|8", "{src}");
    }
    // In an iteration, with settings of its own or none.
    for own in ["", r#" displayDigits="3""#] {
        let src = format!(
            r#"{w}{iw}<repeatForSequence name="r" length="2"><list name="c" copy="$w"{own}/></repeatForSequence><p name="p">$w|$r[2].c</p>"#
        );
        let mut doc = load(&src).unwrap();
        type_into(&mut doc, "iw", "5");
        assert_eq!(common::text(&doc, "p"), "3, 5|3, 1, 2", "{src}");
    }
}

/// What a reader writes into a value of a `<repeatForSequence>` of math or
/// letters with `fixed="false"` is saved by its position, and a reload
/// keeps it (SAVING-2.1, INHERITANCE-2.3).
#[test]
fn a_value_written_into_a_typed_sequence_repeat_is_kept_through_a_reload() {
    let src = r#"<p name="pm"><repeatForSequence name="rm" type="math" from="x" step="y" length="3" valueName="v" fixed="false"><math>$v</math></repeatForSequence></p>
<p name="pl"><repeatForSequence name="rl" type="letters" from="a" to="c" valueName="v" fixed="false"><text>$v</text></repeatForSequence></p>
<mathInput name="im" bindValueTo="$rm[2]"/><textInput name="il" bindValueTo="$rl[2]"/>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(unsaved_essentials(&doc), Vec::<String>::new());
    type_into(&mut doc, "im", "z");
    type_text(&mut doc, "il", "zz");
    let shown = |doc: &Document| (common::text(doc, "pm"), common::text(doc, "pl"));
    assert_eq!(shown(&doc), ("x, z, x + 2 y".into(), "a, zz, c".into()));
    let mut reloaded = load(src).unwrap();
    reloaded.restore_state(&doc.save_state()).unwrap();
    assert_eq!(shown(&reloaded), shown(&doc));
}

/// A drag of the second point of a line given by a point and a slope
/// writes its slope, which is saved, and a reload keeps the line where the
/// reader left it (SAVING-2.1).
#[test]
fn a_lines_slope_a_drag_wrote_is_kept_through_a_reload() {
    let src = r#"<graph><line name="l" through="(1,2)" slope="3"/></graph>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(unsaved_essentials(&doc), Vec::<String>::new());
    let t = doc.request(&[
        common::req(&doc, "l", "x2", 5.0),
        common::req(&doc, "l", "y2", 1.0),
    ]);
    assert!(t.dropped.is_empty());
    let mut reloaded = load(src).unwrap();
    reloaded.restore_state(&doc.save_state()).unwrap();
    for prop in ["x1", "y1", "x2", "y2"] {
        assert_eq!(v(&reloaded, "l", prop), v(&doc, "l", prop), "{prop}");
    }
    assert_eq!(v(&doc, "l", "x2"), 5.0);
}

/// A drag of the second point of a line given by a direction, parallel
/// or perpendicular, writes that direction, which is saved, and a reload
/// keeps the line where the reader left it (SAVING-2.1).
#[test]
fn a_lines_direction_a_drag_wrote_is_kept_through_a_reload() {
    for by in ["parallelTo", "perpendicularTo"] {
        let src = format!(r#"<graph><line name="l" through="(1,2)" {by}="(1,1)"/></graph>"#);
        let mut doc = load(&src).unwrap();
        assert_eq!(unsaved_essentials(&doc), Vec::<String>::new(), "{by}");
        let t = doc.request(&[
            common::req(&doc, "l", "x2", 5.0),
            common::req(&doc, "l", "y2", 1.0),
        ]);
        assert!(t.dropped.is_empty(), "{by}");
        let mut reloaded = load(&src).unwrap();
        reloaded.restore_state(&doc.save_state()).unwrap();
        for prop in ["x1", "y1", "x2", "y2"] {
            assert_eq!(v(&reloaded, "l", prop), v(&doc, "l", prop), "{by} {prop}");
        }
        assert_eq!(v(&doc, "l", "x2"), 5.0, "{by}");
    }
}

/// A response submitted blank comes back as the blank it showed (`＿`), not
/// as nothing (SAVING-2.1, VALUES-2.5). A save made before the two were
/// told apart holds `null`, and is restored as it was.
#[test]
fn a_blank_submitted_comes_back_as_the_blank() {
    let src = r#"<answer name="a"><mathInput name="mi" prefill="x"/><award><math>y</math></award></answer>"#;
    let shown = |doc: &Document| doc.math_text(doc.cell("a", "submitted").unwrap());
    let mut doc = load(src).unwrap();
    type_into(&mut doc, "mi", "");
    doc.submit(doc.resolve_path("a").unwrap());
    assert_eq!(shown(&doc), "＿");
    let saved = doc.save_state();
    let mut reloaded = load(src).unwrap();
    reloaded.restore_state(&saved).unwrap();
    assert_eq!(shown(&reloaded), "＿");
    assert_eq!(reloaded.save_state(), saved);

    let mut earlier: serde_json::Value = serde_json::from_str(&saved).unwrap();
    for entry in earlier["state"].as_array_mut().unwrap() {
        if entry[4].get("blank").is_some() {
            entry[4] = serde_json::Value::Null;
        }
    }
    assert_ne!(earlier.to_string(), saved);
    let mut reloaded = load(src).unwrap();
    reloaded.restore_state(&earlier.to_string()).unwrap();
    assert_eq!(shown(&reloaded), "");
    assert_eq!(v(&reloaded, "a", "numSubmissions"), 1.0);
}

/// A point written as text beside one in a sort or a shuffle, dragged, is
/// where the reader left it after a reload, and so is its place in the order
/// (SAVING-2.1, LISTS-1.2).
#[test]
fn a_point_written_as_text_in_a_sort_stays_where_it_was_dragged() {
    for list in ["sort", "shuffle"] {
        let src =
            format!(r#"<graph><{list} name="s">(3,4) <point>(5,2)</point> (7,1)</{list}></graph>"#);
        let cells = |doc: &Document, prop: &str| {
            let s = doc.resolve_path("s").unwrap();
            doc.prop_cells(s, prop).unwrap()
        };
        let all = |doc: &Document| -> Vec<f64> {
            ["values", "componentOrder"]
                .iter()
                .flat_map(|prop| cells(doc, prop))
                .map(|c| doc.cells[c.index()])
                .collect()
        };
        let mut doc = load(&src).unwrap();
        let start = all(&doc);
        for (k, value) in [(0, 6.0), (1, -3.5), (5, 8.0)] {
            let cell = cells(&doc, "values")[k];
            assert!(doc.request(&[Request { cell, value }]).dropped.is_empty());
        }
        assert_ne!(all(&doc), start, "{list}");
        let mut reloaded = load(&src).unwrap();
        reloaded.restore_state(&doc.save_state()).unwrap();
        assert_eq!(all(&reloaded), all(&doc), "{list}");
    }
}

/// What a reader types in a text input holding a conditional of texts, in
/// the case shown or while it shows none, is there after a reload
/// (SAVING-2.1).
#[test]
fn a_text_typed_over_a_conditional_is_kept_through_a_reload() {
    for conditional in [
        r#"<conditionalContent condition="$b">$w</conditionalContent>"#,
        r#"<conditionalContent><case condition="$b">hi</case><else>bye</else></conditionalContent>"#,
    ] {
        let src = format!(
            r#"<text name="w">hey</text><booleanInput name="b"/>
            <textInput name="t">{conditional}</textInput>"#
        );
        let text = |doc: &Document| doc.text_value(doc.cell("t", "value").unwrap());
        let mut doc = load(&src).unwrap();
        assert_eq!(unsaved_essentials(&doc), Vec::<String>::new());
        for (b, typed) in [(0.0, "foo"), (1.0, "bar")] {
            set(&mut doc, "b", "value", b);
            type_text(&mut doc, "t", typed);
            assert_eq!(text(&doc), typed, "{conditional}");
            let mut reloaded = load(&src).unwrap();
            reloaded.restore_state(&doc.save_state()).unwrap();
            assert_eq!(text(&reloaded), typed, "{conditional}");
            set(&mut reloaded, "b", "value", 0.0);
            assert_eq!(text(&reloaded), "foo", "{conditional}");
        }
    }
}
