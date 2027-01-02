//! A `copy` pastes its source's DoenetML (COPIES-1.1), so an input in it is
//! an error at the copy in a tag that reads its children (REFERENCES-1.11,
//! #5340), and works where the copy is shown.

mod common;

use cells_core::testing::test_utils::load;

const SETUP: &str = r#"<setup><group name="g"><mathInput prefill="7"/></group><group name="s"><mathInput prefill="7"/> <text>a</text></group><group name="l"><group extend="$g"/></group><p name="pp">x <mathInput/></p><conditionalContent name="cc"><case condition="true"><mathInput/></case></conditionalContent><select name="sel"><option><mathInput/></option></select><repeat name="r" for="1 2" valueName="v"><mathInput prefill="$v"/></repeat></setup>"#;

fn errors(held: &str) -> Vec<(String, String)> {
    let doc = load(&format!("{SETUP}<p>{held}</p>")).unwrap();
    (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| (d.code.to_string(), d.message.to_string()))
        .collect()
}

#[test]
fn an_input_pasted_into_a_value_is_an_error_at_the_copy() {
    for (held, copy, reader) in [
        (r#"<text><group copy="$g"/></text>"#, "group copy", "text"),
        (r#"<text><group copy="$cc"/></text>"#, "group copy", "text"),
        (r#"<text><group copy="$sel"/></text>"#, "group copy", "text"),
        (
            r#"<math><group copyWithState="$g"/></math>"#,
            "group copyWithState",
            "math",
        ),
        (r#"<math><p copy="$pp"/></math>"#, "p copy", "math"),
        (r#"<list><group copy="$g"/> 3</list>"#, "group copy", "list"),
        (r#"<sum><repeat copy="$r"/></sum>"#, "repeat copy", "sum"),
    ] {
        let found = errors(held);
        let [(code, message)] = &found[..] else {
            panic!("{held}: {found:?}");
        };
        assert_eq!(code, "doenet-e0100", "{held}");
        assert!(
            message.contains(&format!("`<{copy}>`")),
            "{held}: {message}"
        );
        assert!(
            message.contains(&format!("`<{reader}>`")),
            "{held}: {message}"
        );
    }
}

#[test]
fn one_shown_or_linked_is_none() {
    for held in [
        r#"<group copy="$g"/>"#,
        r#"<list><group copy="$s"/></list>"#,
        r#"<shuffle><group copy="$s"/></shuffle>"#,
        r#"<text><group copy="$l"/></text>"#,
        r#"<text><math copy="$g"/></text>"#,
        r#"<mathInput><description><p copy="$pp"/></description></mathInput>"#,
    ] {
        assert_eq!(errors(held), [], "{held}");
    }
}
