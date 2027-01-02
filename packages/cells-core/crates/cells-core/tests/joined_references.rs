//! References with nothing between them are one entry of a list and one
//! operand of an operator (LISTS-1.6): a product of numbers or maths, the
//! texts joined, and no boolean (#4885, #5718).

mod common;

use cells_core::testing::test_utils::load;
use common::{set, text};

const VALUES: &str = r#"<setup><number name="x">3</number><number name="y">5</number><text name="a">hi</text><text name="b">yo</text><boolean name="t">true</boolean><list name="l" type="number">1 2</list></setup><graph><point name="P">(1,2)</point><point name="Q">(3,4)</point></graph>"#;

fn shown(p: &str) -> String {
    text(
        &load(&format!(r#"{VALUES}<p name="p">{p}</p>"#)).unwrap(),
        "p",
    )
}

#[test]
fn numbers_are_one_operand_their_product() {
    assert_eq!(shown("<sum>$x$y 7</sum> <max>$x$y 7</max>"), "22 15");
    assert_eq!(shown("<count>$x$y 7</count> <mean>$x$y 7</mean>"), "2 11");
    assert_eq!(shown("<sum>$x $y</sum> <sum>$x $y, 7</sum>"), "8 22");
}

/// A call beside a reference or text is part of the entry too.
#[test]
fn a_call_is_part_of_the_product() {
    let f = r#"<setup><function name="f">x+4</function></setup>"#;
    let shown = |p: &str| shown(&format!("{f}{p}"));
    assert_eq!(
        shown("<sum>$$f(1)$x 7</sum> <sum>2$$f(1) 7</sum> <count>$x$$f(1) 7</count>"),
        "22 17 2"
    );
    assert_eq!(
        shown(r#"<list type="number">$$f(1)$x 7</list> <sum>$$f(1) $x</sum>"#),
        "15, 7 8"
    );
}

#[test]
fn a_list_or_an_object_beside_a_reference_is_its_own() {
    assert_eq!(shown("<sum>$l$x</sum> <count>$P$Q</count>"), "6 2");
}

#[test]
fn texts_are_one_entry_joined_with_the_text_beside_them() {
    assert_eq!(shown(r#"<list type="text">$a$b c</list>"#), "hiyo, c");
    assert_eq!(shown(r#"<list type="text">$a$b, c d</list>"#), "hiyo, c d");
    assert_eq!(
        shown(r#"<list type="text">x-$a (u $b) c</list>"#),
        "x-hi, (u yo), c"
    );
    assert_eq!(shown(r#"<list type="text">a,$a$b,,</list>"#), "a, hiyo, , ");
    assert_eq!(
        shown(r#"<list type="text">$a <text>w</text>$b$a</list>"#),
        "hi, w, yohi"
    );
    assert_eq!(shown(r#"<sort type="text">$a$b, c</sort>"#), "c, hiyo");
}

#[test]
fn booleans_are_one_entry_an_error_at_each() {
    let doc = load(&format!(
        r#"{VALUES}<p name="p"><list type="boolean">$t$t true</list> <and>$t$t true</and></p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "p"), "false, true false");
    let errors = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0203");
    assert_eq!(errors.count(), 4);
}

/// The entry follows what it is made of.
#[test]
fn a_joined_entry_updates() {
    let mut doc = load(
        r#"<textInput name="i" prefill="ab"/><list name="l" type="text">$i$i c</list><p name="p">$l[1] $l.numItems</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "abab 2");
    let z = doc.typed_text("z");
    set(&mut doc, "i", "value", z);
    assert_eq!(text(&doc, "p"), "zz 2");
}
