//! An angle of a constraint that isn't a number is ignored: a warning where
//! it is written so, an info where a reader can enter it (point.constraints,
//! #4612, #2962).

use cells_core::testing::test_utils::load;

/// The codes a point held to the angles `angles` loads with.
fn codes(angles: &str) -> Vec<&'static str> {
    let doc = load(&format!(
        r#"<setup><math name="m">pi</math></setup><graph decorative><point name="P" x="1" y="3"><constrainToAngles>{angles}</constrainToAngles></point><point extend="$P"/><point copy="$P"/></graph><mathInput name="a"><label>a</label></mathInput>"#
    ))
    .unwrap();
    doc.diagnostics().iter().map(|d| d.code).collect()
}

#[test]
fn one_written_so_is_a_warning_given_once() {
    for angles in ["t", "0, t", "45 deg", "3 pi / 4", "x y 0"] {
        assert_eq!(codes(angles), ["doenet-w0222"], "{angles}");
    }
}

#[test]
fn one_a_reader_enters_is_an_info_given_once() {
    for angles in ["$a", "0, $a", "$a+1, 0"] {
        assert_eq!(
            codes(angles),
            ["cells-constraint-angle-from-input"],
            "{angles}"
        );
    }
}

#[test]
fn a_number_is_neither() {
    for angles in ["0", "45deg, pi/3, sqrt(2), 1E-1, 3*pi/4", "$m", "$m/2, 1"] {
        assert!(codes(angles).is_empty(), "{angles}: {:?}", codes(angles));
    }
}
