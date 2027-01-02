//! An index after a module, or after a select of one option, reads into the
//! one component it holds, also where that is a reference or a conditional
//! of a list of points (LISTS-2.4, CHOICES-1.8).

use cells_core::testing::test_utils::load;

fn read(content: &str) -> [Option<f64>; 2] {
    let src = format!(
        r#"{content}<point name="P" extend="$w[2]"/><number name="n">$P.x</number><number name="m">$P.y</number>"#
    );
    let doc = load(&src).unwrap();
    eprintln!("{src}\n{:?}", doc.diagnostics());
    [doc.value("n", "value"), doc.value("m", "value")]
}

const LIST: &str = r#"<list name="l" type="point">(1,2) (3,4)</list>"#;

#[test]
fn a_module_of_a_reference() {
    let doc = load(r#"<list name="l" type="number">4 5 6</list><module name="w">$l</module><number name="n">$w[2]</number>"#).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(doc.value("n", "value"), Some(5.0));
    assert_eq!(
        read(&format!(r#"{LIST}<module name="w">$l</module>"#)),
        [Some(3.0), Some(4.0)]
    );
}

#[test]
fn a_conditional_of_a_list_of_points_in_them() {
    let shown = format!(r#"<conditionalContent condition="true">{LIST}</conditionalContent>"#);
    for (open, close) in [
        (r#"<group name="w">"#, "</group>"),
        (r#"<module name="w">"#, "</module>"),
        (r#"<select name="w"><option>"#, "</option></select>"),
    ] {
        assert_eq!(
            read(&format!("{open}{shown}{close}")),
            [Some(3.0), Some(4.0)]
        );
    }
}
