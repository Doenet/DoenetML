//! A click on or a focus of an equilibrium object, a best-fit line or an
//! endpoint sets off what waits on it, as one on a point, a line or a curve
//! does (`triggerWhenObjectsClicked`, `triggerWhenObjectsFocused`; #5903).

use cells_core::testing::test_utils::load;
use cells_core::{Document, Request};

fn act(doc: &mut Document, action: &str) {
    let c = doc.resolve_path("s").unwrap();
    doc.act(c, action, &[]);
}

fn shown(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn what_waits_on_one_acts() {
    for (object, name) in [
        (
            r#"<equilibriumPoint name="s">(1,1)</equilibriumPoint>"#,
            "point",
        ),
        (r#"<endpoint name="s">(1,1)</endpoint>"#, "point"),
        (
            r#"<equilibriumLine name="s" through="(0,0) (1,1)"/>"#,
            "line",
        ),
        (r#"<bestFitLine name="s" data="(0,0) (1,1)"/>"#, "line"),
        (
            r#"<equilibriumCurve name="s">x^2</equilibriumCurve>"#,
            "curve",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<graph>{object}</graph><p name="p"><number name="c">0</number> <number name="f">0</number></p><updateValue triggerWhenObjectsClicked="$s" target="$c" newValue="$c+1"/><updateValue triggerWhenObjectsFocused="$s" target="$f" newValue="$f+1"/>"#
        ))
        .unwrap();
        act(&mut doc, &format!("{name}Clicked"));
        assert_eq!(shown(&doc), "1 0", "{object}");
        act(&mut doc, &format!("{name}Focused"));
        assert_eq!(shown(&doc), "1 1", "{object}");
    }
}

/// `switchable` is a boolean as `stable` is: it follows a value, and text
/// that is none is an error, read as not written (#5536).
#[test]
fn switchable_follows_a_value() {
    let mut doc = load(
        r#"<booleanInput name="b"/><graph><equilibriumPoint name="A" switchable="$b">(1,0)</equilibriumPoint><equilibriumLine name="B" switchable through="(0,0) (1,1)"/><equilibriumCurve name="C" switchable="maybe">x</equilibriumCurve><endpoint name="s" switchable="$b">(1,1)</endpoint></graph><p name="p">$A.switchable $B.switchable $C.switchable $s.switchable</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc), "false true false false");
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.attribute.as_deref() == Some("switchable"))
    );
    let b = doc.resolve_path("b").unwrap();
    let cell = doc.prop_cells(b, "value").unwrap()[0];
    doc.request(&[Request { cell, value: 1.0 }]);
    assert_eq!(shown(&doc), "true true false true");
}
