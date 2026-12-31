//! `<li>`: an item of a list, led by its first child that renders. It has
//! no props: a case checks that what it holds computes and inverts as
//! anywhere else, and what it refuses.

use crate::spec;

spec! {
    list_item;

    case "an input and a value in one item" {
        doenet r#"<ol><li><numberInput name="a" value="2"><label>a</label></numberInput> squared is <number name="b">$a^2</number></li></ol>"#;
        expect { "b.value" = 4 }
        request { "a.value" = 3 }
        expect { "b.value" = 9 }
    }

    case "an item holds blocks" {
        doenet r#"<ul><li><p><number name="a">1</number></p><p><number name="b">$a+1</number></p></li></ul>"#;
        expect { "a.value" = 1, "b.value" = 2 }
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<ul><li value="3">a</li></ul><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }

    case "its text is its content's, as it shows" {
        doenet r#"<ol><li name="i">a <em>b</em> <number>3</number></li></ol><p>$i.text</p>"#;
        expect { "i.text" = "a b 3" }
    }
}
