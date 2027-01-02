//! What an extend or a reference may be made from, and the one error each
//! that may not has: a label from a value (REFERENCES-2.2, #5815), one
//! thing from a list in error (DIAGNOSTICS-2.4, #5766), a list of another
//! `type` (LISTS-2.8, #4988), a branch of a choice (REFERENCES-1.9, #4990),
//! and a list from itself (NAMES-1.7, #5414).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

fn codes(src: &str) -> Vec<String> {
    (load(src).unwrap().diagnostics().iter())
        .map(|d| d.code.to_string())
        .filter(|c| !c.starts_with("doenet-a") && c != "cells-label-labels-nothing")
        .collect()
}

#[test]
fn a_label_is_made_from_a_labels_value_and_no_other_text() {
    let src = r#"<mathInput name="mi" prefill="1"/><label name="m">v $mi</label>
        <p name="p">[<label extend="$m.value"/>] [<label copy="$m.value"/>] [<label name="a" extend="$m"/>] [<label extend="$a.value"/>]</p>
        <graph><point name="P"><label extend="$m.value"/></point></graph><p name="q">$P.label</p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(text(&doc, "p"), "[v 1] [v 1] [v 1] [v 1]");
    type_into(&mut doc, "mi", "5");
    // A copy of a prop is not linked (COPIES-1.1).
    assert_eq!(text(&doc, "p"), "[v 5] [v 1] [v 5] [v 5]");
    assert_eq!(text(&doc, "q"), "v 5");
    assert!(codes(src).is_empty());
    // Not from a value (REFERENCES-2.2).
    for from in ["$x", "$t", "$t.value", "$x.text", "$l.text"] {
        let src = format!(
            r#"<math name="x">x</math><text name="t">a</text><label name="l">b</label><p><label extend="{from}"/></p>"#
        );
        assert_eq!(codes(&src), ["doenet-e0065"], "{from}");
    }
    // Nor from a repeat's value, whatever it is.
    for values in [r#"for="1 2""#, r#"for="a b" type="text""#] {
        let src = format!(
            r#"<repeat {values} valueName="v"><p><label extend="$v"/></p></repeat><repeatForSequence from="1" to="2" valueName="w"><p><label extend="$w"/></p></repeatForSequence>"#
        );
        assert_eq!(codes(&src), ["doenet-e0065"; 2], "{values}");
    }
}

#[test]
fn one_thing_made_from_a_list_in_error_reports_nothing_more() {
    for tag in ["sort", "shuffle", "list"] {
        let made = r#"<p name="p"><math extend="$s"/>|<text copy="$s"/></p>"#;
        let wrong = format!(r#"<{tag} name="s"><number>3</number><text>a</text></{tag}>{made}"#);
        assert_eq!(codes(&wrong), ["doenet-e0076"], "{tag}");
        assert_eq!(text(&load(&wrong).unwrap(), "p"), "＿|＿", "{tag}");
        let right = format!(r#"<{tag} name="s"><number>3</number></{tag}><math extend="$s"/>"#);
        assert!(
            !codes(&right).contains(&"doenet-e0076".to_string()),
            "{tag}"
        );
    }
    let of_two = r#"<list name="s">1 2</list><math extend="$s"/>"#;
    assert_eq!(codes(of_two), ["doenet-e0064"]);
}

#[test]
fn a_type_on_an_extend_of_a_list_is_one_error_whichever_it_names() {
    for ty in ["math", "text", "number"] {
        let src = format!(
            r#"<list name="b" type="math">1 2</list><p><list extend="$b" type="{ty}"/></p>"#
        );
        assert_eq!(codes(&src), ["doenet-e0056"], "{ty}");
    }
}

#[test]
fn a_branch_of_a_choice_is_extended_nowhere() {
    let choices = r#"<setup><conditionalContent><case name="c" condition="false"><text>a</text></case><else name="e"><text>b</text></else></conditionalContent>
        <select><option name="o"><text>c</text></option></select></setup>"#;
    for (use_, tag) in [
        (r#"<case extend="$c"/>"#, "`<case>`"),
        (r#"<else extend="$e"/>"#, "`<else>`"),
        (r#"<option extend="$o"/>"#, "`<option>`"),
        ("$c", "`<case>`"),
        ("$e", "`<else>`"),
        ("$o", "`<option>`"),
    ] {
        let doc = load(&format!("{choices}<section>{use_}</section>")).unwrap();
        let found: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.code == "doenet-e0061")
            .collect();
        assert_eq!(found.len(), 1, "{use_}");
        assert!(
            found[0].message.starts_with(tag),
            "{use_}: {}",
            found[0].message
        );
    }
}

#[test]
fn a_list_made_from_itself_is_a_cycle_whatever_it_holds() {
    for src in [
        r#"<list name="a" extend="$a"><math>1</math></list>"#,
        r#"<list name="a">$a 1</list>"#,
    ] {
        assert_eq!(codes(src), ["doenet-e0005"], "{src}");
    }
    let two = r#"<list name="a" extend="$b"><math>1</math></list><list name="b" extend="$a"><text>q</text></list>"#;
    assert_eq!(codes(two), ["doenet-e0005"; 2]);
    let mix = r#"<list name="b"><math>1</math></list><list extend="$b"><text>q</text></list>"#;
    assert_eq!(codes(mix), ["doenet-e0076"]);
}

/// A copy of a list of another type is a list of its own type, of what the
/// source holds (COPIES-1.8, #4767).
#[test]
fn a_copy_of_a_list_is_of_the_type_it_writes() {
    let src = r#"<mathInput name="mi" prefill="3"/><list name="n" type="number" displayDigits="3">1.23456 $mi</list><list name="m" type="math">x+1 2</list><list name="b" type="boolean">true false</list>
        <p name="p"><list name="a" type="math" copy="$n"/>|<list type="text" copyWithState="$n"/>|<list type="text" copy="$n"><text>c</text></list>|$a.numItems|$a[1]</p>
        <p name="q"><list type="text" copy="$m"/>|<list type="number" copy="$m"/>|<list type="text" copy="$b"/></p>"#;
    let mut doc = load(src).unwrap();
    assert!(codes(src).is_empty());
    assert_eq!(text(&doc, "p"), "1.23, 3|1.23, 3|1.23, 3, c|2|1.23");
    assert_eq!(text(&doc, "q"), "x + 1, 2|NaN, 2|true, false");
    type_into(&mut doc, "mi", "5");
    assert_eq!(text(&doc, "p"), "1.23, 5|1.23, 5|1.23, 5, c|2|1.23");
    // A boolean is no number (VALUES-1.4).
    let no = r#"<list name="b" type="boolean">true</list><list type="number" copy="$b"/>"#;
    assert_eq!(codes(no), ["doenet-e0065"]);
}

/// A copy of a substitute written with another type is its source's DoenetML
/// read as that type, under what the copy writes (COPIES-1.8, #4754).
#[test]
fn a_copy_of_a_substitute_is_of_the_type_it_writes() {
    let src = r#"<mathInput name="i" prefill="x"/><substitute name="s" match="x" replacement="y">$i+y+1</substitute><substitute name="t" type="text" match="x" replacement="y">x+1</substitute>
        <p name="p"><substitute copy="$s" type="text"/>|<substitute name="c" copyWithState="$s" type="text" replacement="z"/>|<substitute copy="$t" type="math"/>|$c</p>"#;
    let mut doc = load(src).unwrap();
    assert!(codes(src).is_empty());
    assert_eq!(text(&doc, "p"), "y+y+1|z+y+1|y + 1|z+y+1");
    type_into(&mut doc, "i", "w");
    assert_eq!(text(&doc, "p"), "w+y+1|w+y+1|y + 1|w+y+1");
}

/// A list made from an iteration of several components, or holding a group
/// or an iteration of several by one reference, is of that one item
/// (LISTS-2.4, #4747).
#[test]
fn a_list_from_several_components_is_one_item() {
    let src = r#"<group name="g"><math name="x">1</math><text>t</text></group><repeat name="r" for="1 2" valueName="v"><math>$v</math><text>a</text></repeat><mathInput name="i" bindValueTo="$g.x"/>
        <p name="p"><list name="m" extend="$r[1]"/>|$m.numItems|<list copy="$r[2]"/>|<list>$r[2]</list></p>
        <p name="q"><list name="l">$g</list>|$l.numItems|<list copy="$l"/>|$l[1].x</p>"#;
    let mut doc = load(src).unwrap();
    assert!(codes(src).is_empty());
    assert_eq!(text(&doc, "p"), "1a|1|2a|2a");
    assert_eq!(text(&doc, "q"), "1t|1|1t|1");
    type_into(&mut doc, "i", "5");
    assert_eq!(text(&doc, "q"), "5t|1|1t|5");
}

/// A repeat made from a property of what a pick holds is the error of a
/// repeat made from what is no repeat, at the tag (REFERENCES-1.9, #4730);
/// one made from a name the pick lacks is that name's.
#[test]
fn a_repeat_from_a_property_of_a_pick_is_one_error_at_the_tag() {
    let option =
        r#"<option><repeat name="r" for="1 2" valueName="v"><math>$v</math></repeat></option>"#;
    let of = |name: &str| {
        format!(
            r#"<select name="s" numToSelect="2">{option}{option}</select><p><repeat extend="$s[2].{name}"/></p>"#
        )
    };
    assert_eq!(codes(&of("hidden")), ["doenet-e0071"]);
    assert_eq!(codes(&of("nope")), ["doenet-w0104"]);
}

/// The label a point has from its name is a label, with no `<label>` written
/// to copy: one made from it shows its text and follows it (INHERITANCE-1.9).
#[test]
fn a_label_is_made_from_the_one_a_name_gives() {
    let src = r#"<graph><point name="A" labelIsName/><point name="B" extend="$A"/></graph>
        <textInput name="t">$A.label</textInput><textInput name="u">$B.label</textInput><p name="q"><label extend="$B.label"/></p>
        <p name="p"><label name="l" extend="$A.label"/>|<label copy="$A.label"/>|<label extend="$l"/>|<label extend="$A.label.value"/></p>"#;
    let mut doc = load(src).unwrap();
    assert!(codes(src).is_empty());
    assert_eq!(text(&doc, "p"), "A|A|A|A");
    type_text(&mut doc, "t", "R");
    assert_eq!(text(&doc, "p"), "R|A|R|R");
    assert_eq!(text(&doc, "q"), "R");
    type_text(&mut doc, "u", "S");
    assert_eq!(text(&doc, "p"), "S|A|S|S");
    assert_eq!(text(&doc, "q"), "S");
}

fn type_text(doc: &mut cells_core::Document, name: &str, s: &str) {
    let input = doc.resolve_path(name).unwrap();
    let id = doc.typed_text(s);
    doc.act(input, "updateImmediateValue", &[id]);
    doc.act(input, "updateValue", &[]);
}

/// So is that of every other object with a label, and a `<text>` is made
/// from it too.
#[test]
fn a_label_or_a_text_is_made_from_the_name_any_object_shows() {
    for (tag, attrs) in [
        ("point", ""),
        ("line", r#"through="(0,0) (1,1)""#),
        ("lineSegment", ""),
        ("ray", ""),
        ("vector", ""),
        ("circle", ""),
        ("polygon", r#"vertices="(0,0) (1,1) (2,0)""#),
        ("polyline", r#"vertices="(0,0) (1,1) (2,0)""#),
        ("triangle", ""),
        ("rectangle", ""),
        ("parabola", ""),
        ("curve", r#"through="(0,0) (1,1)""#),
        ("angle", r#"through="(0,1) (0,0) (1,0)""#),
    ] {
        let src = format!(
            r#"<graph><{tag} name="A" labelIsName {attrs}/></graph>
            <p name="p"><label extend="$A.label"/>|<text extend="$A.label"/></p>"#
        );
        assert!(codes(&src).is_empty(), "{tag}: {:?}", codes(&src));
        assert_eq!(text(&load(&src).unwrap(), "p"), "A|A", "{tag}");
    }
}

/// A label a component has of its own, from `labelIsName`, is a label as one
/// written is: only a text is made from it (REFERENCES-2.2). A `<math>` of it
/// showed its text, with no error.
#[test]
fn a_label_from_a_name_is_made_only_into_a_text() {
    for label in ["labelIsName/>", "><label>A</label>(1,2)</point>"] {
        for tag in ["math", "number", "boolean"] {
            let src = format!(
                r#"<graph><point name="A" {label}</graph><p name="p"><{tag} extend="$A.label"/></p>
                <p name="q"><text extend="$A.label"/></p>"#
            );
            assert_eq!(codes(&src), ["doenet-e0063"], "{tag} {label}");
            assert_eq!(text(&load(&src).unwrap(), "q"), "A");
        }
    }
}
