//! A measure written on a copy of an `<angle>` replaces its source's,
//! whichever way each is written: `radians`, `degrees` and the content are
//! one measure (COPIES-1.9, COPIES-1.10, COPIES-2.3, #5636).

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn each_way_on_the_copy_replaces_each_way_on_the_source() {
    let doc = load(
        r#"<setup><angle name="a" radians="pi/3"/><angle name="b" degrees="60"/><angle name="c">pi/3</angle></setup>
<p name="p"><angle copy="$a" radians="pi/6"/> <angle copy="$a" degrees="30"/> <angle copy="$a">pi/6</angle></p>
<p name="q"><angle copy="$b" radians="pi/6"/> <angle copy="$b" degrees="30"/> <angle copy="$b">pi/6</angle></p>
<p name="r"><angle copy="$c" radians="pi/6"/> <angle copy="$c" degrees="30"/> <angle copy="$c">pi/6</angle></p>
<p name="s">$a $b $c <angle copy="$a"/></p>"#,
    )
    .unwrap();
    for name in ["p", "q", "r"] {
        assert_eq!(shown(&doc, name), "π/6 π/6 π/6", "{name}");
    }
    // The sources, and a copy that writes none, keep their own.
    assert_eq!(shown(&doc, "s"), "π/3 π/3 π/3 π/3");
    let codes: Vec<&str> = (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    assert!(codes.is_empty(), "{codes:?}");
}
