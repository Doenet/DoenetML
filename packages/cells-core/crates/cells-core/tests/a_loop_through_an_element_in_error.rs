//! A loop of references through an element in error is no cycle: that error
//! is the one there is (DIAGNOSTICS-2.4, #5512).

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

/// The code of each error of `source` and what it is at, by place.
fn errors(source: &str) -> Vec<String> {
    let doc = load(source).unwrap();
    let mut found: Vec<String> = (doc.diagnostics().iter())
        .filter(|d| d.kind != DiagnosticKind::Accessibility)
        .map(|d| {
            let at = d.message.rsplit_once("(at `").map_or("", |(_, r)| r);
            format!("{} {}", d.code, at.trim_end_matches("`)"))
        })
        .collect();
    found.sort();
    found
}

/// A `<div name="q">` of a point whose label is `label`, then `rest`.
fn labeled(label: &str, rest: &str) -> Vec<String> {
    errors(&format!(
        r#"<div name="q">Q<point>(1,2)<label>{label}</label></point></div>{rest}"#
    ))
}

#[test]
fn an_element_in_error_on_the_way_is_the_one_error() {
    let sort = r#"<sort name="s"><div>$q</div><div>b</div></sort>"#;
    for (label, rest) in [
        ("$s", sort.to_string()),
        (
            "$c",
            format!(r#"{sort}<collect name="c" from="$s" componentType="div"/>"#),
        ),
    ] {
        assert_eq!(labeled(label, &rest), ["cells-unsupported "], "{label}");
    }
    assert_eq!(
        labeled(
            "$n",
            r#"<module name="m"><moduleAttributes><text name="t">x</text></moduleAttributes><div>$q $t</div></module><module name="n" extend="$m" t="y"/>"#
        ),
        ["doenet-e0060 "]
    );
}
