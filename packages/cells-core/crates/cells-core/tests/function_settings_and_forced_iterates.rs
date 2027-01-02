//! What #6002's cases leave out: an evaluation forced either way in several
//! variables or of a symbol (`functionIterates.symbolic`), a `symbolic` that
//! a value gives or the math in the tag takes (ATTRIBUTES-2.5), and where an
//! entry that is a math's value is beside one that is the math (LISTS-2.8).

mod common;

use cells_core::testing::test_utils::load;

fn shown(before: &str, p: &str) -> (String, usize) {
    let doc = load(&format!(r#"<setup>{before}</setup><p name="p">{p}</p>"#)).unwrap();
    let text = doc
        .rendered_text(doc.resolve_path("p").unwrap())
        .to_string();
    (text, doc.diagnostics().len())
}

#[test]
fn iterates_are_forced_as_an_evaluation_is() {
    let f = r#"<function name="f" variables="x y">(x/3,y/7)</function><function name="g" symbolic="false" variables="x y">(x/3,y/7)</function><function name="h">x/3</function>"#;
    let of = |attrs: &str| {
        shown(
            f,
            &format!(r#"<functionIterates {attrs} numIterates="1"/>"#),
        )
    };
    for (attrs, text) in [
        (
            r#"function="$f" initialValue="(1,1)" forceNumeric"#,
            "(0.333, 0.143)",
        ),
        (r#"function="$g" initialValue="(1,1)""#, "(0.333, 0.143)"),
        (
            r#"function="$g" initialValue="(1,1)" forceSymbolic"#,
            "(1/3, 1/7)",
        ),
        (r#"function="$h" initialValue="a" forceNumeric"#, "NaN"),
        // `forceNumeric` wins, as on an `<evaluate>`.
        (
            r#"function="$h" initialValue="1" forceNumeric forceSymbolic"#,
            "0.333",
        ),
        (
            r#"function="$h" initialValue="1" forceNumeric="false""#,
            "1/3",
        ),
    ] {
        assert_eq!(of(attrs), (text.to_string(), 0), "{attrs}");
    }
}

#[test]
fn a_clamped_functions_symbolic_is_a_functions() {
    for (c, text) in [
        (
            r#"<clampFunction name="c" symbolic="false">x/3</clampFunction>"#,
            "0.333 false",
        ),
        (
            r#"<clampFunction name="c" symbolic="$b"><function>x/3</function></clampFunction><boolean name="b">false</boolean>"#,
            "0.333 false",
        ),
        (
            r#"<clampFunction name="c"><function symbolic="false">x/3</function></clampFunction>"#,
            "0.333 false",
        ),
        (
            r#"<clampFunction name="c" symbolic><function>x/3</function></clampFunction>"#,
            "1/3 true",
        ),
    ] {
        assert_eq!(shown(c, "$$c(1) $c.symbolic"), (text.to_string(), 0), "{c}");
    }
}

#[test]
fn an_entry_that_is_a_value_is_at_the_origin_beside_the_math_it_is_of() {
    let doc = load(
        r#"<graph decorative><math name="m" anchor="(3,4)">x</math></graph>
           <graph decorative><list name="l" type="math">$m $m.value y</list></graph>
           <p name="p">$l[1].anchor $l[2].anchor</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "(3, 4) (0, 0)");
}
