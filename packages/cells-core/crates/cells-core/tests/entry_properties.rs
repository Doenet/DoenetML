//! Properties of a list's entries, of a repeat's items over a list, and the
//! words an element writes, by an index (#2987, #4378).

use cells_core::testing::test_utils::load;

fn shows(src: &str) -> String {
    let doc = load(src).unwrap();
    doc.rendered_text(doc.resolve_path("t").unwrap())
}

#[test]
fn a_number_entrys_math_is_its_number() {
    assert_eq!(
        shows(
            r#"<setup><list name="l" type="number"><number>2.7182818</number> 3.14159</list></setup>
            <p name="t">$l[1].math|$l[2].math|<math>$l[2].math+1</math></p>"#
        ),
        "2.72|3.14|3.14 + 1"
    );
}

#[test]
fn an_item_and_its_number_show_by_the_entrys_settings() {
    assert_eq!(
        shows(
            r#"<mathInput name="dd" prefill="6"/><setup><list name="l" type="math"><math displayDigits="$dd">2.7182818</math> 3.14159</list></setup>
            <p name="t"><repeat for="$l" valueName="v">$v.number</repeat>|<repeat for="$l" valueName="v">$v</repeat></p>"#
        ),
        "2.71828, 3.14|2.71828, 3.14"
    );
}

#[test]
fn an_items_text_has_its_entrys_digits() {
    assert_eq!(
        shows(
            r#"<setup><list name="l" type="math"><math displayDigits="6">2.7182818</math> 3</list></setup>
            <setup><list name="k" type="math" displayDigits="5">2.7182818 3.14159265</list></setup>
            <p name="t"><repeat for="$l" valueName="v">$v.text</repeat>|<repeat for="$l" valueName="v">$v.latex</repeat>|<repeat for="$k" valueName="v">$v.text</repeat></p>"#
        ),
        "2.71828, 3|2.71828, 3|2.7183, 3.1416"
    );
}

#[test]
fn an_index_into_function_symbols_is_one_of_them() {
    assert_eq!(
        shows(
            r#"<mathInput name="i" prefill="3"/><setup><math name="m" functionSymbols="f g h"/><math name="b"/><interval name="a" functionSymbols="p q">(1,2)</interval></setup>
            <p name="t">$m.functionSymbols[2]|$m.functionSymbols[$i]|$m.functionSymbols[4]|$b.functionSymbols[1]|$a.functionSymbols[2]|<text>$m.functionSymbols[1] z</text></p>"#
        ),
        "g|h|＿|f|q|f z"
    );
}

#[test]
fn a_written_entrys_function_symbols_are_the_default() {
    assert_eq!(
        shows(
            r#"<setup><list name="l">x y</list></setup>
            <p name="t">$l[1].functionSymbols|$l[1].functionSymbols[1]|$l[2].functionSymbols[2]</p>"#
        ),
        "f, g|f|g"
    );
}

/// A property after a literal index into a list of values written in
/// place: an entry a reference gives is that component, with its property;
/// a hold flag the list writes true fills in its entries'; an entry of the
/// list's own text has the list's (LISTS-1.4, INHERITANCE-1.6, #3508).
#[test]
fn an_entry_by_a_reference_has_its_components_property() {
    assert_eq!(
        shows(
            r#"<list name="nl" type="number"><number fixed>5</number> 3 $m</list>
            <number name="n" anchor="(3,4)">5</number><number name="m" fixed>6</number>
            <list name="nf" type="number" fixed>$n 3</list>
            <p name="t">$nl[2].fixed $nl[3].fixed $nf[1].anchor $nf[1].fixed $nf[2].fixed $n.fixed</p>"#
        ),
        "false true (3, 4) true true false"
    );
}

/// A coordinate after a point's `coords` or `xs`, after an index into a
/// shape's vertices or a line's points, in an attribute and in text, is
/// that coordinate (NAMES-1.3, #4417).
#[test]
fn a_coordinate_after_a_vertexs_coords_is_read() {
    assert_eq!(
        shows(
            r#"<graph decorative><polygon name="pg" vertices="(1,2) (3,4) (5,6)"/><line name="l" through="(7,8) (9,10)"/>
            <point name="R" x="$pg.vertices[3].coords.x" y="$l.points[2].xs.y"/></graph>
            <p name="t">$R|$pg.vertices[2].coords.y|$l.points[1].xs.x</p>"#
        ),
        "(5, 10)|4|7"
    );
}

/// An index past a shape's point's two coordinates, after the point or its
/// `xs`, names nothing: an error where it is written (DIAGNOSTICS-2.7,
/// #3075). One by name (`.z`) is not.
#[test]
fn an_index_past_a_shape_points_coordinates_is_an_error() {
    let doc = load(
        r#"<graph decorative><line name="l" through="(1,2) (3,4)"/><polygon name="pg" vertices="(1,2) (3,4) (5,6)"/></graph>
        <p name="t">$l.points[1][3]|<number extend="$l.points[1].xs[3]"/>|<text extend="$l.points[1].xs[3].latex"/>|$pg.vertices[1][3]|$pg.vertices[2].xs[3]|$l.points[2][2]|$pg.vertices[3].xs[1]</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("t").unwrap()),
        "＿|＿|＿|＿|＿|4|5"
    );
    let errors: Vec<String> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-no-entry")
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(errors.len(), 5, "{errors:?}");
    // A shape written with a point of three has a third coordinate.
    let doc = load(
        r#"<graph decorative><polygon name="pg" vertices="(1,2,3) (3,4)"/></graph><p name="t">$pg.vertices[1][3]</p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("t").unwrap()), "3");
    assert!(doc.diagnostics().iter().all(|d| d.code != "cells-no-entry"));
}

/// An entry a sequence of literal parameters makes in a typed list has no
/// hide of its own and is hidden with the sequence (INHERITANCE-2.4,
/// LISTS-2.7, #4178).
#[test]
fn a_sequences_entry_in_a_list_is_hidden_with_it() {
    assert_eq!(
        shows(
            r#"<numberList name="m"><sequence hide from="1" to="2"/> 3</numberList><numberList name="n"><sequence from="1" to="2"/></numberList>
            <p name="t">$m[1] $m[2].hide $m[2].hidden $n[2].hidden</p>"#
        ),
        "1 false true false"
    );
}

/// An entry of a numeric list operator's results is number-like: its
/// operator's display settings, fixed, a number, style 0 and anchored at
/// the origin, never the missing value (#4176). Read beside a text of one,
/// the anchor is one point.
#[test]
fn an_operators_result_has_number_like_properties() {
    assert_eq!(
        shows(
            r#"<mathInput name="ddi" prefill="3"/><setup><number name="dd">$ddi</number><sequence name="src" length="3" from="1.23456" step="1.23456"/><cumulativeSum name="c" displayDigits="$dd">$src</cumulativeSum></setup>
            <p name="t">$c[2].displayDigits $c[2].fixed $c[2].hidden $c[2].isNumber $c[2].styleNumber $c[2].anchor|$c[1].text|<number>$c[2].displayDigits</number></p>"#
        ),
        "3 true false true 0 (0, 0)|1.23|3"
    );
}

/// A vector made from an entry of a sort of vectors is the operand that
/// entry is: its tail chosen by the sort's `componentOrder`, beside the
/// entry as its displacement, not that displacement from the origin
/// (#4917). One that writes where it is reads the displacement alone.
#[test]
fn a_vector_from_an_entry_of_a_sort_of_vectors_has_its_operands_tail() {
    let vectors = r#"<vector name="a" tail="(1,1)" head="(4,1)"/><vector name="b" tail="(2,3)" head="(3,4)"/><sort name="s">$a $b</sort>"#;
    let doc = load(&format!(
        r#"{vectors}<vector extend="$s[1]" name="v"/><p name="t">$s[1] $v.tail $v.head</p>"#
    ))
    .unwrap();
    assert!(
        !doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(
        doc.rendered_text(doc.resolve_path("t").unwrap()),
        "(1, 1) (2, 3) (3, 4)"
    );
    assert_eq!(
        shows(&format!(
            r#"{vectors}<vector extend="$s[1]" name="w" tail="(5,5)"/><p name="t">$w.head</p>"#
        )),
        "(6, 6)"
    );
}

/// `$l[k].displayDigits` is what the entry shows by: what is written on
/// the item, then on the list, then what the value brings (LISTS-1.5).
#[test]
fn an_entrys_display_settings_are_those_it_shows_by() {
    for (list, read, expected) in [
        (
            r#"<numberList name="l" displayDigits="2">1.2345</numberList>"#,
            "$l[1].displayDigits $l[1]",
            "2 1.2",
        ),
        (
            r#"<list name="l" type="math" displayDigits="2">1.2345</list>"#,
            "$l[1].displayDigits $l[1]",
            "2 1.2",
        ),
        (
            r#"<sequence name="l" displayDigits="2" from="1.234" to="2"/>"#,
            "$l[1].displayDigits",
            "2",
        ),
        (
            r#"<sort name="l" displayDigits="2">2.345 1.234</sort>"#,
            "$l[1].displayDigits",
            "2",
        ),
        (
            r#"<numberList name="l" displayDecimals="1" padZeros>1 2</numberList>"#,
            "$l[1].displayDecimals $l[1].padZeros $l[1]",
            "1 true 1.0",
        ),
        (
            r#"<numberList name="k" displayDigits="2">1.2345</numberList><numberList name="l" extend="$k"/>"#,
            "$l[1].displayDigits",
            "2",
        ),
        (
            r#"<numberList name="k" displayDigits="2">1.2345</numberList><numberList name="l" extend="$k" displayDigits="4"/>"#,
            "$l[1].displayDigits",
            "4",
        ),
        (
            r#"<number name="d">4</number><list name="l" type="number" displayDigits="$d">1.23456</list>"#,
            "$l[1].displayDigits",
            "4",
        ),
        (
            r#"<numberList name="k" displayDigits="2">1.2345</numberList><number name="l" extend="$k[1]"/>"#,
            "$l.displayDigits $l",
            "2 1.2",
        ),
        (
            r#"<number name="n" displayDigits="5">3.14159265</number><list name="l" displayDigits="3">$n <number displayDigits="5">3.14159265</number> 2</list>"#,
            "$l[1].displayDigits $l[2].displayDigits $l[3].displayDigits",
            "3 5 3",
        ),
        (
            r#"<mathInput name="n" prefill="x"/><list name="l">$n 2</list>"#,
            "$l[1].displayDigits $l[2].displayDigits",
            "10 3",
        ),
    ] {
        assert_eq!(
            shows(&format!(r#"{list}<p name="t">{read}</p>"#)),
            expected,
            "{list}"
        );
    }
}
