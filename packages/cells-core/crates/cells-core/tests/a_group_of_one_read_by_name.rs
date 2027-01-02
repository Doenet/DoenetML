//! A group of one is read as what it holds, or what the one reference in it
//! names (LISTS-2.4), by every reader and after an iteration: a value of a
//! kind not known was read as another, a number as the document's text of
//! that place.

use cells_core::testing::test_utils::load;
mod common;
use common::text;

const READS: &str =
    r#"<textInput name="ti" prefill="$R"/>$ti|<number>$R</number>|<text>$R</text>|<math>$R</math>"#;

fn shown(setup: &str, named: &str) -> String {
    let reads = READS.replace("$R", named);
    let doc = load(&format!(r#"<setup>{setup}</setup><p name="p">{reads}</p>"#)).unwrap();
    text(&doc, "p")
}

#[test]
fn it_is_read_as_what_it_names() {
    let x = r#"<number name="x">5</number><group name="g">$x</group>"#;
    assert_eq!(shown(x, "$g"), "55|5|5|5");
    let x = r#"<text name="x">cat</text><group name="g">$x</group>"#;
    assert_eq!(shown(x, "$g"), "catcat|NaN|cat|c a t");
}

#[test]
fn it_is_read_so_after_an_iteration() {
    for (held, want) in [
        (r#"<group name="g">$w</group>"#, "55|5|5|5"),
        (r#"<group name="g">$v</group>"#, "22|2|2|2"),
        (
            r#"<math name="m">$v x</math><group name="g">$m</group>"#,
            "2 x2 x|NaN|2 x|2 x",
        ),
    ] {
        let setup = format!(
            r#"<number name="w">5</number><repeat name="r" for="1 2" valueName="v">{held}</repeat>"#
        );
        assert_eq!(shown(&setup, "$r[2].g"), want, "{held}");
    }
}

/// Each loads: the first two were a build's error, the others a panic.
#[test]
fn what_is_read_by_no_such_reader_is_said() {
    let two = r#"<select name="x" numToSelect="2" withReplacement><option><number>5</number></option></select>"#;
    for doc in [
        format!(
            r#"<setup><group name="g">{two}</group></setup><p name="p"><math>$g</math></p>"#
        ),
        format!(
            r#"<setup><repeat name="r" for="1 2">{two}</repeat></setup><p name="p"><math>$r[2]</math></p>"#
        ),
        r#"<setup><group name="g"><list name="x" type="math">p q 7</list></group><group name="h" copy="$g"/></setup><updateValue target="$h" newValue="7"/>"#.to_string(),
    ] {
        assert!(!load(&doc).unwrap().diagnostics().is_empty(), "{doc}");
    }
}

#[test]
fn an_award_reads_a_select_copied_in_a_container() {
    let mut doc = load(
        r#"<setup><group name="g"><select name="x" type="math">b b b</select></group><group name="h" copy="$g"/></setup><answer name="a"><mathInput prefill="b"/><award>$h.x</award></answer><p name="p">$a.creditAchieved</p>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(text(&doc, "p"), "1");
}

/// A setup beside what a select's option shows is no part of it, through a
/// group as by the select's own name.
#[test]
fn a_group_of_a_pick_beside_a_setup_is_the_pick() {
    let doc = load(
        r#"<setup><select name="s"><option><setup><number>1</number></setup><math>4</math></option><option><setup/><math>4</math></option></select><group name="g">$s</group></setup><p name="p"><math>1+$g</math>|<number>$g</number>|<text>$g</text>|$g</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "1 + 4|4|4|4");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn an_operator_reads_it() {
    let setup = r#"<math name="x">a+1</math><group name="g">$x</group><repeat name="r" for="1 2"><group name="g">$x</group></repeat>"#;
    let doc = load(&format!(
        r#"<setup>{setup}</setup><p name="p"><sum>$g</sum>|<sum>$r[2].g</sum>|<sum><group>$x</group></sum></p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "p"), "a + 1|a + 1|a + 1");
}
