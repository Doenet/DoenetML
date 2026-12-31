//! Content written in a copy makes its value, replacing the source's,
//! where the copy is of a value (COPIES-1.10, COPIES-1.5); a list's comes
//! after the source's entries.

mod common;

use cells_core::testing::test_utils::load;
use common::*;

/// A copy of a sum, a product, a mean or a max (#4948); a sortIndices,
/// a list, takes its content after the source's.
#[test]
fn content_in_a_copy_of_an_operator_replaces_its_terms() {
    let doc = load(
        r#"<p name="p"><sum name="s">1 2</sum>|<sum copy="$s">3</sum>|<product name="t">2 3</product>|<product copy="$t">4</product>|<mean name="a">1 3</mean>|<mean copy="$a">8</mean>|<max name="m">1 2</max>|<max copy="$m">1</max>|<sum copy="$s"/></p>
<p name="q"><sortIndices name="si">3 1</sortIndices>|<sortIndices copy="$si">2</sortIndices></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3|3|6|4|2|8|2|1|3");
    assert_eq!(text(&doc, "q"), "2, 1|2, 3, 1");
}

/// A copy of a property with content of its own is that content (#4521).
#[test]
fn content_in_a_copy_of_a_property_replaces_its_value() {
    let doc = load(
        r#"<setup><line name="l" through="(0,0) (1,2)"/></setup><p name="p"><number copy="$l.slope"/>|<number copy="$l.slope">5</number>|$l.slope|<math copy="$l.slope">x</math>|<text copy="$l.slope">hi</text></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "2|5|2|x|hi");
}

/// Math written in a copy of a math input with a prefill is what the copy
/// is bound to, and typing in it writes through the formula (#4951).
#[test]
fn math_in_a_copy_of_a_math_input_is_what_it_is_bound_to() {
    let mut doc = load(
        r#"<setup><math name="x">1</math></setup><mathInput name="mi" prefill="7"/><mathInput name="own">$x+1</mathInput><mathInput name="child" copy="$mi">$x+1</mathInput><mathInput name="attr" copy="$mi" bindValueTo="$x+1"/><mathInput name="m2" copy="$mi">y</mathInput><p name="p">$x|$mi|$own|$child|$attr|$m2</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1|7|1 + 1|1 + 1|1 + 1|y");
    type_into(&mut doc, "child", "5");
    assert_eq!(text(&doc, "p"), "4|7|4 + 1|4 + 1|4 + 1|y");
}

/// What a copy of a number, a text or a point doesn't take, a circle or a
/// label (a point or a vector in a number too), is left out with a
/// warning at the copy, and the value is the source's (#4968).
#[test]
fn what_a_copy_does_not_take_is_a_warning_and_left_out() {
    for (body, shows, child) in [
        (r#"<number copy="$n"><point/></number>"#, "2", "point"),
        (
            r#"<number copy="$n"><label>L</label></number>"#,
            "2",
            "label",
        ),
        (r#"<number copy="$n"><circle/></number>"#, "2", "circle"),
        (r#"<text copy="$t"><label>L</label></text>"#, "hi", "label"),
        (r#"<point copy="$P"><circle/></point>"#, "(1, 2)", "circle"),
    ] {
        let doc = load(&format!(
            r#"<setup><number name="n">2</number><text name="t">hi</text><point name="P">(1,2)</point></setup><p name="p">{body}</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), shows, "{body}");
        let warned: Vec<_> = doc
            .diagnostics()
            .iter()
            .map(|d| (d.code, d.message.contains(&format!("`<{child}>`"))))
            .collect();
        assert_eq!(warned, [("doenet-w0107", true)], "{body}");
    }
}

/// Content written in a copy of an `<m>` is its notation, in place of the
/// source's; with none, the source's (#4969).
#[test]
fn content_in_a_copy_of_an_m_replaces_the_source() {
    for (body, shows) in [
        (r#"<m copy="$mm"><point>(3,4)</point></m>"#, "(3, 4)"),
        (r#"<m copy="$mm">y</m>"#, "y"),
        (r#"<m copy="$mm"/>"#, "x"),
    ] {
        let doc = load(&format!(
            r#"<setup><m name="mm">x</m></setup><p name="p">{body}</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), shows, "{body}");
    }
}

/// A label written in an extend of a list of texts is an entry of its
/// text, as in the list written alone (#4974).
#[test]
fn a_label_in_an_extend_of_a_list_of_texts_is_an_entry() {
    for body in [
        r#"<list type="text">a <label>L</label></list>"#,
        r#"<list extend="$t"><label>L</label></list>"#,
    ] {
        let doc = load(&format!(
            r#"<setup><list name="t" type="text">a</list></setup><p name="p">{body}</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "a, L", "{body}");
    }
}

/// Entries written in a copy of a matrix's row or column replace the
/// source's; with none, the source's; an extend adds its own after them
/// (#4966).
#[test]
fn entries_in_a_copy_of_a_matrix_row_replace_the_sources() {
    for (body, shows) in [
        (r#"<matrix><row copy="$r">5</row></matrix>"#, "[[5]]"),
        (r#"<matrix><column copy="$k">5</column></matrix>"#, "[[5]]"),
        (
            r#"<matrix><row copy="$r">5 <point>(3,4)</point></row></matrix>"#,
            "[[5, (3, 4)]]",
        ),
        (r#"<matrix><row copy="$r"/></matrix>"#, "[[1, 2]]"),
        (
            r#"<matrix><row extend="$r">5</row></matrix>"#,
            "[[1, 2, 5]]",
        ),
    ] {
        let doc = load(&format!(
            r#"<setup><matrix><row name="r">1 2</row><row>3 4</row></matrix><matrix><column name="k">1 2</column></matrix></setup><p name="p">{body}</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), shows, "{body}");
    }
}

/// A reference to a label in a copy of a text is left out with a warning,
/// as a label written there is; in a text written alone it is its text
/// (#4968).
#[test]
fn a_reference_to_a_label_in_a_copy_of_a_text_is_left_out() {
    for (body, shows, warns) in [
        (r#"<text copy="$t">$lab</text>"#, "hi", true),
        (r#"<text>$lab</text>"#, "M", false),
        (r#"<text copy="$t">$t2</text>"#, "yo", false),
    ] {
        let doc = load(&format!(
            r#"<setup><text name="t">hi</text><text name="t2">yo</text><label name="lab">M</label></setup><p name="p">{body}</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), shows, "{body}");
        let warned = doc.diagnostics().iter().any(|d| d.code == "doenet-w0107");
        assert_eq!(warned, warns, "{body}");
    }
}
