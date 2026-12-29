//! A container's `text` leaves out what draws nothing: what is hidden by its
//! own `hide`, a reference to it, and a list's hidden entries
//! (INHERITANCE-1.12, INHERITANCE-2.4, LISTS-1.5); a value keeps them
//! (VALUES-2.2).

mod common;
use cells_core::testing::test_utils::load;
use common::{set, text};

/// What a reference names is written hidden: the paragraph's `text` is what
/// it draws.
#[test]
fn a_reference_to_what_is_written_hidden_adds_nothing() {
    let setup = r#"<setup><list name="e" hide>x y</list><list name="tl" type="text" hide>u v</list><math name="m" hide>w</math><text name="t" hide>tt</text><group name="g" hide>gg</group><sequence name="s" hide from="1" to="3"/></setup>"#;
    for (content, shows) in [
        ("a$e.", "a."),
        ("a$tl.", "a."),
        ("a$m.", "a."),
        ("a$t.", "a."),
        ("a$g.", "a."),
        ("a$s.", "a."),
        ("a<em>b$m</em>.", "ab."),
        ("a<list>x $m z</list>.", "ax, z."),
        ("a<list>x <math hide>y</math> z</list>.", "ax, z."),
        (
            r#"a<conditionalContent><case condition="true">b$m</case></conditionalContent>."#,
            "ab.",
        ),
        // One of its parts is shown, and a value holds what is hidden.
        ("a$m.value.", "aw."),
        ("a$e[1].", "ax."),
        ("a<text>b$m $e</text>.", "abw x, y."),
    ] {
        let src = format!(r#"{setup}<p name="q">{content}</p><p name="r">$q.text</p>"#);
        let doc = load(&src).unwrap();
        assert_eq!(text(&doc, "r"), shows, "{content}");
    }
}

/// The same while a `hide` reads an input.
#[test]
fn a_hide_that_follows_an_input_leaves_out_what_it_hides() {
    let setup = r#"<booleanInput name="b" prefill="true"/><setup><list name="e" hide="$b">x y</list><math name="m" hide="$b">w</math><list name="l">x $m z</list></setup>"#;
    for (content, hidden, shown) in [
        ("a$e.", "a.", "ax, y."),
        ("a$m.", "a.", "aw."),
        ("a$l.", "ax, z.", "ax, w, z."),
        (r#"a<list extend="$l"/>."#, "ax, z.", "ax, w, z."),
        (r#"a<math hide="$b">w</math>."#, "a.", "aw."),
        (
            r#"a<list>x <math hide="$b">y</math></list>."#,
            "ax.",
            "ax, y.",
        ),
        (
            r#"a<conditionalContent><case condition="true">b$m</case></conditionalContent>."#,
            "ab.",
            "abw.",
        ),
    ] {
        let src = format!(r#"{setup}<p name="q">{content}</p><p name="r">$q.text</p>"#);
        let mut doc = load(&src).unwrap();
        for (b, shows) in [(1.0, hidden), (0.0, shown), (1.0, hidden)] {
            set(&mut doc, "b", "value", b);
            assert_eq!(text(&doc, "r"), shows, "{content}");
        }
    }
}
