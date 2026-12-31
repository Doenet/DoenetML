//! A click on or a focus of an equilibrium object, a best-fit line or an
//! endpoint sets off what waits on it, as one on a point, a line or a curve
//! does (`triggerWhenObjectsClicked`, `triggerWhenObjectsFocused`; #5903).

use cells_core::Document;
use cells_core::testing::test_utils::load;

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
