//! Whether a boolean is an element of a list of booleans whose entries
//! follow an input or the case shown (LISTS-2.8).

mod common;

use cells_core::testing::test_utils::load;
use common::{set, text};

#[test]
fn a_boolean_is_looked_for_in_the_entries_there_are() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><booleanInput name="b"/><setup><list name="bl" type="boolean"><repeatForSequence length="$n" valueName="i"><boolean>$i>1</boolean></repeatForSequence></list></setup><p name="p">$bl|<boolean>$b elementof $bl</boolean>|<boolean>true elementof $bl</boolean>|<boolean>$b notelementof $bl</boolean></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "false, true|true|true|false");
    set(&mut doc, "n", "value", 1.0);
    assert_eq!(text(&doc, "p"), "false|true|false|false");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "false|false|false|true");
    set(&mut doc, "n", "value", 0.0);
    assert_eq!(text(&doc, "p"), "|false|false|true");
}

#[test]
fn a_list_each_case_names_is_the_one_shown() {
    let mut doc = load(
        r#"<booleanInput name="b"/><booleanInput name="c"/><setup><conditionalContent name="cc"><case condition="$b"><list name="bl" type="boolean">true $c</list></case><else><list name="bl" type="boolean">false</list></else></conditionalContent></setup><p name="p">$cc.bl|<boolean>$c elementof $cc.bl</boolean></p>"#,
    )
    .unwrap();
    let said = doc.diagnostics();
    assert!(said.iter().all(|d| d.code != "doenet-w0203"), "{said:?}");
    assert_eq!(text(&doc, "p"), "false|true");
    set(&mut doc, "c", "value", 1.0);
    assert_eq!(text(&doc, "p"), "false|false");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "true, true|true");
}
