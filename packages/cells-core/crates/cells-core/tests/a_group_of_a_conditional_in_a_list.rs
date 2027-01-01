//! A group of one conditional with no else is no item of a list, a sum or a
//! count while it shows nothing, as the conditional itself is (LISTS-2.4,
//! CHOICES-1.8, #4457). Its hidden value was added to a sum.

use cells_core::testing::test_utils::load;
mod common;
use common::{set, text};

#[test]
fn it_is_no_item_while_it_shows_nothing() {
    let group = r#"<group name="g"><conditionalContent condition="$b"><math>5</math></conditionalContent></group>"#;
    let written = group.replace(r#" name="g""#, "");
    for (setup, item) in [
        (group.to_string(), "$g"),
        (format!(r#"{group}<group name="h">$g</group>"#), "$h"),
        (String::new(), written.as_str()),
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><setup>{setup}</setup>
            <p name="p"><sum>{item} 3</sum>|<list name="l">{item} 3</list>|$l.numItems|<max>{item} 3</max>|<sum>{item}</sum>|<list name="k">{item}</list>|$k.numItems</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "3|3|1|3|0||0", "{item}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), "8|5, 3|2|5|5|5|1", "{item}");
    }
}

/// Nor is a conditional in a case of another, while either shows nothing, and
/// what a conditional shows is none of a list's items where it has several
/// cases and shows none.
#[test]
fn a_conditional_in_a_case_is_no_item_while_either_shows_nothing() {
    let nested = |name: &str| {
        format!(
            r#"<conditionalContent{name} condition="$d"><conditionalContent condition="$b"><math>5</math></conditionalContent></conditionalContent>"#
        )
    };
    for (setup, item) in [
        (nested(r#" name="c""#), "$c".to_string()),
        (String::new(), nested("")),
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b"/><booleanInput name="d"/><setup>{setup}</setup>
            <p name="p"><sum>{item} 3</sum>|<list name="l">{item} 3</list>|$l.numItems|<list name="k">{item}</list>|$k.numItems</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "3|3|1||0", "{item}");
        set(&mut doc, "d", "value", 1.0);
        assert_eq!(text(&doc, "p"), "3|3|1||0", "{item}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), "8|5, 3|2|5|1", "{item}");
    }
    let doc = load(
        r#"<booleanInput name="d"/><conditionalContent name="c"><case condition="$d"><list>1 2</list></case><case condition="$d"><math>5</math></case></conditionalContent><p name="p"><list name="l">$c 3</list>|$l.numItems</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3|1");
}
