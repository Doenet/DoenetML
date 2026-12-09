//! `<ul>`: a list of `<li>`s (`<ol>` is the same block under another tag;
//! both are defined in `check_work.rs`, whose spec covers their check
//! work). Its `marker` is presentation, read by the renderer as written;
//! so a case checks that what its items hold computes and inverts as
//! anywhere else, and what it refuses.

use crate::spec;

spec! {
    unordered_list;

    case "a value in a list's item follows its source" {
        doenet r#"<ul>
                    <li><numberInput name="a" value="3"><label>a</label></numberInput></li>
                    <li><number name="b">2$a</number></li>
                  </ul>"#;
        expect { "b.value" = 6 }
        request { "a.value" = -1 }
        expect { "b.value" = -2 }
    }

    case "the marker is presentation" {
        doenet r#"<ul marker="square"><li><number name="n">1</number></li></ul>"#;
        expect { "n.value" = 1 }
    }

    case "lists nest" {
        doenet r#"<ul><li>a<ul><li><number name="n">1</number></li></ul></li></ul>"#;
        expect { "n.value" = 1 }
    }

    case "an attribute nothing reads is an error, and the tag is made without it" {
        doenet r#"<ul start="3"><li>a</li></ul><number name="n">1</number>"#;
        expect { "n.value" = 1 }
        diagnostics["cells-unsupported-attribute"]
    }
}
