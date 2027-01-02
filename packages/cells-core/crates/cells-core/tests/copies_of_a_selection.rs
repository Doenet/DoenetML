//! A copy or an extend of a selection of several is a collection as its
//! source is: as many entries, and their count (CHOICES-1.1, #5392).

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

fn shown(src: &str) -> (String, Vec<String>) {
    let doc = load(src).unwrap();
    let errors = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.code.to_string())
        .collect();
    (doc.rendered_text(doc.resolve_path("p").unwrap()), errors)
}

#[test]
fn a_copy_of_a_selection_of_several_has_its_count_and_entries() {
    // An extend shows the same picks; a copy may draw anew.
    let (p, errors) = shown(
        r#"<selectFromSequence name="x" to="5" numToSelect="2"/>
        <selectFromSequence name="y" copy="$x"/>
        <selectFromSequence name="z" extend="$x"/>
        <p name="p">$y.numItems, $z.numItems, <boolean>$z[1] = $x[1]</boolean>, <boolean>$z[2] = $x[2]</boolean>, <boolean>$y[2] > 0</boolean></p>"#,
    );
    assert_eq!(p, "2, 2, true, true, true");
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn so_has_one_that_writes_what_its_count_does_not_read() {
    let (p, errors) = shown(
        r#"<selectFromSequence name="x" to="5" numToSelect="2"/>
        <selectFromSequence name="y" copy="$x" sort/>
        <selectFromSequence name="z" extend="$x" hide="false"/>
        <p name="p">$y.numItems, $z.numItems, <boolean>$y[2] > 0</boolean>, <boolean>$z[2] = $x[2]</boolean></p>"#,
    );
    assert_eq!(p, "2, 2, true, true");
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn and_an_extend_of_random_numbers() {
    let (p, errors) = shown(
        r#"<selectRandomNumbers name="x" numToSelect="2"/>
        <selectRandomNumbers name="z" extend="$x"/>
        <p name="p">$z.numItems, <boolean>$z[2] = $x[2]</boolean></p>"#,
    );
    assert_eq!(p, "2, true");
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_copy_of_a_selection_of_one_has_no_count_and_one_entry() {
    let (p, errors) = shown(
        r#"<selectFromSequence name="x" to="5" numToSelect="2"/>
        <selectFromSequence name="y" copy="$x"/>
        <p name="p">$y[3]</p>"#,
    );
    assert_eq!(p, "＿");
    assert_eq!(errors, ["cells-no-entry"]);
    let (_, errors) = shown(
        r#"<selectFromSequence name="x" to="5"/>
        <selectFromSequence name="y" copy="$x"/>
        <p name="p">$y.numItems</p>"#,
    );
    assert_eq!(errors, ["doenet-e0106"]);
}

/// A copy of a select that asks for more than its options, writing a count
/// it can pick, picks, and only the source is in error (#5079).
#[test]
fn a_copy_that_writes_its_own_count_of_a_select_in_error_picks() {
    let doc = cells_core::testing::test_utils::load(
        r#"<select name="s" numToSelect="3"><option><text>a</text></option></select>
           <p name="q">[<select copy="$s" numToSelect="1"/>] [<select copy="$s"/>]</p>"#,
    )
    .unwrap();
    let q = doc.resolve_path("q").unwrap();
    assert_eq!(doc.rendered_text(q), "[a] []");
    let errors = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .count();
    assert_eq!(errors, 1);
}
