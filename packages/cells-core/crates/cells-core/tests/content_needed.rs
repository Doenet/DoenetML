//! A tag the DoenetML gives less than it needs has one warning
//! (DIAGNOSTICS-2.1, #5461, #5235), and a field's function by reference one
//! where nothing can change how many outputs it has (#5466): where there is
//! nothing more to say. What is said is in each tag's page.

use cells_core::testing::test_utils::load;

fn count(src: &str, code: &str) -> usize {
    let doc = load(src).unwrap();
    doc.diagnostics().iter().filter(|d| d.code == code).count()
}

#[test]
fn one_made_from_a_tag_that_lacks_its_content_is_told_there() {
    for src in [
        r#"<graph><slopeField name="a"/><slopeField extend="$a"/><slopeField copy="$a"/></graph>"#,
        r#"<graph><intersection name="a"/><intersection extend="$a"/></graph>"#,
        r#"<solveEquations name="a"/><solveEquations extend="$a"/>"#,
    ] {
        assert_eq!(count(src, "cells-content-needed"), 1, "{src}");
    }
}

#[test]
fn what_a_reader_gives_is_not_missing() {
    for src in [
        r#"<mathInput name="n"/><solveEquations>$n</solveEquations>"#,
        r#"<mathInput name="n"/><graph><repeatForSequence name="r" to="$n" valueName="i"><line through="(0,$i) (1,2)"/></repeatForSequence><intersection>$r</intersection></graph>"#,
    ] {
        assert_eq!(count(src, "cells-content-needed"), 0, "{src}");
    }
}

#[test]
fn a_reference_to_a_function_that_suits_the_field_has_no_warning() {
    let field = |formula: &str, tag: &str| {
        format!(
            r#"<setup><function name="f" variables="x y">{formula}</function></setup><graph><{tag}>$f</{tag}></graph>"#
        )
    };
    let warned = |formula, tag| count(&field(formula, tag), "doenet-w0122");
    assert_eq!(warned("x-y", "slopeField"), 0);
    assert_eq!(warned("(y, -x)", "vectorField"), 0);
    assert_eq!(warned("(y, -x)", "slopeField"), 1);
    assert_eq!(warned("(x+y)", "vectorField"), 1);
}
