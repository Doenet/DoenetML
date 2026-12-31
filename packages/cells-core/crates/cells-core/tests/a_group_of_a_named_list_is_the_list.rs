//! A `<group>` holding one reference to a list and nothing else stands for
//! the list where values are computed (LISTS-2.4, LISTS-1.7, #5355), as a
//! group with the list written in it does.

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_function_and_a_sum_take_its_items() {
    for held in [
        "$l",
        "<group>$l</group>",
        r#"<list type="math">1 2</list>"#,
        "$s",
        "$c",
    ] {
        let doc = load(&format!(
            r#"<setup><list type="math" name="l">1 2</list><sequence name="s" to="2"/><group name="ms"><math>1</math><math>2</math></group><collect name="c" componentType="math" from="$ms"/><group name="g">{held}</group><function name="f" variables="x y">10x+y</function></setup><p name="p">$$f($g)|<evaluate function="$f" input="$g"/>|<sum>$g</sum>|<max>$g</max></p>"#
        ))
        .unwrap();
        assert!(
            (doc.diagnostics().iter()).all(|d| d.code.starts_with("doenet-a")),
            "{held}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(common::text(&doc, "p"), "12|12|3|2", "{held}");
    }
}
