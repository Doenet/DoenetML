//! `_addedChildren`: the children an adder adds to its target (ADR 0138).

use crate::spec;

spec! {
    added_children;

    case "an adder's children follow the target's own, once each press, and a delete takes the last" {
        doenet r#"<section name="s"><p>a</p></section><collect name="c" componentType="p" from="$s"/>
                  <callAction name="add" target="$s" actionName="addChildren"><label>add</label><p>b</p></callAction>
                  <callAction name="add2" target="$s" actionName="addChildren"><label>add2</label><p>c</p></callAction>
                  <callAction name="del" target="$s" actionName="deleteChildren" number="2"><label>del</label></callAction>"#;
        act("add", "trigger")
        act("add2", "trigger")
        act("add", "trigger")
        expect { "c.count" = 4 }
        act("del", "trigger")
        expect { "c.count" = 2 }
        act("del", "trigger")
        act("del", "trigger")
        expect { "c.count" = 1 }
    }
}
