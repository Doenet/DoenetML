//! An `<updateValue>` whose target is a conditional of one case changes
//! the math in it only while the case is shown: while it shows nothing,
//! the click does nothing (ACTIONS-1.1, #5291), as with `$cc.m`.

use cells_core::testing::request_prop;
use cells_core::testing::test_utils::load;

const DOC: &str = r#"<booleanInput name="b"/><p name="p">[<conditionalContent name="cc"><case condition="$b"><math name="m">1</math></case></conditionalContent>]</p>
<updateValue name="uv" target="TARGET" newValue="2"/>"#;

fn steps(target: &str) {
    let mut doc = load(&DOC.replace("TARGET", target)).unwrap();
    let uv = doc.resolve_path("uv").unwrap();
    let p = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    assert_eq!(p(&doc), "[]");
    doc.act(uv, "updateValue", &[]);
    assert_eq!(p(&doc), "[]", "{target}: a click while it shows nothing");
    request_prop(&mut doc, "b.value", 1.0);
    assert_eq!(p(&doc), "[1]", "{target}: the click changed nothing");
    doc.act(uv, "updateValue", &[]);
    assert_eq!(p(&doc), "[2]", "{target}: a click while it is shown");
}

#[test]
fn a_click_changes_the_math_only_while_it_is_shown() {
    steps("$cc");
    steps("$cc.m");
}

#[test]
fn it_has_an_info_at_load() {
    let doc = load(&DOC.replace("TARGET", "$cc")).unwrap();
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    assert!(codes.iter().any(|c| c.starts_with("doenet-i")), "{codes:?}");
}
