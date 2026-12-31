//! An input over a conditional that shows no case keeps what a reader
//! enters, as does the value it is bound to: what the conditional refers to
//! stays as it is, a case's value is shown once one is, and the entry again
//! when none is (INTERACTION-1.1, as on the JavaScript core).

use cells_core::Document;
use cells_core::testing::request_prop;
use cells_core::testing::test_utils::load;

/// Types `text` into input `i`, a `<textInput>` where `words`.
fn enter(doc: &mut Document, words: bool, text: &str) {
    let i = doc.resolve_path("i").unwrap();
    let v = match words {
        true => doc.typed_text(text),
        false => doc.parse_math_for(i, text).unwrap(),
    };
    doc.act(i, "updateImmediateValue", &[v]);
    doc.act(i, "updateValue", &[]);
}

/// What `$n` and `$i` show after each step: an entry of 5 with no case, the
/// case shown, none, an entry of 8 in the case, and none.
fn steps(source: &str, words: bool) -> Vec<String> {
    let mut doc = load(&format!(
        r#"<booleanInput name="b"/>{source}<p name="p">$n $i</p>"#
    ))
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    let mut shown = Vec::new();
    enter(&mut doc, words, "5");
    shown.push(doc.rendered_text(p));
    for (on, typed) in [(1.0, None), (0.0, None), (1.0, Some("8")), (0.0, None)] {
        request_prop(&mut doc, "b.value", on);
        if let Some(typed) = typed {
            enter(&mut doc, words, typed);
        }
        shown.push(doc.rendered_text(p));
    }
    shown
}

#[test]
fn an_input_or_its_value_keeps_the_entry() {
    let case = r#"<conditionalContent><case condition="$b">$n</case></conditionalContent>"#;
    let own = r#"<conditionalContent condition="$b">$n</conditionalContent>"#;
    for (tag, input) in [
        ("math", "mathInput"),
        ("number", "mathInput"),
        ("text", "textInput"),
    ] {
        for shown in [case, own] {
            for source in [
                format!(r#"<{tag} name="n">1</{tag}><{input} name="i">{shown}</{input}>"#),
                format!(
                    r#"<{tag} name="n">1</{tag}><{tag} name="m">{shown}</{tag}><{input} name="i" bindValueTo="$m"/>"#
                ),
                format!(
                    r#"<{tag} name="n">1</{tag}><{tag} name="m">{shown}</{tag}><{tag} name="k">$m</{tag}><{input} name="i">$k</{input}>"#
                ),
            ] {
                assert_eq!(
                    steps(&source, tag == "text"),
                    ["1 5", "1 1", "1 5", "8 8", "8 5"],
                    "{source}"
                );
            }
        }
    }
}
