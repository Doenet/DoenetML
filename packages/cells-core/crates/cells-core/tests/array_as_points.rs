//! An array or a set among a shape's points isn't coordinates: blank, with
//! a warning at a list or a point and an error at an attribute, naming
//! what is written and the tuple to write (DIAGNOSTICS-2.3, #3327, #4868).

use cells_core::testing::test_utils::load;

#[test]
fn an_array_among_points_is_blank_and_named() {
    let doc = load(
        r#"<graph>
  <lineSegment name="l" endpoints="[3, 4] (1,2)"/>
  <polygon name="g" vertices="(1,2) {5, 6} (7,8)"/>
  <list name="pl" type="point">[3, 4] (1,2)</list>
  <list name="vl" type="vector">[3, 4] (1,2)</list>
  <ray name="r" endpoint="[3, 4]" through="(1,2)"/>
  <circle name="c" center="[3, 4]"/>
</graph>
<p name="p">$pl | $vl | $l.endpoints[1].x $l.endpoints[2] | $g.vertices[2].x</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(
        doc.rendered_text(p),
        "＿, (1, 2) | ＿, (1, 2) | ＿ (1, 2) | ＿"
    );
    let said: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind != cells_core::DiagnosticKind::Accessibility)
        .map(|d| {
            (
                format!("{:?}", d.kind),
                d.attribute.clone(),
                d.message.clone(),
            )
        })
        .collect();
    let at = |attr: &str, written: &str, tuple: &str| {
        said.iter().any(|(kind, a, m)| {
            kind == "Error"
                && a.as_deref() == Some(attr)
                && m.contains(written)
                && m.contains(tuple)
        })
    };
    assert!(at("endpoints", "[3, 4]", "(3, 4)"), "{said:?}");
    assert!(at("vertices", "{5, 6}", "(5, 6)"), "{said:?}");
    assert!(at("endpoint", "[3, 4]", "(3, 4)"), "{said:?}");
    assert!(at("center", "[3, 4]", "(3, 4)"), "{said:?}");
    let lists = said
        .iter()
        .filter(|(kind, a, m)| {
            kind == "Warning"
                && a.is_none()
                && m.contains("`<list>` reads [3, 4]")
                && m.contains("(3, 4)")
        })
        .count();
    assert_eq!(lists, 2, "{said:?}");
}

/// What `source` says of arrays read as points: each kind and attribute.
fn said_of(source: &str) -> Vec<(String, Option<String>)> {
    let doc = load(source).unwrap();
    (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-i0053")
        .map(|d| (format!("{:?}", d.kind), d.attribute.clone()))
        .collect()
}

#[test]
fn a_math_that_is_an_array_is_a_warning_where_a_point_is_read() {
    // #5844: at each attribute that reads it, and once.
    let said = said_of(
        r#"<math name="a">[3,4]</math><graph><lineSegment endpoints="$a (1,2)"/><polygon vertices="$a (1,2) (3,4)"/><circle center="$a"/><ray endpoint="$a" through="(1,2)"/></graph>"#,
    );
    let warning = |attr: &str| ("Warning".to_string(), Some(attr.to_string()));
    assert_eq!(
        said,
        ["endpoints", "vertices", "center", "endpoint"].map(warning)
    );
    assert!(
        said_of(r#"<math name="a">(3,4)</math><graph><lineSegment endpoints="$a (1,2)"/></graph>"#)
            .is_empty()
    );
}

#[test]
fn an_array_a_reader_can_change_is_an_info() {
    for source in [
        r#"<mathInput name="a" prefill="[3,4]"/>"#,
        r#"<math name="a">[3,4]</math><mathInput bindValueTo="$a"/>"#,
        r#"<math name="a">[3,4]</math><updateValue target="$a" newValue="(1,2)" type="math"/>"#,
    ] {
        let said = said_of(&format!(
            r#"{source}<graph><lineSegment endpoints="$a (1,2)"/></graph>"#
        ));
        assert_eq!(
            said,
            [("Info".to_string(), Some("endpoints".to_string()))],
            "{source}"
        );
    }
}
