//! What a reader types into an input or a spreadsheet's cell that shows a
//! value changes that value (INTERACTION-1.1, spreadsheet.reader-edits).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

fn typed_math(source: &str, entries: &[(&str, &str)]) {
    let mut doc = load(source).unwrap();
    for (typed, shows) in entries {
        common::type_into(&mut doc, "i", typed);
        assert_eq!(&text(&doc, "p"), shows, "{source}: {typed}");
    }
}

/// A `<math>` of one number takes a tuple, as one of a letter does, by
/// itself or through a math that shows it alone.
#[test]
fn a_math_of_a_number_takes_a_tuple() {
    typed_math(
        r#"<math name="a">5</math><mathInput name="i" bindValueTo="$a"/><p name="p">$a</p>"#,
        &[
            ("(1,2)", "(1, 2)"),
            ("x", "x"),
            ("(1,2)", "(1, 2)"),
            ("7", "7"),
        ],
    );
    typed_math(
        r#"<math name="k">5</math><math name="a">$k</math><mathInput name="i" bindValueTo="$a"/><p name="p">$a $k</p>"#,
        &[("(1,2)", "(1, 2) (1, 2)"), ("x", "x x"), ("7", "7 7")],
    );
}

/// A coordinate takes none (INTERACTION-1.6, #4857).
#[test]
fn a_coordinate_takes_no_tuple() {
    typed_math(
        r#"<graph><point name="P">(5,6)</point></graph><mathInput name="i" bindValueTo="$P.x"/><p name="p">$P</p>"#,
        &[("(1,2)", "(5, 6)"), ("x", "(x, 6)")],
    );
}

fn typed_cell(value: &str, cell: &str, entries: &[(&str, &str)]) {
    let source = format!(
        r#"{value}<spreadsheet name="s"><row>{cell}</row></spreadsheet><p name="p">$h|$s.cellA1.text</p>"#
    );
    let mut doc = load(&source).unwrap();
    let sheet = doc.resolve_path("s").unwrap();
    for (typed, shows) in entries {
        let id = doc.typed_text(typed);
        doc.act(sheet, "onChange", &[0.0, 0.0, id]);
        assert_eq!(&text(&doc, "p"), shows, "{source}: {typed}");
    }
}

#[test]
fn a_cell_holding_a_value_changes_it() {
    let cell = "<cell>$h</cell>";
    let math = r#"<math name="h">5</math>"#;
    typed_cell(
        math,
        cell,
        &[("7", "7|7"), ("b", "b|b"), ("(1,2)", "(1, 2)|(1, 2)")],
    );
    typed_cell(
        r#"<math name="h">x</math>"#,
        cell,
        &[("7", "7|7"), ("b", "b|b")],
    );
    // A number takes a number alone, a boolean its word.
    typed_cell(
        r#"<number name="h">5</number>"#,
        cell,
        &[("7", "7|7"), ("b", "7|7")],
    );
    typed_cell(
        r#"<boolean name="h">true</boolean>"#,
        cell,
        &[("7", "true|true"), ("false", "false|false")],
    );
    typed_cell(r#"<text name="h">a</text>"#, cell, &[("b c", "b c|b c")]);
    // One written in the cell, and one behind a formula.
    typed_cell(
        "",
        r#"<cell><math name="h">5</math></cell>"#,
        &[("7", "7|7")],
    );
    typed_cell(math, "<cell><math>$h+1</math></cell>", &[("7", "6|6 + 1")]);
    // A fixed one stays, and so does one beside other content.
    typed_cell(r#"<math name="h" fixed>5</math>"#, cell, &[("7", "5|5")]);
    typed_cell(math, "<cell>a $h</cell>", &[("7", "5|a 5")]);
}
