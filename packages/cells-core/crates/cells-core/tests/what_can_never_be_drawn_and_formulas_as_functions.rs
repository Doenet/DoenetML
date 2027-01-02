//! What #6018's cases leave out: an extend of a curve or a polygon with
//! nothing to draw (curve.through, polygon.vertices), a formula written as
//! `function` inside other things (evaluate.value), and a domain given by
//! a math that holds no interval (function.domain).

use cells_core::testing::test_utils::load;

fn shown(source: &str) -> (String, Vec<&'static str>) {
    let doc = load(source).unwrap();
    let text = doc
        .rendered_text(doc.resolve_path("p").unwrap())
        .to_string();
    (text, doc.diagnostics().iter().map(|d| d.code).collect())
}

#[test]
fn an_extend_of_nothing_to_draw_is_an_error_where_it_is_drawn() {
    let setup = r#"<polygon name="q"/><polygon name="e" vertices=""/><curve name="c"/><list name="l" type="point"/><polygon name="n" vertices="$l"/><curve name="m" through="$l"/>"#;
    for (drawn, errors) in [
        (r#"<polygon extend="$q"/>"#, 1),
        (r#"<polygon extend="$q"/><polygon extend="$q" filled/>"#, 2),
        (r#"<polygon extend="$e" styleNumber="2"/>"#, 1),
        (r#"<curve extend="$c"/>"#, 1),
        (r#"<polygon extend="$q" vertices="(1,2) (3,4)"/>"#, 0),
        // Empty for now.
        (r#"<polygon extend="$n"/><curve extend="$m"/>"#, 0),
    ] {
        let (_, codes) = shown(&format!(
            r#"<setup>{setup}</setup><graph decorative>{drawn}</graph><p name="p"/>"#
        ));
        assert_eq!(codes, vec!["cells-missing-attribute"; errors], "{drawn}");
    }
}

#[test]
fn a_formula_is_a_function_wherever_the_evaluation_is() {
    for (p, text) in [
        (
            r#"<repeat for="1 2" valueName="i"><evaluate function="$i x" input="3"/></repeat>"#,
            "3, 6",
        ),
        (
            r#"<math>1+<evaluate function="2x" input="3"/></math>"#,
            "1 + 6",
        ),
        (
            r#"<evaluate name="e" function="2x" input="3"/> <evaluate extend="$e" input="4"/>"#,
            "6 8",
        ),
        (
            r#"<functionIterates name="i" function="2x" initialValue="5" numIterates="1.6"/> $i.numIterates"#,
            "10, 20 2",
        ),
    ] {
        assert_eq!(
            shown(&format!(r#"<p name="p">{p}</p>"#)),
            (text.into(), vec![]),
            "{p}"
        );
    }
}

#[test]
fn a_domain_from_a_math_is_its_interval_or_a_warning() {
    for (math, text, codes) in [
        ("[$n,3]", "＿ 2 ＿", vec![]),
        ("(1,3)", "＿ 2 ＿", vec![]),
        ("5", "1 2 3", vec!["doenet-w0039"]),
    ] {
        let source = format!(
            r#"<setup><number name="n">2</number><math name="m">{math}</math><function name="f" domain="$m">x</function></setup><p name="p">$$f(1) $$f(2) $$f(3)</p>"#
        );
        // Closed at 3 where the math is.
        let text = if math.ends_with(']') { "＿ 2 3" } else { text };
        assert_eq!(shown(&source), (text.into(), codes), "{math}");
    }
}
