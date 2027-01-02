//! A repeat's item that is content, named whole from outside the repeat by
//! a literal index (#4732): what the item shows, shown again
//! (REFERENCES-1.6, REFERENCES-2.2).

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn doc(body: &str) -> Document {
    load(&format!(
        r#"<setup><group name="h"><math name="m">1</math><math>2</math></group><group name="k"><text name="m">x</text><text>y</text></group></setup>
        <repeat name="r" for="$h $k" valueName="v"><p>$v</p></repeat>
        {body}"#
    ))
    .unwrap()
}

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn it_is_copied_whole() {
    for written in [
        "$r[1].v $r[2].v",
        r#"<group extend="$r[1].v"/> <group extend="$r[2].v"/>"#,
        r#"<group copy="$r[1].v"/> <group copy="$r[2].v"/>"#,
    ] {
        let doc = doc(&format!(r#"<p name="p">{written}</p>"#));
        assert!(
            doc.diagnostics().is_empty(),
            "{written}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(shown(&doc, "p"), "12 xy", "{written}");
    }
}

#[test]
fn it_follows_what_the_item_shows() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="3"/><setup><group name="h"><math>$mi</math><math>2</math></group></setup>
        <repeat name="r" for="$h" valueName="v"><p>$v</p></repeat>
        <p name="p">$r[1].v</p><p name="q"><group extend="$r[1].v"/></p>"#,
    )
    .unwrap();
    assert_eq!(
        (shown(&doc, "p"), shown(&doc, "q")),
        ("32".into(), "32".into())
    );
    let five = doc.parse_math("5").unwrap();
    let mi = doc.resolve_path("mi").unwrap();
    doc.act(mi, "updateImmediateValue", &[five]);
    doc.act(mi, "updateValue", &[]);
    assert_eq!(
        (shown(&doc, "p"), shown(&doc, "q")),
        ("52".into(), "52".into())
    );
}
