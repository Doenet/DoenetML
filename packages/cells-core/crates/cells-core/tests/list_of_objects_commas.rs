//! A `<list>` of objects shows its items with commas, one of content one
//! after another (LISTS-1.8; #4580).

use cells_core::testing::test_utils::load;

fn shows(src: &str) -> String {
    let doc = load(&format!(r#"<div name="p">{src}</div>"#)).unwrap();
    let text = doc.rendered_text(doc.resolve_path("p").unwrap());
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

const ATOMS: &str = r#"<atom symbol="C"/><atom symbol="O"/>"#;

#[test]
fn objects_have_commas_between_them() {
    for (src, want) in [
        (format!("<list>{ATOMS}</list>"), r"\text{C}, \text{O}"),
        (
            format!(r#"<list displayWithCommas="false">{ATOMS}</list>"#),
            r"\text{C}\text{O}",
        ),
        (
            format!(r#"<list><list>{ATOMS}</list><atom symbol="N"/></list>"#),
            r"\text{C}, \text{O}, \text{N}",
        ),
    ] {
        assert_eq!(shows(&src), want, "{src}");
    }
}

#[test]
fn content_has_none() {
    for src in [
        "<list><p>a</p><p>b</p></list>",
        "<list><group><p>a</p></group><group><p>b</p></group></list>",
        "<list><group><math>1</math><math>x</math></group><group><math>2</math><math>x</math></group></list>",
        "<list><circle/><circle/></list>",
        r#"<list type="content"><list><p>a</p></list><p>b</p></list>"#,
    ] {
        assert!(!shows(src).contains(','), "{src}: {}", shows(src));
    }
}
