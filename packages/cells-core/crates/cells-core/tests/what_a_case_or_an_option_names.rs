//! What a case or an option holds, read by a path through it: a collect of
//! values (LISTS-1.8), a function evaluated and an answer's credit
//! (CHOICES-1.8), and a select of several through what holds it alone
//! (LISTS-2.4, LISTS-2.5).

use cells_core::testing::test_utils::load;

fn shown(doc: &str) -> String {
    let doc = load(doc).expect(doc);
    doc.rendered_text(doc.resolve_path("p").expect("p"))
}

/// `of` in each case of a conditional and in each option of a select.
fn in_choices(of: &str) -> [String; 2] {
    [
        format!(
            r#"<conditionalContent name="c"><case condition="true">{of}</case><else>{of}</else></conditionalContent>"#
        ),
        format!(r#"<select name="c"><option>{of}</option><option>{of}</option></select>"#),
    ]
}

#[test]
fn a_collect_of_values_is_read_as_a_list() {
    let hold = r#"<section name="hold"><number>4</number><number>5</number></section>"#;
    for choice in in_choices(r#"<collect name="x" componentType="number" from="$hold"/>"#) {
        for (reads, is) in [
            ("$c.x", "4, 5"),
            ("<sum>$c.x</sum>", "9"),
            ("<list>$c.x 1</list>", "4, 5, 1"),
            ("<number>$c.x.numItems</number>", "2"),
            ("$c.x[2]", "5"),
            (r#"<repeat for="$c.x" valueName="v">$v;</repeat>"#, "4;, 5;"),
        ] {
            let doc = format!(r#"{hold}{choice}<p name="p">{reads}</p>"#);
            assert_eq!(shown(&doc), is, "{doc}");
        }
    }
}

/// Inputs are more than the list of their values: still refused, not shown
/// as text.
#[test]
fn a_collect_of_inputs_is_not_made_its_values() {
    let hold = r#"<section name="hold"><mathInput prefill="x"/></section>"#;
    for choice in in_choices(r#"<collect name="x" componentType="mathInput" from="$hold"/>"#) {
        let doc = format!(r#"{hold}{choice}<p name="p">$c.x</p>"#);
        assert_eq!(shown(&doc), "", "{doc}");
    }
}

#[test]
fn a_function_is_evaluated() {
    for choice in in_choices(r#"<function name="f">x^2</function>"#) {
        let doc = format!(
            r#"{choice}<p name="p"><math>$$c.f(3)+1</math> <evaluate function="$c.f" input="3"/></p>"#
        );
        assert_eq!(shown(&doc), "9 + 1 9", "{doc}");
    }
}

#[test]
fn an_answers_credit_is_read() {
    for choice in in_choices(r#"<answer name="a">5</answer>"#) {
        let doc = format!(r#"{choice}<p name="p"><number>$c.a.creditAchieved</number></p>"#);
        assert_eq!(shown(&doc), "0", "{doc}");
    }
}

#[test]
fn several_picks_are_items_through_what_holds_them_alone() {
    let x = r#"<select name="x" numToSelect="2" withReplacement><option><number>5</number></option></select>"#;
    for (holds, named) in [
        (format!(r#"<group name="g">{x}</group>"#), "$g"),
        (format!(r#"{x}<group name="g">$x</group>"#), "$g"),
        (
            format!(r#"<repeat name="r" for="1 2">{x}</repeat>"#),
            "$r[2]",
        ),
    ] {
        let doc = format!(
            r#"<setup>{holds}</setup><p name="p"><sum>{named}</sum> <list>{named} 1</list></p>"#
        );
        assert_eq!(shown(&doc), "10 5, 5, 1", "{doc}");
    }
}
