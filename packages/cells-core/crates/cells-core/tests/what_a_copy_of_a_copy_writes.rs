//! What a copy's source writes is the copy's, through the copies and the
//! extends it stands on (INHERITANCE-1.7), and a reference to an entry is
//! not hidden with what holds the entry (INHERITANCE-2.4).

mod common;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

fn shown(src: &str) -> String {
    let doc = load(src).unwrap();
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn a_copy_of_a_copy_is_fixed_as_the_first_source_says() {
    for (tag, value) in [("math", "1"), ("point", "(1,2)"), ("list", "1 2")] {
        let read = |flag: &str, second: &str| {
            shown(&format!(
                r#"<setup><{tag} name="m" {flag}>{value}</{tag}></setup>
                <{tag} copy="$m" name="a"/><{tag} copy="$a" name="b" {second}/><{tag} copy="$b" name="c"/>
                <{tag} extend="$b" name="e"/><p name="p">$a.fixed $b.fixed $c.fixed $e.fixed</p>"#
            ))
        };
        assert_eq!(read("fixed", ""), "true true true true", "<{tag}>");
        assert_eq!(read("", ""), "false false false false", "<{tag}>");
        // What a copy writes decides it and what copies it.
        let own = read("fixed", r#"fixed="false""#);
        assert_eq!(own, "true false false false", "<{tag}>");
    }
}

#[test]
fn an_input_does_not_change_a_copy_of_a_copy_of_a_fixed_math() {
    for (flag, after) in [("fixed", "1 1"), ("", "1 5")] {
        let src = format!(
            r#"<math name="m" {flag}>1</math><math copy="$m" name="a"/><math copy="$a" name="b"/>
            <mathInput name="i" bindValueTo="$b"/><p name="p">$a $b</p>"#
        );
        let mut doc = load(&src).unwrap();
        let input = doc.resolve_path("i").unwrap();
        let value = doc.parse_math_for(input, "5").unwrap();
        let typed = common::req(&doc, "i", "expr", value);
        doc.request(&[typed]);
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), after, "{flag}");
    }
}

#[test]
fn a_copy_takes_nothing_from_where_a_copy_it_is_of_sits() {
    let src = r#"<group fixed><math name="m">1</math><math copy="$m" name="a"/></group>
        <math copy="$a" name="b"/><p name="p">$a.fixed $b.fixed</p>"#;
    assert_eq!(shown(src), "true false");
}

#[test]
fn a_copy_of_a_list_over_a_hidden_component_is_hidden() {
    let src = |hide: &str| {
        format!(
            r#"<setup><math name="m" {hide}>1</math></setup>
            <list extend="$m" name="e"/><list copy="$e" name="c"/>
            <p name="p">$e.hidden $c.hidden</p>"#
        )
    };
    assert_eq!(shown(&src("hide")), "true true");
    assert_eq!(shown(&src("")), "false false");
}

#[test]
fn a_reference_to_an_entry_shows_what_a_hidden_collect_gathers() {
    // What the reader is sent of each: a hidden one is not sent.
    let sent = |p: &str| {
        let doc = load(&format!(
            r#"<setup><section name="s"><text>q</text><text>z</text></section></setup>
            <list type="text" name="m"><collect hide componentType="text" from="$s"/> r</list>
            <p name="p">{p}</p>"#
        ))
        .unwrap();
        let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
        let tree = serde_json::to_value(view.tree(&doc)).unwrap();
        let elements = tree["elements"].as_object().unwrap();
        let p = elements.values().find(|e| e["htmlId"] == "p").unwrap();
        p["children"].as_array().unwrap().len()
    };
    assert_eq!(sent("$m[1]"), 1);
    assert_eq!(sent("$m[2]"), 1);
    assert_eq!(sent("$m[3]"), 1);
}

#[test]
fn whether_a_component_is_hidden_is_true_or_false_in_a_text() {
    for (hide, said) in [("hide", "true"), ("", "false")] {
        for (read, shows) in [
            ("$m.hidden", said.into()),
            ("a $m.hidden", format!("a {said}")),
        ] {
            let src =
                format!(r#"<math name="m" {hide}>1</math><p name="p"><text>{read}</text></p>"#);
            assert_eq!(shown(&src), shows, "{src}");
        }
    }
}
