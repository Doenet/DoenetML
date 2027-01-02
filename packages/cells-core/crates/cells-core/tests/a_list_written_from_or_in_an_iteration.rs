//! A list written whole by what stands in an iteration of a repeat, or a
//! list in one written from outside it, takes any count (ACTIONS-1.4,
//! INTERACTION-1.7): an entry of another count was lost.

mod common;
use cells_core::testing::test_utils::load;

fn shown(doc: &cells_core::Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

/// An input in an iteration, by the list's name or through a list of it.
#[test]
fn an_input_in_an_iteration() {
    for body in [
        r#"<mathInput list name="iw" bindValueTo="$a"/>"#,
        r#"<mathInput list name="iw">$a</mathInput>"#,
        r#"<list name="w">$a</list><mathInput list name="iw" bindValueTo="$w"/>"#,
    ] {
        let mut doc = load(&format!(
            r#"<list name="a">1 2</list><repeat for="1 2" name="r">{body}</repeat><p name="p">$a|$a.numItems|<sum>$a</sum></p>"#
        ))
        .unwrap();
        assert_eq!(shown(&doc), "1, 2|2|3", "{body}");
        common::type_into(&mut doc, "r[1].iw", "4, 5, 6");
        assert_eq!(shown(&doc), "4, 5, 6|3|15", "{body}");
        common::type_into(&mut doc, "r[2].iw", "7");
        assert_eq!(shown(&doc), "7|1|7", "{body}");
    }
}

/// An action in one.
#[test]
fn an_action_in_an_iteration() {
    let mut doc = load(
        r#"<list name="a">1 2</list><repeat for="1 2" name="r"><updateValue name="u" target="$a" newValue="3 4 5"/></repeat><p name="p">$a|$a.numItems</p>"#,
    )
    .unwrap();
    let u = doc.resolve_path("r[2].u").unwrap();
    doc.act(u, "updateValue", &[]);
    assert_eq!(shown(&doc), "3, 4, 5|3");
}

/// The list of one iteration, each having its own, and what reads it.
#[test]
fn a_list_in_an_iteration() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="1"/><repeat for="1 2" name="r"><list name="w">1 2</list></repeat><mathInput list name="iw" bindValueTo="$r[$n].w"/><p name="p">$r[1].w|$r[2].w|$r[2].w.numItems|$r[2].w[3]|<sum>$r[2].w</sum>|<list>$r[2].w 9</list></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc), "1, 2|1, 2|2|＿|3|1, 2, 9");
    common::type_into(&mut doc, "iw", "4, 5, 6, 7");
    assert_eq!(shown(&doc), "4, 5, 6, 7|1, 2|2|＿|3|1, 2, 9");
    common::type_into(&mut doc, "n", "2");
    common::type_into(&mut doc, "iw", "7, 8, 9");
    assert_eq!(shown(&doc), "4, 5, 6, 7|7, 8, 9|3|9|24|7, 8, 9, 9");
}

/// By the iteration alone, and in a repeat in another.
#[test]
fn by_the_iteration_and_two_down() {
    for (src, before, after) in [
        (
            r#"<repeat for="1 2" name="r"><list>1 2</list></repeat><mathInput list name="iw" bindValueTo="$r[1]"/><p name="p">$r[1]|$r</p>"#,
            "1, 2|1, 2, 1, 2",
            "4, 5, 6|4, 5, 6, 1, 2",
        ),
        (
            r#"<repeat for="1 2" name="r"><repeat for="1 2" name="s"><list name="w">1 2</list></repeat></repeat><mathInput list name="iw" bindValueTo="$r[1].s[2].w"/><p name="p">$r[1].s[1].w|$r[1].s[2].w</p>"#,
            "1, 2|1, 2",
            "1, 2|4, 5, 6",
        ),
    ] {
        let mut doc = load(src).unwrap();
        assert_eq!(shown(&doc), before);
        common::type_into(&mut doc, "iw", "4, 5, 6");
        assert_eq!(shown(&doc), after);
    }
}

/// Cases that name lists: the list named is written.
#[test]
fn lists_named_in_cases() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="1"/><list name="a">1 2</list><list name="b">6 7 8</list><conditionalContent name="cc"><case condition="$n=1">$a</case><else>$b</else></conditionalContent><list name="w">$cc</list><mathInput list name="iw" bindValueTo="$w"/><p name="p">$w|$a|$b|$w.numItems</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc), "1, 2|1, 2|6, 7, 8|2");
    common::type_into(&mut doc, "iw", "3, 4, 5");
    assert_eq!(shown(&doc), "3, 4, 5|3, 4, 5|6, 7, 8|3");
    common::type_into(&mut doc, "n", "2");
    common::type_into(&mut doc, "iw", "9");
    assert_eq!(shown(&doc), "9|3, 4, 5|9|1");
}

/// A value of the repeat's `for` in the list is written, as it is through a
/// math: by as many entries as the list has.
#[test]
fn a_loop_value_in_the_list() {
    let mut doc = load(
        r#"<repeat for="1 2" valueName="v" name="r"><list name="w">$v 2</list><updateValue name="u" target="$w" newValue="7 8"/></repeat><mathInput list name="iw" bindValueTo="$r[1].w"/><p name="p">$r[1].w|$r[2].w|$r[1].v</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc), "1, 2|2, 2|1");
    common::type_into(&mut doc, "iw", "4, 5");
    assert_eq!(shown(&doc), "4, 5|2, 2|4");
    let u = doc.resolve_path("r[2].u").unwrap();
    doc.act(u, "updateValue", &[]);
    assert_eq!(shown(&doc), "4, 5|7, 8|4");
}
