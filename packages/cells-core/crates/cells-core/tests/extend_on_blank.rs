//! `valueOnBlank` and `valueOnNaN` of a tag made with `extend` or `copy`
//! (VALUES-2.5, #4491), and an `<integer>` made from an input (#4494).

use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_tag_made_with_extend_shows_its_value_on_blank() {
    let src = r#"<setup><mathInput name="mi"/><textInput name="ti"/></setup><p name="p"><math name="e" extend="$mi" valueOnBlank="0"/>|<math extend="$mi.value" valueOnBlank="x+1"/>|<number name="n" extend="$mi" valueOnBlank="3"/>|<number extend="$mi.value" valueOnBlank="3"/>|<integer extend="$mi" valueOnBlank="4"/>|<integer extend="$mi.value" valueOnBlank="4"/>|<text extend="$ti" valueOnBlank="n"/></p><p name="q"><isBlank>$e</isBlank>|$n|<math copy="$mi.value" valueOnBlank="0"/>|<number copy="$mi.value" valueOnBlank="1"/></p>"#;
    for mut doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "0|x + 1|3|3|4|4|n");
        assert_eq!(text(&doc, "q"), "false|3|0|1");
        common::type_into(&mut doc, "mi", "7.2");
        assert_eq!(text(&doc, "p"), "7.2|7.2|7.2|7.2|7|7|n");
        assert_eq!(text(&doc, "q"), "false|7.2|0|1");
        assert_eq!(reference::check(&doc), None);
        let saved = doc.save_state();
        doc = load(src).unwrap();
        doc.restore_state(&saved).unwrap();
        assert_eq!(text(&doc, "p"), "7.2|7.2|7.2|7.2|7|7|n");
        assert_eq!(text(&doc, "q"), "false|7.2|0|1");
        common::type_into(&mut doc, "mi", "");
        assert_eq!(text(&doc, "p"), "0|x + 1|3|3|4|4|n");
    }
}

#[test]
fn a_number_made_with_extend_shows_its_value_on_nan() {
    let src = r#"<setup><math name="b">x</math></setup><p name="p"><number extend="$b" valueOnNaN="7"/>|<integer extend="$b" valueOnNaN="7"/></p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "7|7");
        assert_eq!(reference::check(&doc), None);
    }
}

#[test]
fn an_integer_is_made_from_an_input_and_a_number() {
    let src = r#"<setup><mathInput name="mi" prefill="2.4"/><number name="n">5</number><math name="m">6</math></setup><p name="p"><integer extend="$mi"/>|<integer extend="$n"/>|<integer extend="$m"/></p>"#;
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), "2|5|6");
        assert_eq!(reference::check(&doc), None);
    }
}
