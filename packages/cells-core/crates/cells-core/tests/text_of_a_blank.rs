//! A text that shows a blank, made from a blank math, is blank and equals
//! nothing (VALUES-2.4, VALUES-2.5, #4486).

use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

#[test]
fn a_text_of_a_blank_math_is_a_blank() {
    let src = r#"<setup><mathInput name="i"/><text name="t">$i</text><text name="h">x $i y</text><text name="e"/></setup><p name="p"><isBlank>$t</isBlank>|<boolean>isblank($t)</boolean>|<isBlank>$h</isBlank>|<boolean>$t = $t</boolean>|<boolean>$t != $t</boolean>|<boolean>$h = $h</boolean>|<boolean matchBlanks>$h = $h</boolean>|<boolean>$t = $e</boolean>|<boolean>$e = $e</boolean></p>"#;
    for mut doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(
            text(&doc, "p"),
            "true|true|false|false|true|false|true|false|true"
        );
        common::set(&mut doc, "i", "value", 2.0);
        assert_eq!(
            text(&doc, "p"),
            "false|false|false|true|false|true|true|false|true"
        );
        assert_eq!(reference::check(&doc), None);
    }
}
