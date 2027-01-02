//! What an answer compares with is read, not drawn (`<answer><math>x</math>
//! </answer>` shows its input alone), and a copy or an extend of the answer,
//! or of what holds it, doesn't draw it either: the reader would see the
//! answer beside the input.
mod common;
use cells_core::Child;
use cells_core::testing::test_utils::load;

/// Each `<answer>` of `src` draws its input alone.
fn shows_inputs_alone(src: &str, answers: usize) {
    let doc = load(src).unwrap();
    let found: Vec<_> = (0..doc.components.component_type.len())
        .map(cells_core::CompIdx::from_index)
        .filter(|&c| doc.component_type(c).tag() == "answer")
        .collect();
    assert_eq!(found.len(), answers, "{src}");
    for a in found {
        let drawn: Vec<&str> = doc
            .children(a)
            .filter_map(|k| match k {
                Child::Component(k) => Some(doc.component_type(k).tag()),
                _ => None,
            })
            .collect();
        assert!(
            matches!(drawn[..], ["mathInput" | "textInput" | "booleanInput"]),
            "{src}: {drawn:?}"
        );
    }
}

#[test]
fn a_copy_of_an_answer_draws_its_input_alone() {
    for content in [
        "<math>x</math>",
        "<number>3</number>",
        "<text>x</text>",
        "<boolean>true</boolean>",
        "<point>(1,2)</point>",
        "<list>1 2</list>",
        "<group><list>1 2</list></group>",
    ] {
        for copy in ["copy", "extend", "copyWithState"] {
            shows_inputs_alone(
                &format!(r#"<answer name="a">{content}</answer><answer {copy}="$a"/>"#),
                2,
            );
        }
        // One of a copy.
        shows_inputs_alone(
            &format!(
                r#"<answer name="a">{content}</answer><answer name="b" copy="$a"/><answer extend="$b"/>"#
            ),
            3,
        );
    }
}

#[test]
fn so_does_one_in_a_copy_of_what_holds_it() {
    for tag in ["group", "problem", "module"] {
        for copy in ["copy", "extend"] {
            shows_inputs_alone(
                &format!(
                    r#"<{tag} name="g"><answer name="a"><math>x</math></answer></{tag}><{tag} {copy}="$g"/>"#
                ),
                2,
            );
        }
    }
    shows_inputs_alone(
        r#"<repeat for="1 2" name="r"><group name="g"><answer name="a"><math>x</math></answer></group></repeat><group extend="$r[1].g"/><answer extend="$r[2].g.a"/>"#,
        4,
    );
}
