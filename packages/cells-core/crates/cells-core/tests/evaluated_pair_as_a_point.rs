//! An evaluation of a function of a pair, alone where a point is read: the
//! pair it gives (VALUES-1.1, #5958).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

/// Symbolic and not, and following what the input reads. A plain formula
/// in a point or a vector was inlined as a tuple in a tuple; an attribute
/// read no evaluation at all.
#[test]
fn an_evaluated_pair_is_a_point() {
    for symbolic in ["true", "false"] {
        for (shape, prop) in [
            (r#"<circle name="s" center="$$f($A.x)"/>"#, "center"),
            (r#"<rectangle name="s" center="$$f($A.x)"/>"#, "center"),
            (r#"<point name="s">$$f($A.x)</point>"#, "coords"),
            (
                r#"<point name="s"><label>P</label>$$f($A.x)</point>"#,
                "coords",
            ),
            (r#"<point name="s" coords="$$f($A.x)"/>"#, "coords"),
            (r#"<vector name="s">$$f($A.x)</vector>"#, "displacement"),
            (
                r#"<vector name="s" displacement="$$f($A.x)"/>"#,
                "displacement",
            ),
            (r#"<text name="s" anchor="$$f($A.x)">a</text>"#, "anchor"),
        ] {
            let mut doc = load(&format!(
                r#"<setup><function name="f" symbolic="{symbolic}">(x+1,2x)</function></setup>
                <graph><point name="A">(3,0)</point>{shape}</graph><p name="p">$s.{prop}</p>"#
            ))
            .unwrap();
            assert_eq!(text(&doc, "p"), "(4, 6)", "{symbolic} {shape}");
            move_point(&mut doc, "A", 1.0, 0.0);
            assert_eq!(text(&doc, "p"), "(2, 2)", "{symbolic} {shape}");
        }
    }
}

#[test]
fn a_function_of_three_gives_three_coordinates() {
    let doc = load(
        r#"<setup><function name="f">(x+1,2x,x^2)</function></setup>
        <point name="c">$$f(3)</point><p name="p">$c.z</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "9");
}
