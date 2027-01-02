//! Iterates whose initial value, or whose function's variables and outputs,
//! a reader enters: as many entries as the value has when the three agree in
//! number, and blanks while they don't (functionIterates.md, #4299, #4404).

mod common;

use cells_core::testing::test_utils::load;

/// What `p` shows after each of `steps`, an input and what is typed in it.
fn shows_after(src: &str, steps: &[(&str, &str, &str)]) {
    let mut doc = load(src).unwrap();
    for &(input, typed, shown) in steps {
        common::type_into(&mut doc, input, typed);
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), shown, "{input} = {typed}");
    }
}

#[test]
fn an_initial_value_of_another_size_gives_blanks() {
    shows_after(
        r#"<mathInput name="x0" prefill="(1,1)"/><setup><function name="f" variables="u v">(v, u+v)</function>
        <functionIterates name="fi" function="$f" initialValue="$x0" numIterates="2"/></setup>
        <p name="p">[$fi.iterates] $fi[1]</p>"#,
        &[
            ("x0", "3", "[＿, ＿] ＿"),
            ("x0", "(1,2,3)", "[＿, ＿] ＿"),
            ("x0", "(1,1)", "[(1, 2), (2, 3)] (1, 2)"),
        ],
    );
}

#[test]
fn a_function_entered_whole_is_iterated_once_its_sizes_agree() {
    shows_after(
        r#"<mathInput list name="vars" prefill="x,y"/><mathInput name="k" prefill="(xy, x+y)"/><mathInput name="u" prefill="(2,1)"/>
        <setup><function name="f" variables="$vars">$k</function>
        <functionIterates name="fi" function="$f" initialValue="$u" numIterates="2"/></setup>
        <p name="p">[$fi.iterates] $fi[1]</p>"#,
        &[
            ("k", "(xy, x+y)", "[(2, 3), (6, 5)] (2, 3)"),
            ("k", "(xy, x+yz, x-z)", "[＿, ＿] ＿"),
            ("vars", "x,y,z", "[＿, ＿] ＿"),
            ("u", "(2,1,-4)", "[(2, -2, 6), (-4, -10, -4)] (2, -2, 6)"),
            ("k", "x^2", "[＿, ＿] ＿"),
            ("vars", "x", "[＿, ＿] ＿"),
            ("u", "3", "[9, 81] 9"),
        ],
    );
}
