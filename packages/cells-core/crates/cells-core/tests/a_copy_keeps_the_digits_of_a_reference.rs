//! A copy that holds a value shows it as its source was shown, where the
//! source has its digits from what it refers to, or from what a module's
//! attribute was given (COPIES-1.5, #2978).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

fn shown(source: &str) -> String {
    text(&load(source).unwrap(), "p")
}

#[test]
fn of_a_value_made_from_a_rounded_one() {
    assert_eq!(
        shown(
            r#"<setup><number name="V" displayDigits="2">9.876</number><number name="K">$V</number><number name="D" displayDecimals="1">19.876</number><number name="E">$D</number></setup><p name="p"><number copy="$K"/> <math copy="$K"/> <math copy="$V"/> <math copy="$E"/></p>"#
        ),
        "9.9 9.9 9.9 19.9"
    );
}

#[test]
fn of_a_modules_attribute() {
    let modules = r#"<setup><module name="m"><moduleAttributes><number name="k">1</number></moduleAttributes></module><module name="o"><moduleAttributes><number name="k">1</number></moduleAttributes><module copy="$m" name="i" k="$k"/></module><number name="V" displayDigits="2">9.876</number></setup>"#;
    for (copy, of) in [("$m", "$c.k"), ("$o", "$c.i.k")] {
        let source = format!(
            r#"{modules}<module copy="{copy}" name="c" k="$V"/><p name="p"><number copy="{of}"/> <math copy="{of}"/></p>"#
        );
        assert_eq!(shown(&source), "9.9 9.9", "{of}");
    }
}

/// A list made from a component's list of points is shown as the component's
/// settings say (`displaySmallAsZero`, #4658).
#[test]
fn a_list_made_from_a_functions_extrema_shows_them_as_the_function_does() {
    for made in [
        "$f.extrema",
        r#"<list extend="$f.extrema"/>"#,
        r#"<list copy="$f.extrema"/>"#,
        "<list>$f.extrema</list>",
    ] {
        let doc = cells_core::testing::test_utils::load(&format!(
            r#"<graph><function name="f" domain="[-pi,2pi]" displayDecimals="5" displaySmallAsZero="10^(-6)">cos(x)+1</function></graph><p name="p">{made}</p>"#
        ))
        .unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(
            doc.rendered_text(p),
            "(-3.14159, 0), (0, 2), (3.14159, 0), (6.28319, 2)",
            "{made}"
        );
    }
}
